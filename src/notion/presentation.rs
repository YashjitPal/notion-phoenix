//! Local rendering hints. Never include them in block patches or change detection.
use super::*;

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub enum Presentation {
    LocalDatabase {
        gallery: bool,
    },
    LocalView(String),
    Group,
    Column(Option<f32>),
    Synced,
    Mention(String),
    Card {
        kind: String,
        remote: String,
        #[serde(default)]
        label: String,
        #[serde(default)]
        symbol: String,
    },
}

pub(super) fn describe(kind: &str, remote: &str, data: &Value) -> Option<Presentation> {
    use Presentation::*;
    match kind {
        "column_list" => Some(Group),
        "column" => Some(Column(
            data["width_ratio"]
                .as_f64()
                .map(|n| n as f32)
                .filter(|n| *n > 0. && *n <= 1.),
        )),
        "synced_block" => Some(Synced),
        "paragraph" => {
            let first = &data["rich_text"][0];
            if first["type"] != "mention" {
                return None;
            }
            let id = first["mention"]["page"]["id"]
                .as_str()
                .or_else(|| first["mention"]["database"]["id"].as_str())?;
            Some(Mention(api::id(id).ok()?))
        }
        "button" | "child_page" | "child_database" | "link_to_page" | "bookmark" | "file"
        | "link_preview" | "image" | "video" | "embed" | "pdf" | "audio" | "unsupported" => {
            let name = if kind == "unsupported" {
                data["block_type"].as_str().unwrap_or("unsupported")
            } else {
                kind
            };
            Some(Card {
                kind: name.into(),
                remote: api::id(remote).ok()?,
                label: String::new(),
                symbol: String::new(),
            })
        }
        _ => None,
    }
}

impl Workspace {
    // Older builds retained the source type only in SQLite. Match by both
    // revision and stable block ID so a local move never mislabels another row.
    pub(crate) fn recover_presentation(&mut self, file: &Path) {
        if self.notion.is_empty() {
            return;
        }
        let Ok(db) = rusqlite::Connection::open_with_flags(
            file.with_extension("notion.sqlite3"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        ) else {
            return;
        };
        let Ok(mut q) = db.prepare("SELECT payload FROM snapshots WHERE page=?1 AND revision=?2")
        else {
            return;
        };
        for (&id, l) in &self.notion {
            let Some(page) = self.pages.get_mut(id) else {
                continue;
            };
            if page.purged || l.database.is_some() {
                continue;
            }
            let key = hash(("page-v3", &l.bot, &l.remote));
            let Ok(raw) = q.query_row(rusqlite::params![key, l.revision], |r| {
                r.get::<_, Vec<u8>>(0)
            }) else {
                continue;
            };
            let Ok(snapshot) = serde_json::from_slice::<Snapshot>(&raw) else {
                continue;
            };
            let mut by_key: HashMap<_, _> = page.blocks.iter_mut().map(|b| (b.key, b)).collect();
            for row in snapshot.rows {
                let Some(&key) = l.keys.get(&row.remote) else {
                    continue;
                };
                let Some(b) = by_key.get_mut(&key) else {
                    continue;
                };
                if b.image.is_some()
                    || b.presentation.is_some()
                    || b.kind != row.block.kind
                    || b.text != row.block.text
                    || b.marks != row.block.marks
                {
                    continue;
                }
                let kind = if row.kind == "unsupported"
                    && row.version == hash(serde_json::json!({"block_type":"button"}))
                {
                    "button"
                } else {
                    &row.kind
                };
                b.presentation = row
                    .block
                    .presentation
                    .or_else(|| describe(kind, &row.remote, &Value::Null));
            }
        }
    }
}
