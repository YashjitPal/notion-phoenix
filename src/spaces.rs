//! The original workspace stays at its original path. Each additional workspace
//! has its own document, recovery database and media directory.
use crate::{Nori, Workspace, persistence::Writer};
use anyhow::{Context as _, Result, ensure};
use gpui::{App, AppContext, Context, Global, Window};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Serialize, Deserialize)]
pub struct Space {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub icon: String,
    pub bot: Option<String>,
    #[serde(default)]
    pub legacy_key: bool,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Catalog {
    #[serde(skip)]
    root: PathBuf,
    pub active: usize,
    pub entries: Vec<Space>,
}
impl Global for Catalog {}

pub fn key(file: &Path) -> String {
    format!(
        "https://nori.local/notion/{}",
        crate::notion::hash(file.to_string_lossy())
    )
}
impl Catalog {
    pub fn load(root: PathBuf) -> Result<Self> {
        let path = root.with_extension("workspaces.json");
        if !path.try_exists()? {
            return Ok(Self {
                root,
                active: 0,
                entries: vec![Space {
                    id: String::new(),
                    name: "My workspace".into(),
                    icon: String::new(),
                    bot: None,
                    legacy_key: false,
                }],
            });
        }
        let mut data: Self = serde_json::from_slice(&fs::read(path)?)?;
        data.root = root;
        ensure!(
            data.active < data.entries.len()
                && data.entries[0].id.is_empty()
                && data.entries[0].bot.is_none(),
            "Invalid workspace index"
        );
        let mut ids = std::collections::HashSet::new();
        for entry in data.entries.iter().skip(1) {
            ensure!(
                uuid::Uuid::parse_str(&entry.id)?.to_string() == entry.id && ids.insert(&entry.id),
                "Invalid workspace identifier"
            );
        }
        Ok(data)
    }
    pub fn current(&self) -> &Space {
        &self.entries[self.active]
    }
    pub fn file(&self, i: usize) -> PathBuf {
        if i == 0 {
            return self.root.clone();
        }
        self.root
            .with_extension("workspaces")
            .join(&self.entries[i].id)
            .join("workspace.json")
    }
    pub fn credential(&self, i: usize) -> String {
        key(&self.file(if self.entries[i].legacy_key { 0 } else { i }))
    }
    pub fn write(&self) -> Result<()> {
        let path = self.root.with_extension("workspaces.json");
        fs::create_dir_all(path.parent().context("Missing workspace directory")?)?;
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        fs::rename(tmp, path)?;
        Ok(())
    }
    pub fn add(&mut self, bot: Option<String>, legacy: Option<&Workspace>) -> Result<usize> {
        if bot.is_some()
            && let Some(i) = self.entries.iter().position(|e| e.bot == bot)
        {
            return Ok(i);
        }
        let i = self.entries.len();
        let prefix = if bot.is_some() {
            "Notion workspace"
        } else {
            "Offline workspace"
        };
        let n = 1 + self
            .entries
            .iter()
            .filter(|e| e.bot.is_some() == bot.is_some())
            .count();
        let name = format!("{prefix} {n}");
        self.entries.push(Space {
            id: uuid::Uuid::new_v4().to_string(),
            name: name.clone(),
            icon: String::new(),
            bot: bot.clone(),
            legacy_key: legacy.is_some(),
        });
        let mut ws = Workspace::blank();
        ws.preferences.name = name;
        if let Some(source) = legacy {
            // Seed the new cache from unmodified linked copies only. Never move
            // personal pages, local drafts, permissions or editor state into it.
            let mut copies = Vec::new();
            for (&id, link) in &source.notion {
                if source.live(id) && Some(&link.bot) == bot.as_ref() {
                    let page = &source.pages[id];
                    if page.locked
                        || link.dirty(page)
                        || page
                            .blocks
                            .iter()
                            .any(|b| b.target.is_some() || b.thread_ids().next().is_some())
                    {
                        continue;
                    }
                    let mut copy = page.clone();
                    copy.comments.clear();
                    let mut copy_link = link.clone();
                    copy_link.automatic = false;
                    copy_link.auto_configured = false;
                    copy_link.synced = 0;
                    copy_link.comments.clear();
                    ws.notion.insert(copies.len(), copy_link);
                    copies.push(copy);
                }
            }
            if !copies.is_empty() {
                ws.pages = copies;
            }
        }
        if let Some(bot) = bot
            && ws.notion.is_empty()
        {
            ws.queue_destination(0, bot, None, false);
        }
        ws.write(&self.file(i))?;
        self.write()?;
        Ok(i)
    }
}
impl Nori {
    pub(crate) fn register_space(
        &mut self,
        bot: Option<String>,
        legacy: bool,
        cx: &mut Context<Self>,
    ) -> Result<usize> {
        let mut data = cx.global::<Catalog>().clone();
        data.entries[data.active]
            .name
            .clone_from(&self.workspace.preferences.name);
        data.entries[data.active]
            .icon
            .clone_from(&self.workspace.preferences.icon);
        let i = data.add(bot, legacy.then_some(&self.workspace))?;
        cx.set_global(data);
        Ok(i)
    }

    pub(crate) fn open_space(&mut self, i: usize, w: &mut Window, cx: &mut Context<Self>) {
        if self.sync.pulling && self.sync.busy {
            self.sync.pending_space = Some(i);
            self.toasts.post("Switching after the current download…");
            cx.notify();
            return;
        }
        if let Err(e) = self.switch_space(i, w, cx) {
            self.toasts
                .post(format!("Could not switch workspaces. {e}"));
            cx.notify();
        }
    }
    fn switch_space(&mut self, i: usize, w: &mut Window, cx: &mut Context<Self>) -> Result<()> {
        ensure!(
            self.primary && cx.windows().len() <= 1,
            "Close other Phoenix windows first."
        );
        ensure!(!self.sync.busy, "Wait for the current sync to finish.");
        let mut data = cx.global::<Catalog>().clone();
        ensure!(i < data.entries.len(), "Unknown workspace");
        if i == data.active {
            return Ok(());
        }
        let file = data.file(i);
        ensure!(i == 0 || file.try_exists()?, "Workspace file missing");
        let next = Workspace::read(&file)?;
        self.save(cx);
        // Finish any queued write before handing the window to another workspace.
        if cx.has_global::<Writer>() {
            let writer = cx.remove_global::<Writer>();
            let result = writer.finish();
            if let Some(error) = result {
                cx.set_global(Writer::new(self.file.clone()));
                anyhow::bail!("{error}");
            }
        }
        data.entries[data.active]
            .name
            .clone_from(&self.workspace.preferences.name);
        data.entries[data.active]
            .icon
            .clone_from(&self.workspace.preferences.icon);
        data.entries[i].name.clone_from(&next.preferences.name);
        data.entries[i].icon.clone_from(&next.preferences.icon);
        data.active = i;
        if let Err(e) = data.write() {
            cx.set_global(Writer::new(self.file.clone()));
            return Err(e);
        }
        cx.set_global(data);
        cx.set_global(Writer::new(file.clone()));
        let shared = cx.new(|_| next);
        w.replace_root(cx, move |w, cx| Nori::new(shared, file, None, w, cx));
        Ok(())
    }
    pub(crate) fn offline(&self, cx: &App) -> bool {
        cx.try_global::<Catalog>()
            .is_some_and(|c| c.current().bot.is_none())
    }
}
