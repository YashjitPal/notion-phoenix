//! New pages are private by default. A parent must be explicitly selected.
//! Preserve a local receipt before retrying a non-idempotent POST after a crash.
use super::*;
use serde_json::json;
use std::{fs, io::Write};
use uuid::Uuid;

#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub(crate) struct PendingPage {
    pub bot: String,
    pub(crate) parent: Option<String>,
    request: String,
    // Old queued pages and automatic empty placeholders wait for content.
    #[serde(default)]
    pub(crate) explicit: bool,
    #[serde(default)]
    nested: bool,
    #[serde(default)]
    pub(crate) waiting_for: Option<usize>,
}

impl Workspace {
    pub(crate) fn queue_page(&mut self, id: usize, bot: String) {
        self.queue_destination(id, bot, None, true);
    }

    pub(crate) fn queue_destination(
        &mut self,
        id: usize,
        bot: String,
        owner: Option<usize>,
        explicit: bool,
    ) {
        if !self.live(id) || self.notion.contains_key(&id) || self.pending_pages.contains_key(&id) {
            return;
        }
        let parent = match owner {
            None => self.new_page_parent.clone(),
            Some(i) => self
                .notion
                .get(&i)
                .filter(|l| l.bot == bot && l.database.is_none())
                .map(|l| l.remote.clone()),
        };
        let waiting_for = owner.filter(|_| parent.is_none());
        self.pending_pages.insert(
            id,
            PendingPage {
                bot,
                parent,
                explicit,
                nested: owner.is_some(),
                waiting_for,
                request: Uuid::new_v4().to_string(),
            },
        );
    }

    pub(crate) fn retry_creation(&mut self, id: usize, bot: String) {
        if let Some(entry) = self.pending_pages.get_mut(&id) {
            // Retry an explicitly nested page at its original parent even
            // if a different workspace default has been chosen in between.
            if entry.bot != bot {
                return;
            }
            if !entry.nested {
                entry.parent = self.new_page_parent.clone();
            }
            entry.request = Uuid::new_v4().to_string();
            entry.explicit = true;
        } else {
            self.queue_page(id, bot);
        }
    }

    pub(crate) fn ready_page(
        &self,
        bot: &str,
        clock: u64,
        retry: &HashMap<usize, u64>,
    ) -> Option<usize> {
        self.pending_pages.iter().find_map(|(&id, pending)| {
            let page = self.pages.get(id)?;
            (pending.bot == bot
                && self.live(id)
                && !page.locked
                && !self.notion.contains_key(&id)
                && !retry.get(&id).is_some_and(|at| *at > clock)
                && pending.waiting_for.is_none()
                && (pending.explicit
                    || !page.title.trim().is_empty()
                    || self.pending_pages.iter().any(|(&child, entry)| {
                        entry.waiting_for == Some(id) && entry.bot == bot && self.live(child)
                    })
                    || page.blocks.iter().any(|b| !b.empty_placeholder())))
            .then_some(id)
        })
    }

    pub(crate) fn bind_created(
        &mut self,
        id: usize,
        pending: &PendingPage,
        link: Link,
    ) -> Result<()> {
        ensure!(
            self.live(id)
                && self.pending_pages.get(&id) == Some(pending)
                && pending.bot == link.bot
                && !self.notion.contains_key(&id)
                && !self.notion.values().any(|l| l.remote == link.remote),
            "Page changed or is already linked. The local copy is safe."
        );
        self.pending_pages.remove(&id);
        for child in self.pending_pages.values_mut() {
            if child.waiting_for == Some(id) && child.bot == pending.bot {
                child.parent = Some(link.remote.clone());
                child.waiting_for = None;
            }
        }
        if let Some(remote) = &pending.parent
            && let Some(parent) = self
                .notion
                .values_mut()
                .find(|l| &l.remote == remote && l.bot == pending.bot)
        {
            parent.synced = 0;
            parent.revision.clear();
        }
        self.notion.insert(id, link);
        Ok(())
    }
}
impl PendingPage {
    pub(crate) fn create(
        &self,
        token: String,
        bot: String,
        file: &Path,
        title: &str,
    ) -> Result<Link> {
        ensure!(bot == self.bot, "The connected workspace changed.");
        self.create_with(&mut api::Notion::connect(token)?, file, title)
    }

