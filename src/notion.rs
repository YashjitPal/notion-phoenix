//! Page-scoped sync. Requests only originate from an explicit connection.
//! Workspace JSON is authoritative for local changes, including offline edits.
mod api;
pub(crate) type Uploads = HashMap<BlockId, std::sync::Arc<std::sync::atomic::AtomicU8>>;
mod blocks;
mod cache;
mod creation;
pub(crate) use creation::PendingPage;
mod presentation;
pub use presentation::Presentation;
// Shared comments are read separately from private local annotations.
pub mod comments;
pub mod database;
#[cfg(test)]
mod integration_tests;
pub mod login;
pub mod media;
mod publish;
mod tables;
#[cfg(test)]
mod tests;
use crate::{Block, Kind, Page, Workspace, block::BlockId, workspace::now};
use anyhow::{Context, Result, bail, ensure};
use api::Api;
pub(crate) use api::cooldown;
pub use api::page_id;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    path::Path,
};

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Link {
    pub remote: String,
    pub bot: String,
    pub automatic: bool,
    #[serde(default)]
    pub auto_configured: bool,
    #[serde(default)]
    pub recover_from_notion: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub saved_draft: Option<usize>,
    pub synced: u64,
    #[serde(default)]
    pub revision: String,
    #[serde(default)]
    pub missing: usize,
    #[serde(default)]
    cover: String,
    #[serde(default)]
    pub children: Vec<String>,
    baseline: String,
    keys: BTreeMap<String, BlockId>,
    originals: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    plain_base: BTreeMap<String, String>,
    #[serde(default)]
    head: Option<Head>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    order: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    tables: BTreeMap<String, tables::Index>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub database: Option<database::Index>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub comments: BTreeMap<String, Vec<comments::Comment>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct Head {
    title: String,
    icon: String,
    title_source: String,
    icon_source: String,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Pull,
    Send,
    Recover,
    Recheck,
    Auto,
}

pub struct Job {
    pub id: Option<usize>,
    pub remote: String,
    pub mode: Mode,
    pub database: bool,
    allow_recovery: bool,
    previous: Option<Link>,
    local: Option<Page>,
}

pub struct Update {
    job: Job,
    page: Page,
    link: Link,
    pub sent: usize,
}

#[derive(Serialize, Deserialize)]
struct Snapshot {
    title: String,
    #[serde(default)]
    cover: String,
    icon: String,
    rows: Vec<Row>,
}

#[derive(Serialize, Deserialize)]
struct Row {
    remote: String,
    kind: String,
    block: Block,
    writable: bool,
    version: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    cells: Vec<tables::RowInfo>,
}

pub fn hash(value: impl Serialize) -> String {
    let mut digest = Sha256::new();
    serde_json::to_writer(&mut digest, &value).expect("serializable sync data");
    format!("{:x}", digest.finalize())
}

fn fingerprint(page: &Page) -> String {
    page.blocks.inspect(|rows| {
        let blocks: Vec<_> = rows.iter().map(canonical).collect();
        hash((&page.title, &page.icon, blocks))
    })
}

// Only compare fields that represent shared content. A fold, a local comment
// or a column resize must never become a pending upload.
fn block_version(kind: &str, value: &Value) -> String {
    if kind == "image" && value["file"].is_object() {
        let mut clean = value.clone();
        let file = &mut clean["file"];
        file["expiry_time"] = Value::Null;
        if let Some(url) = file["url"].as_str() {
            file["url"] = Value::String(url.split('?').next().unwrap_or_default().to_owned());
        }
        return hash(clean);
    }
    hash(value)
}
fn canonical(block: &Block) -> Block {
    let mut b = block.clone();
    b.presentation = None;
    b.image_layout = None;
    // Older builds let the caption's block menu set a color on an image.
    // Notion accepts rich text colors in captions, but no image block color.
    if b.image.is_some() {
        b.color = None;
    }
    b.set_toggle_open(true);
    if b.color.is_some_and(|c| c.tint().is_none()) {
        b.color = None;
    }
    b.threads.clear();
    b.marks.without_comment_ids();
    if let Some(code) = &mut b.code {
        code.wrap = false;
        code.language = if code.language == "Rocq" {
            "coq".into()
        } else {
            code.language.to_ascii_lowercase()
        };
    }
    if let Some(t) = &mut b.table {
        t.widths.fill(crate::reference::CELL_WIDTH);
        t.row_keys.clear();
        t.column_keys.clear();
        for cell in t.rows.iter_mut().flatten() {
            cell.marks.without_comment_ids();
        }
    }
    b
}

fn retain_local(block: &mut Block, prior: &Block) {
    if block.image.is_some() && prior.image.is_some() {
        block.image_layout = prior.image_layout;
        block.color = prior.color;
    }
    if let (
        Some(Presentation::Card {
            label,
            symbol,
            kind,
            ..
        }),
        Some(Presentation::Card {
            kind: prior_kind,
            label: old,
            symbol: icon,
            ..
        }),
    ) = (&mut block.presentation, &prior.presentation)
        && kind == prior_kind
    {
        label.clone_from(old);
        symbol.clone_from(icon);
    }
    if block.presentation.is_none()
        && block.text == prior.text
        && prior.marks == block.marks
        && matches!(prior.presentation, Some(Presentation::Mention(_)))
    {
        block.presentation.clone_from(&prior.presentation);
    }
    if let Some(open) = prior.toggle_open() {
        block.set_toggle_open(open);
    }
    if let (Some(code), Some(old)) = (&mut block.code, &prior.code) {
        code.wrap = old.wrap;
        if code.language.eq_ignore_ascii_case(&old.language) {
            code.language.clone_from(&old.language);
        }
    }
    let mut pending: HashSet<_> = prior.thread_ids().collect();
    let mut restore =
        |old: &crate::rich_text::Marks, new: &mut crate::rich_text::Marks, len: usize| {
            old.visit(0..len, |range, style| {
                if !style.threads.is_empty() {
                    for id in &style.threads {
                        pending.remove(id);
                    }
                    new.apply(range, |s| s.threads.clone_from(&style.threads));
                }
            });
        };
    if block.text == prior.text {
        restore(&prior.marks, &mut block.marks, prior.text.len());
    }
    if let (Some(t), Some(old)) = (&mut block.table, &prior.table) {
        tables::restore(t, old, &mut restore);
    }
    // If the quoted text changed, retain the discussion on the block instead
    // of attaching it to an unrelated range of bytes.
    block.threads = pending.into_iter().collect();
    block.threads.sort_unstable();
}

impl Link {
    pub(crate) fn block_url(&self, key: BlockId) -> Option<String> {
        let (id, _) = self.keys.iter().find(|(_, k)| **k == key)?;
        Some(format!(
            "https://www.notion.so/{}#{}",
            self.remote.replace('-', ""),
            id.replace('-', "")
        ))
    }

    pub(crate) fn same_baseline(&self, other: &Self) -> bool {
        self.baseline == other.baseline
    }

    pub fn dirty(&self, p: &Page) -> bool {
        self.baseline != fingerprint(p)
    }
}

impl Workspace {
    // Only migrate once after authenticating the matching workspace.
    // A pre-upgrade edit may have been intentionally local.
    pub fn configure_auto_sync(&mut self, bot: &str) -> bool {
        let mut changed = false;
        for (&id, link) in &mut self.notion {
            if !link.auto_configured && link.bot == bot {
                link.automatic = self
                    .pages
                    .get(id)
                    .is_some_and(|p| !p.trashed && !link.dirty(p));
                link.auto_configured = true;
                changed = true;
            }
        }
        changed
    }

    pub fn notion_job(&self, remote: String, mode: Mode) -> Result<Job> {
        let remote = api::id(&remote)?;
        let id = self
            .notion
            .iter()
            .find_map(|(&i, l)| (l.remote == remote).then_some(i));
        let mut previous = None;
        let mut local = None;
        if let Some(i) = id {
            ensure!(self.live(i), "Restore this page from Trash before syncing.");
            let page = &self.pages[i];
            let link = &self.notion[&i];
            ensure!(!page.locked, "Unlock this local page before syncing.");
            ensure!(
                !matches!(mode, Mode::Auto | Mode::Recheck) || link.automatic,
                "Auto sync is paused for this page."
            );
            ensure!(
                !matches!(mode, Mode::Pull | Mode::Recheck) || !link.dirty(page),
                "Local edits are pending. Send them or unlink to keep a separate copy."
            );
            ensure!(
                mode != Mode::Recover || link.dirty(page),
                "No local edits to save."
            );
            previous = Some(link.clone());
            local = Some(page.clone());
        } else {
            ensure!(mode == Mode::Pull, "Link this page before sending changes.");
        }
        Ok(Job {
            id,
            remote,
            mode,
            allow_recovery: !self.pause_imports,
            database: previous.as_ref().is_some_and(|l| l.database.is_some()),
            local,
            previous,
        })
    }

    pub fn apply_notion(&mut self, update: Update) -> Result<usize> {
        let Update {
            job,
            page,
            mut link,
            ..
        } = update;
        if let Some(i) = job.id {
            ensure!(
                self.live(i) && self.notion.get(&i) == job.previous.as_ref(),
                "The link changed during sync."
            );
            let original = job.local.as_ref().unwrap();
            if job.mode == Mode::Recover {
                ensure!(
                    !self.pause_imports || !job.allow_recovery,
                    "Downloads paused during sync."
                );
                ensure!(
                    self.pages[i] == *original && !original.locked,
                    "The draft changed during refresh. Try again."
                );
                let mut copy = original.clone();
                copy.title = format!("{} (local draft)", original.name());
                copy.favorite = false;
                copy.created = Some(now());
                for b in &mut copy.blocks {
                    b.key = Default::default();
                    b.detach_threads();
                    if b.kind == Kind::Page {
                        b.kind = Kind::Text;
                        b.target = None;
                    }
                }
                link.saved_draft = Some(self.pages.len());
                self.pages.push(copy);
                link.automatic = true;
                link.recover_from_notion = false;
            }
            let current = &mut self.pages[i];
            ensure!(!current.locked, "The page was locked during sync.");
            // If we just sent a snapshot, newer keystrokes stay pending.
            if fingerprint(current) != fingerprint(original) {
                ensure!(
                    fingerprint(&page) == fingerprint(original),
                    "Local edits arrived during sync. Both versions were kept. Retry to compare."
                );
            } else {
                let mut blocks = page.blocks;
                let prior: HashMap<_, _> = current.blocks.iter().map(|b| (b.key, b)).collect();
                for b in &mut blocks {
                    if let Some(old) = prior.get(&b.key) {
                        retain_local(b, old);
                    }
                }
                if current.cover == job.previous.as_ref().unwrap().cover {
                    if page.cover != current.cover {
                        current.cover_position = None;
                    }
                    current.cover.clone_from(&page.cover);
                }
                if current.title != page.title
                    || current.icon != page.icon
                    || current.blocks != blocks
                {
                    current.title = page.title;
                    current.icon = page.icon;
                    current.blocks = blocks;
                    current.mark_edited();
                }
            }
            self.notion.insert(i, link);
            Ok(i)
        } else {
            ensure!(
                !self.notion.values().any(|l| l.remote == link.remote),
                "Page already linked in another window."
            );
            let i = self.pages.len();
            self.pages.push(page);
            self.notion.insert(i, link);
            Ok(i)
        }
    }
}

fn children(api: &mut impl Api, parent: &str) -> Result<Vec<Value>> {
    let mut list = Vec::new();
    let mut cursors = HashSet::new();
    let base = format!("blocks/{parent}/children?page_size=100");
    let mut path = base.clone();
    loop {
        let mut result = api.get(&path)?;
        let items = result["results"]
            .as_array_mut()
            .context("Invalid Notion block list.")?;
        list.append(items);
        ensure!(list.len() <= 10000, "Too many blocks on this page.");
        if !result["has_more"]
            .as_bool()
            .context("Missing Notion pagination status.")?
        {
            return Ok(list);
        }
        let cursor = result["next_cursor"]
            .as_str()
            .context("Missing Notion cursor.")?;
        ensure!(
            !cursor.is_empty() && cursors.insert(cursor.to_owned()) && cursors.len() <= 150,
            "Invalid pagination."
        );
        path = format!(
            "{base}&start_cursor={}",
            url::form_urlencoded::byte_serialize(cursor.as_bytes()).collect::<String>()
        );
    }
}

fn descend(
    api: &mut impl Api,
    parent: &str,
    level: u16,
    seen: &mut HashSet<String>,
    out: &mut Vec<Row>,
) -> Result<()> {
    ensure!(level <= 48, "Page exceeds the nesting limit.");
    for value in children(api, parent)? {
        let remote = api::id(value["id"].as_str().unwrap_or_default())?;
        ensure!(
            seen.insert(remote.clone()) && seen.len() <= 10000,
            "Duplicate or excessive Notion blocks."
        );
        let kind = value["type"]
            .as_str()
            .context("Missing Notion type.")?
            .to_owned();
        let table = if kind == "table" {
            Some(children(api, &remote)?)
        } else {
            None
        };
        let cells = tables::inspect(table.as_deref(), seen)?;
        let (mut block, writable) = blocks::decode(&value, level, table)?;
        if kind == "callout" {
            block.callout_icon = Some(media::callout_icon(api, &value["callout"]["icon"]));
        }
        if kind == "image" {
            block.image = api.picture(&value["image"]);
            if block.image.is_none() {
                block.text = format!("[Image unavailable] {}", block.text);
                block.marks = Default::default();
            }
        }
        let nested = !matches!(
            kind.as_str(),
            "child_database" | "child_page" | "table" | "link_to_page"
        ) && (blocks::can_parent(&block) || block.kind.is_heading());
        if block.image.is_none() {
            block.presentation = presentation::describe(&kind, &remote, &value[&kind]);
        }
        let version = block_version(&kind, &value[&kind]);
        out.push(Row {
            remote: remote.clone(),
            kind,
            block,
            writable,
            version,
            cells,
        });
        if nested
            && value["has_children"]
                .as_bool()
                .context("Missing child status.")?
        {
            descend(api, &remote, level + 1, seen, out)?;
        }
    }
    Ok(())
}

fn metadata(api: &mut impl Api, id: &str) -> Result<Value> {
    let value = api.get(&format!("pages/{id}"))?;
    ensure!(
        value["object"] == "page" && api::id(value["id"].as_str().unwrap_or_default())? == id,
        "Unexpected Notion page."
    );
    ensure!(
        value["in_trash"] != true && value["archived"] != true && value["is_archived"] != true,
        "Page is in Notion Trash. Local data was kept."
    );
    ensure!(
        value["last_edited_time"].is_string(),
        "Missing Notion revision."
    );
    Ok(value)
}

fn fetch(api: &mut impl Api, id: &str, meta: &Value) -> Result<Snapshot> {
    let title = meta["properties"]
        .as_object()
        .and_then(|props| props.values().find(|p| p["type"] == "title"))
        .and_then(|p| p["title"].as_array())
        .context("Missing Notion title.")?
        .iter()
        .map(|r| r["plain_text"].as_str().context("Incomplete page title."))
        .collect::<Result<String>>()?;
    let mut rows = Vec::new();
    descend(api, id, 0, &mut HashSet::new(), &mut rows)?;
    if rows.is_empty() {
        rows.push(Row {
            remote: String::new(),
            kind: String::new(),
            writable: false,
            version: String::new(),
            cells: Vec::new(),
            block: Block::default(),
        });
    }
    ensure!(
        metadata(api, id)?["last_edited_time"] == meta["last_edited_time"],
        "Notion changed during download. Retry sync."
    );
    Ok(Snapshot {
        title,
        icon: media::icon(api, &meta["icon"]),
        cover: api
            .cover(&meta["cover"])
            .map(|p| p.path)
            .unwrap_or_default(),
        rows,
    })
}

fn materialize(snapshot: &mut Snapshot, old: Option<&Link>) -> Page {
    let mut page = Page {
        title: snapshot.title.clone(),
        icon: snapshot.icon.clone(),
        cover: snapshot.cover.clone(),
        created: Some(now()),
        edited: Some(now()),
        ..Default::default()
    };
    for row in &mut snapshot.rows {
        if let Some(key) = old.and_then(|link| link.keys.get(&row.remote)) {
            row.block.key = *key;
        }
        if row.block.presentation.is_none() {
            row.block.presentation = presentation::describe(&row.kind, &row.remote, &Value::Null);
        }
        tables::bind(row, old.and_then(|link| link.tables.get(&row.remote)));
        page.blocks.push(row.block.clone());
    }
    page.normalize_levels();
    for (row, block) in snapshot.rows.iter_mut().zip(&page.blocks) {
        row.block.clone_from(block);
    }
    page
}

impl Job {
    pub fn run(
        self,
        token: String,
        bot: String,
        file: &Path,
        uploads: Uploads,
        interrupt: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    ) -> Result<Update> {
        let mut api = api::Notion::connect(token)?;
        // Only interrupt read-only jobs. A write may already have a remote effect.
        if self.mode == Mode::Pull
            || self.mode == Mode::Recheck
            || (self.mode == Mode::Auto
                && self
                    .previous
                    .as_ref()
                    .zip(self.local.as_ref())
                    .is_some_and(|(link, page)| !link.dirty(page)))
        {
            api.interrupt = interrupt;
        }
        api.uploads = uploads;
        api.media = Some(media::Store::new(file));
        let db = cache::open(file).ok();
        let result = self.execute(&mut api, bot, db.as_ref());
        api.check_interrupt()?;
        result
    }

    // A single existing top-level paragraph or checkbox can be safely checked
    // directly. Never infer ownership from a cached ID alone, or acknowledge
    // an unverified write. Nested and structural edits use the full planner.
    fn quick_edit(&self, api: &mut impl Api, meta: &Value) -> Result<Option<(Page, Link, usize)>> {
        let (Some(old), Some(local)) = (&self.previous, &self.local) else {
            return Ok(None);
        };
        let Some(head) = &old.head else {
            return Ok(None);
        };
        if old.order.len() != local.blocks.len()
            || old.order.is_empty()
            || head.title != hash(&local.title)
            || head.icon != hash(&local.icon)
            || (!old.revision.is_empty()
                && old.revision != meta["last_edited_time"].as_str().unwrap_or_default())
        {
            return Ok(None);
        }
        let mut changed = None;
        for (b, id) in local.blocks.iter().zip(&old.order) {
            if old.keys.get(id) != Some(&b.key) {
                return Ok(None);
            }
            if old.originals.get(id) != Some(&hash(canonical(b))) {
                if changed.is_some()
                    || b.level != 0
                    || !matches!(b.kind, Kind::Text | Kind::Todo(_))
                    || b.image.is_some()
                    || b.presentation.is_some()
                {
                    return Ok(None);
                }
                changed = Some((b, id));
            }
        }
        let Some((b, id)) = changed else {
            return Ok(None);
        };
        ensure!(meta["is_locked"] != true, "The Notion page is locked.");
        let path = format!("blocks/{id}");
        let check = api.get(&path)?;
        let belongs = |v: &Value| {
            api::id(v["id"].as_str().unwrap_or_default()).ok().as_ref() == Some(id)
                && api::id(v["parent"]["page_id"].as_str().unwrap_or_default())
                    .ok()
                    .as_ref()
                    == Some(&self.remote)
                && v["in_trash"] != true
                && v["archived"] != true
        };
        let kind = check["type"].as_str().unwrap_or_default();
        if !belongs(&check) || !matches!(kind, "paragraph" | "to_do") {
            return Ok(None);
        }
        let (mut current, writable) = blocks::decode(&check, 0, None)?;
        current.key = b.key;
        let mut intended = canonical(b);
        let mut sent = 0;
        if canonical(&current) != intended {
            if old.originals.get(id) != Some(&hash(canonical(&current))) {
                intended = publish::merge_text(old, id, &intended, &canonical(&current))
                    .context("Both copies changed. Save a local draft and refresh from Notion.")?;
            }
            let row = Row {
                remote: id.clone(),
                kind: kind.to_owned(),
                block: current,
                writable,
                version: hash(&check[kind]),
                cells: vec![],
            };
            let Some(body) = blocks::patch(&intended, &row)? else {
                return Ok(None);
            };
            api::validate_size(&body)?;
            let saved = api.request(&path, Some(&body))?;
            ensure!(
                belongs(&saved) && saved["type"] == kind,
                "Unexpected Notion block response."
            );
            let (mut confirmed, _) = blocks::decode(&saved, 0, None)?;
            confirmed.key = b.key;
            ensure!(
                canonical(&confirmed) == intended,
                "Notion returned a different value. Your local edit was kept."
            );
            sent = 1;
        }
        let mut link = old.clone();
        link.originals.insert(id.clone(), hash(&intended));
        let mut page = local.clone();
        if let Some(block) = page.blocks.iter_mut().find(|item| item.key == b.key) {
            if block.text != intended.text {
                *block = intended.clone();
            }
        }
        if kind == "paragraph"
            && writable
            && intended.marks.is_empty()
            && intended.text.len() <= 64000
        {
            link.plain_base.insert(id.clone(), intended.text.clone());
        } else {
            link.plain_base.remove(id);
        }
        link.baseline = fingerprint(&page);
        link.synced = now();
        // Force the next remote poll to fetch concurrent edits to other blocks.
        link.revision.clear();
        Ok(Some((page, link, sent)))
    }

    fn execute(
        mut self,
        api: &mut impl Api,
        bot: String,
        db: Option<&rusqlite::Connection>,
    ) -> Result<Update> {
        let old = self.previous.as_ref();
        ensure!(
            old.is_none_or(|l| l.bot == bot),
            "This page belongs to a different Notion connection. Unlink before changing accounts."
        );
        if self.database {
            return database::execute(self, api, bot);
        }
        let dirty = self.mode != Mode::Recover
            && self
                .local
                .as_ref()
                .zip(old)
                .is_some_and(|(p, l)| l.dirty(p));
        let mut meta = metadata(api, &self.remote)?;
        let revision = |v: &Value| {
            v["last_edited_time"]
                .as_str()
                .unwrap_or_default()
                .to_owned()
        };
        let cache_key = hash(("page-v3", &bot, &self.remote));
        if self.mode == Mode::Auto
            && dirty
            && let Some((page, link, sent)) = self.quick_edit(api, &meta)?
        {
            if let Some(db) = db {
                let _ = db.execute("DELETE FROM snapshots WHERE page=?1", [&cache_key]);
            }
            return Ok(Update {
                job: self,
                page,
                link,
                sent,
            });
        }
        let cached = if self.mode == Mode::Auto
            && !dirty
            && old.is_some_and(|l| {
                !l.revision.is_empty() && l.revision == revision(&meta) && l.missing == 0
            }) {
            db.and_then(|db| cache::read(db, &cache_key, &revision(&meta)))
        } else {
            None
        };
        let fresh = cached.is_none();
        let mut snapshot = match cached {
            Some(data) => data,
            None => fetch(api, &self.remote, &meta)?,
        };
        let mut page = materialize(&mut snapshot, old);
        let mut sent = 0;
        if dirty {
            ensure!(meta["is_locked"] != true, "The Notion page is locked.");
            match publish::Plan::prepare(&self, &mut snapshot, &meta, db) {
                Ok(mut plan) => {
                    sent = plan.send(api, &snapshot, db)?;
                    if sent > 0 {
                        meta = metadata(api, &self.remote)?;
                        snapshot = fetch(api, &self.remote, &meta)?;
                    }
                    page = materialize(&mut snapshot, Some(&plan.mapping));
                    plan.verify(&page)?;
                }
                // No writes have started. Keep both versions atomically, and
                // revalidate the exact local page in apply_notion before switching.
                Err(e)
                    if self.mode == Mode::Auto
                        && self.allow_recovery
                        && api.missing() == 0
                        && e.is::<publish::ConcurrentInsert>() =>
                {
                    self.mode = Mode::Recover;
                    page = materialize(&mut snapshot, old);
                }
                Err(e) => return Err(e),
            }
        }
        if fresh
            && api.missing() == 0
            && let Some(db) = db
        {
            let _ = cache::write(db, &cache_key, &revision(&meta), &snapshot);
        }
        let link = Link {
            remote: self.remote.clone(),
            bot,
            automatic: old.is_none_or(|l| l.automatic),
            auto_configured: true,
            recover_from_notion: false,
            revision: revision(&meta),
            cover: page.cover.clone(),
            missing: api.missing(),
            children: snapshot
                .rows
                .iter()
                .filter(|r| r.kind == "child_page")
                .map(|r| r.remote.clone())
                .collect(),
            baseline: fingerprint(&page),
            head: Some(publish::head(&meta, &snapshot)?),
            database: None,
            saved_draft: old.and_then(|l| l.saved_draft),
            comments: old.map(|l| l.comments.clone()).unwrap_or_default(),
            tables: snapshot.rows.iter().filter_map(tables::index).collect(),
            order: snapshot
                .rows
                .iter()
                .filter(|r| !r.remote.is_empty())
                .map(|r| r.remote.clone())
                .collect(),
            keys: snapshot
                .rows
                .iter()
                .map(|r| (r.remote.clone(), r.block.key))
                .collect(),
            plain_base: snapshot
                .rows
                .iter()
                .filter(|r| {
                    r.kind == "paragraph"
                        && r.writable
                        && r.block.marks.is_empty()
                        && r.block.text.len() <= 64000
                })
                .map(|r| (r.remote.clone(), r.block.text.clone()))
                .collect(),
            originals: snapshot
                .rows
                .iter()
                .map(|r| (r.remote.clone(), hash(canonical(&r.block))))
                .collect(),
            synced: now(),
        };
        Ok(Update {
            job: self,
            page,
            link,
            sent,
        })
    }
}

#[derive(Clone, Debug)]
pub struct Found {
    pub id: String,
    pub database: bool,
    pub revision: String,
}
impl Workspace {
    pub fn unresolved_databases(&self) -> Vec<String> {
        let known: HashSet<_> = self
            .notion
            .values()
            .filter_map(|l| l.database.as_ref())
            .flat_map(|db| db.parent.iter().chain(db.views.iter().map(|v| &v.database)))
            .map(String::as_str)
            .collect();
        let mut ids = HashSet::new();
        for &id in self.notion.keys().filter(|id| self.live(**id)) {
            for block in &self.pages[id].blocks {
                if let Some(Presentation::Card { kind, remote, .. }) = &block.presentation
                    && kind == "child_database"
                    && !known.contains(remote.as_str())
                    && !self.excluded.contains(remote)
                {
                    ids.insert(remote.clone());
                }
            }
        }
        ids.into_iter().collect()
    }
    pub fn local_target(&self, remote: &str) -> Option<usize> {
        let mut database = None;
        let mut ambiguous = false;
        for (&id, l) in &self.notion {
            if !self.live(id) {
                continue;
            }
            if l.remote == remote {
                return Some(id);
            }
            if l.database
                .as_ref()
                .is_some_and(|d| d.contains_database(remote))
            {
                ambiguous |= database.replace(id).is_some();
            }
        }
        if ambiguous { None } else { database }
    }
}

fn include_sources(api: &mut impl Api, items: &mut Vec<Found>, parents: Vec<String>) {
    let mut seen: HashSet<_> = items.iter().map(|p| p.id.clone()).collect();
    // Search can omit the data sources behind a shared child_database.
    // Keep access failures on one database from blocking unrelated pages.
    for parent in parents.into_iter().take(20) {
        if let Ok(sources) = database::sources_with(api, &parent) {
            for source in sources {
                if seen.insert(source.id.clone()) {
                    items.push(Found {
                        id: source.id,
                        database: true,
                        revision: String::new(),
                    });
                }
            }
        }
    }
}
pub fn discover(
    token: String,
    parents: Vec<String>,
    need_name: bool,
    interrupt: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
) -> Result<(Option<String>, Vec<Found>)> {
    let mut api = api::Notion::connect(token)?;
    api.interrupt = interrupt;
    let name = if need_name {
        api.get("users/me")
            .ok()
            .and_then(|u| u["bot"]["workspace_name"].as_str().map(str::to_string))
    } else {
        None
    };
    let mut items = discover_with(&mut api)?;
    include_sources(&mut api, &mut items, parents);
    api.check_interrupt()?;
    Ok((name, items))
}
fn discover_with(api: &mut impl Api) -> Result<Vec<Found>> {
    let mut body = serde_json::json!({"page_size":100});
    let mut seen = HashSet::new();
    let mut cursors = HashSet::new();
    let mut pages = Vec::new();
    loop {
        let response = api.request("search", Some(&body))?;
        for p in response["results"]
            .as_array()
            .context("Invalid Notion search results.")?
        {
            if !matches!(p["object"].as_str(), Some("page" | "data_source"))
                || p["in_trash"] == true
                || p["archived"] == true
                || p["is_archived"] == true
            {
                continue;
            }
            let Ok(id) = api::id(p["id"].as_str().unwrap_or_default()) else {
                continue;
            };
            if seen.insert(id.clone()) {
                pages.push(Found {
                    id,
                    database: p["object"] == "data_source",
                    revision: p["last_edited_time"]
                        .as_str()
                        .unwrap_or_default()
                        .to_owned(),
                });
            }
        }
        if !response["has_more"]
            .as_bool()
            .context("Missing pagination status.")?
        {
            return Ok(pages);
        }
        let next = response["next_cursor"]
            .as_str()
            .context("Incomplete search results.")?;
        ensure!(
            !next.is_empty() && cursors.insert(next.to_string()) && cursors.len() <= 1000,
            "Too many search results. Link individual pages."
        );
        body["start_cursor"] = next.into();
    }
}