    pub(super) fn create_with(&self, api: &mut impl Api, file: &Path, title: &str) -> Result<Link> {
        let key = Uuid::parse_str(&self.request)?;
        let folder = file.with_extension("creations");
        fs::create_dir_all(&folder)?;
        let receipt = folder.join(format!("{key}.json"));
        let meta = if receipt.try_exists()? {
            // A response may have been lost between POST and recording its ID.
            // Never automatically create a second page in that case.
            let saved = fs::read_to_string(&receipt)?;
            let id = api::id(&saved)
                .context("Creation was interrupted. Check Notion before trying again.")?;
            metadata(api, &id)?
        } else {
            let parent = match &self.parent {
                Some(id) => json!({"type":"page_id","page_id":api::id(id)?}),
                None => json!({"type":"workspace","workspace":true}),
            };
            let body = json!({"parent":parent,"properties":{"title":{"type":"title","title":blocks::plain(title)?}}});
            api::validate_size(&body)?;
            let mut marker = fs::File::create_new(&receipt)?;
            marker.sync_all()?;
            let created = match api.request("pages", Some(&body)) {
                Ok(value) => value,
                Err(e) => {
                    let msg = e.to_string();
                    if msg.starts_with("Could not reach")
                        || msg.starts_with("Notion rejected")
                        || msg.starts_with("Check Insert")
                        || msg.contains("HTTP 429")
                        || msg.contains("Notion is busy")
                        || msg.starts_with("Notion item unavailable")
                    {
                        drop(marker);
                        fs::remove_file(&receipt)?;
                    }
                    return Err(e);
                }
            };
            let remote = api::id(created["id"].as_str().unwrap_or_default())?;
            marker.write_all(remote.as_bytes())?;
            marker.sync_all()?;
            created
        };
        let remote = api::id(meta["id"].as_str().unwrap_or_default())?;
        ensure!(meta["object"] == "page", "Invalid page receipt.");
        // Start from the title acknowledged by Notion. Keep the actual local page,
        // including edits made while creating it. The regular planner sends its body.
        let title = meta["properties"]
            .as_object()
            .and_then(|p| p.values().find(|f| f["type"] == "title"))
            .and_then(|f| f["title"].as_array())
            .context("Missing created page title.")?
            .iter()
            .map(|t| t["plain_text"].as_str().context("Invalid title"))
            .collect::<Result<String>>()?;
        let base = Snapshot {
            title,
            cover: String::new(),
            icon: String::new(),
            rows: vec![],
        };
        Ok(Link {
            remote,
            bot: self.bot.clone(),
            automatic: true,
            auto_configured: true,
            recover_from_notion: false,
            saved_draft: None,
            synced: 0,
            revision: meta["last_edited_time"].as_str().unwrap_or_default().into(),
            missing: 0,
            cover: String::new(),
            children: vec![],
            baseline: String::new(),
            head: Some(publish::head(&meta, &base)?),
            keys: Default::default(),
            originals: Default::default(),
            plain_base: Default::default(),
            order: vec![],
            tables: Default::default(),
            database: None,
            comments: Default::default(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Server {
        attempts: u32,
        offline: bool,
        uncertain: bool,
    }
    impl Api for Server {
        fn request(&mut self, path: &str, body: Option<&Value>) -> Result<Value> {
            if path == "pages" {
                self.attempts += 1;
                assert_eq!(body.unwrap()["parent"]["workspace"], true);
                if self.offline {
                    bail!("Could not reach Notion.")
                }
                if self.uncertain {
                    bail!("No confirmation")
                }
            }
            Ok(
                json!({"id":"11111111111111111111111111111111","object":"page","last_edited_time":"now","properties":{"title":{"type":"title","title":[]}}}),
            )
        }
    }
    #[test]
    fn explicit_blank_pages_and_offline_children_use_their_workspace() -> Result<()> {
        let dir = std::env::temp_dir().join(Uuid::new_v4().to_string());
        let file = dir.join("space.json");
        let mut ws = Workspace::blank();
        assert!(ws.ready_page("a", now(), &HashMap::new()).is_none());
        ws.queue_page(0, "a".into());
        assert_eq!(ws.ready_page("a", now(), &HashMap::new()), Some(0));
        ws.pages.push(Page {
            blocks: vec![Block::default()].into(),
            ..Default::default()
        });
        ws.queue_destination(1, "a".into(), Some(0), true);
        ws.write(&file)?;
        let mut ws = Workspace::read(&file)?;
        assert_eq!(ws.ready_page("other", now(), &HashMap::new()), None);
        let hold = HashMap::from([(0, u64::MAX)]);
        assert_eq!(ws.ready_page("a", now(), &hold), None);
        let parent = ws.pending_pages[&0].clone();
        let mut server = Server {
            attempts: 0,
            offline: false,
            uncertain: false,
        };
        let link = parent.create_with(&mut server, &file, "")?;
        let remote = link.remote.clone();
        ws.bind_created(0, &parent, link)?;
        assert_eq!(ws.ready_page("a", now(), &hold), Some(1));
        ws.new_page_parent = Some("22222222222222222222222222222222".into());
        ws.retry_creation(1, "a".into());
        assert_eq!(ws.pending_pages[&1].parent.as_ref(), Some(&remote));
        ws.pages[1].trashed = true;
        assert_eq!(ws.ready_page("a", now(), &hold), None);
        fs::remove_dir_all(dir)?;
        Ok(())
    }

    #[test]
    fn offline_creation_survives_restart_and_lost_responses() -> Result<()> {
        let dir = std::env::temp_dir().join(Uuid::new_v4().to_string());
        let file = dir.join("space.json");
        let mut ws = Workspace::blank();
        ws.queue_destination(0, "a".into(), None, false);
        assert_eq!(ws.ready_page("a", now(), &HashMap::new()), None);
        ws.pages[0].blocks[0].text = "local".into();
        ws.write(&file)?;
        let mut ws = Workspace::read(&file)?;
        assert_eq!(ws.ready_page("b", now(), &HashMap::new()), None);
        assert_eq!(ws.ready_page("a", now(), &HashMap::new()), Some(0));
        let p = ws.pending_pages[&0].clone();
        let mut server = Server {
            attempts: 0,
            offline: true,
            uncertain: false,
        };
        assert!(p.create_with(&mut server, &file, "").is_err());
        server.offline = false;
        let first = p.create_with(&mut server, &file, "")?;
        let second = p.create_with(&mut server, &file, "")?;
        assert_eq!(first.remote, second.remote);
        assert_eq!(server.attempts, 2);
        ws.bind_created(0, &p, second)?;
        assert!(ws.notion[&0].dirty(&ws.pages[0]) && ws.pending_pages.is_empty());
        let mut p = p;
        p.request = Uuid::new_v4().to_string();
        server.uncertain = true;
        assert!(p.create_with(&mut server, &file, "").is_err());
        assert!(p.create_with(&mut server, &file, "").is_err());
        assert_eq!(server.attempts, 3);
        fs::remove_dir_all(dir)?;
        Ok(())
    }
}
