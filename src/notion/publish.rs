//! Plan and validate all changes before the first write. Existing blocks keep
//! their Notion IDs. Moving or replacing content via delete/recreate would
//! invalidate external links and discussions, so those actions stay local.
use super::*;
use rusqlite::Connection;
use serde_json::json;

const CONFLICT: &str = "Both copies changed. Keep a local copy and refresh the Notion version.";
const STRUCTURE: &str =
    "Block order or nesting changed. Move or remove existing blocks in Notion, then pull.";
#[derive(Debug)]
pub(super) struct ConcurrentInsert;
impl std::fmt::Display for ConcurrentInsert {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(UNKNOWN)
    }
}
impl std::error::Error for ConcurrentInsert {}

const UNKNOWN: &str =
    "Notion has different blocks. Check for a previous insert before sending again.";

// Merge only two strictly disjoint replacements of an identical plain-text
// baseline. A shared boundary, changed style or stale baseline is a conflict.
fn replacement<'a>(base: &str, edited: &'a str) -> (usize, usize, &'a str) {
    let left = base
        .chars()
        .zip(edited.chars())
        .take_while(|(a, b)| a == b)
        .map(|(c, _)| c.len_utf8())
        .sum::<usize>();
    let right = base[left..]
        .chars()
        .rev()
        .zip(edited[left..].chars().rev())
        .take_while(|(a, b)| a == b)
        .map(|(c, _)| c.len_utf8())
        .sum::<usize>();
    (
        left,
        base.len() - right,
        &edited[left..edited.len() - right],
    )
}
pub(super) fn merge_text(old: &Link, id: &str, local: &Block, other: &Block) -> Option<Block> {
    if local.kind != Kind::Text || !local.marks.is_empty() || !other.marks.is_empty() {
        return None;
    }
    let base = old.plain_base.get(id)?;
    let mut original = local.clone();
    original.text.clone_from(base);
    if old.originals.get(id) != Some(&hash(&original)) {
        return None;
    }
    let mut right = other.clone();
    right.text.clone_from(base);
    if right != original || local.text == *base || other.text == *base {
        return None;
    }
    let mut changes = [
        replacement(base, &local.text),
        replacement(base, &other.text),
    ];
    changes.sort_by_key(|c| c.0);
    if changes[0].1 >= changes[1].0 {
        return None;
    }
    for (start, end, insert) in changes.into_iter().rev() {
        original.text.replace_range(start..end, insert);
    }
    Some(original)
}

pub(super) struct Edit {
    pub id: String,
    pub kind: String,
    pub version: String,
    pub body: Value,
}

impl Edit {
    pub fn block(row: &Row, body: Value) -> Self {
        Self {
            id: row.remote.clone(),
            kind: row.kind.clone(),
            version: row.version.clone(),
            body,
        }
    }

    fn send(&self, api: &mut impl Api, count: usize) -> Result<()> {
        let path = format!("blocks/{}", self.id);
        let check = api.get(&path)?;
        ensure!(
            api::id(check["id"].as_str().unwrap_or_default())? == self.id
                && check["type"] == self.kind
                && check["in_trash"] != true
                && check["archived"] != true
                && block_version(&self.kind, &check[&self.kind]) == self.version,
            "Notion changed before upload. Stopped after {count} confirmed changes."
        );
        let saved = api.request(&path, Some(&self.body)).with_context(|| {
            format!("Stopped after {count} confirmed changes. Check Notion before retrying.")
        })?;
        ensure!(
            api::id(saved["id"].as_str().unwrap_or_default())? == self.id,
            "Unexpected Notion block response."
        );
        Ok(())
    }
}

fn title(meta: &Value) -> Result<(&str, &Value)> {
    let (name, field) = meta["properties"]
        .as_object()
        .and_then(|props| props.iter().find(|(_, v)| v["type"] == "title"))
        .context("Missing Notion title.")?;
    Ok((field["id"].as_str().unwrap_or(name), &field["title"]))
}

pub(super) fn head(meta: &Value, snapshot: &Snapshot) -> Result<Head> {
    Ok(Head {
        title: hash(&snapshot.title),
        icon: hash(&snapshot.icon),
        title_source: hash(title(meta)?),
        icon_source: hash(&meta["icon"]),
    })
}

fn page_patch(
    local: &Page,
    old: &Link,
    current: &Head,
    meta: &Value,
    expected: &mut Page,
) -> Result<Value> {
    let mut body = json!({});
    if local.title != expected.title {
        let previous = old.head.as_ref().context(CONFLICT)?;
        if hash(&local.title) != previous.title {
            // A new page starts with no baseline. Its first rename can be
            // acknowledged before later typing and the body have been sent.
            // Only complete a strict extension of the plain title. The title
            // source is checked again immediately before PATCH.
            let continuing = old.baseline.is_empty()
                && old.synced == 0
                && old.keys.is_empty()
                && previous.title == hash("")
                && !expected.title.is_empty()
                && local.title.starts_with(&expected.title);
            ensure!(
                current.title_source == previous.title_source || continuing,
                "{CONFLICT}"
            );
            let (property, items) = title(meta)?;
            let (_, marks, writable) = blocks::rich(items)?;
            ensure!(
                writable && marks.is_empty() && items.as_array().is_some_and(|a| a.len() < 25),
                "The page title contains formatting, a mention or incomplete content. Rename it in Notion."
            );
            body["properties"] = json!({(property):{"title":blocks::plain(&local.title)?}});
            expected.title.clone_from(&local.title);
        }
    }
    if local.icon != expected.icon {
        let previous = old.head.as_ref().context(CONFLICT)?;
        if hash(&local.icon) != previous.icon {
            ensure!(current.icon_source == previous.icon_source, "{CONFLICT}");
            ensure!(
                meta["icon"].is_null() || meta["icon"]["type"] == "emoji",
                "Keep the existing Notion icon or change it in Notion."
            );
            body["icon"] = blocks::icon(&local.icon)?;
            expected.icon.clone_from(&local.icon);
        }
    }
    Ok(body)
}

struct Add {
    picture: Option<media::Picture>,
    key: BlockId,
    original: String,
    body: Value,
}

struct Batch {
    parent: Option<BlockId>,
    after: Option<BlockId>,
    items: Vec<Add>,
}

impl Batch {
    fn body(&self, after: Option<&str>) -> Value {
        let position = match after {
            Some(id) => json!({"type":"after_block","after_block":{"id":id}}),
            None => json!({"type":"start"}),
        };
        json!({"position":position,"children":self.items.iter().map(|a| &a.body).collect::<Vec<_>>()})
    }
}

fn batches(
    local: &Page,
    known: &HashMap<BlockId, String>,
    rows: &HashMap<BlockId, &Row>,
) -> Result<Vec<Batch>> {
    let mut stack = Vec::<&Block>::new();
    let mut last = HashMap::new();
    let mut batches = Vec::<Batch>::new();
    let mut bytes = 0usize;
    let mut total = 0usize;
    for b in &local.blocks {
        let level = usize::from(b.level);
        ensure!(
            level <= 48 && level <= stack.len(),
            "Invalid block nesting."
        );
        stack.truncate(level);
        let parent = stack.last().map(|p| p.key);
        let after = last.insert(parent, b.key);
        if !known.contains_key(&b.key) {
            if let Some(p) = stack.last() {
                ensure!(
                    blocks::can_parent(p)
                        && rows
                            .get(&p.key)
                            .is_none_or(|r| r.block.kind != Kind::Text || r.kind == "paragraph"),
                    "This parent cannot accept nested blocks in Notion."
                );
            }
            let clean = canonical(b);
            let body = if let Some(pic) = &clean.image {
                ensure!(
                    pic.pasted() && b.presentation.is_none() && b.kind == Kind::Text,
                    "Only new pasted images can be uploaded."
                );
                json!({"object":"block","type":"image","image":{"caption":blocks::encode(&clean.text,&clean.marks)?,"type":"file_upload","file_upload":{"id":"00000000-0000-0000-0000-000000000000"}}})
            } else {
                blocks::new_block(&clean)?
            };
            let len = serde_json::to_vec(&body)?.len() + 1;
            let count = 1 + b.table.as_ref().map_or(0, |t| t.rows.len());
            if batches.last().is_none_or(|batch| {
                batch.parent != parent
                    || batch.items.last().map(|a| a.key) != after
                    || batch.items.len() == 100
                    || bytes + len > 499_800
                    || total + count > 1000
            }) {
                batches.push(Batch {
                    parent,
                    after,
                    items: vec![],
                });
                bytes = 0;
                total = 0;
            }
            bytes += len;
            total += count;
            batches.last_mut().unwrap().items.push(Add {
                key: b.key,
                original: hash(&clean),
                picture: clean.image,
                body,
            });
        }
        stack.push(b);
    }
    for batch in &batches {
        api::validate_size(&batch.body(batch.after.map(|_| "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")))?;
    }
    Ok(batches)
}

fn children_by_parent(
    page: &Page,
    known: &HashMap<BlockId, String>,
) -> HashMap<Option<BlockId>, Vec<String>> {
    let mut stack = vec![];
    let mut groups = HashMap::<_, Vec<String>>::new();
    for b in &page.blocks {
        stack.truncate(b.level.into());
        if let Some(id) = known.get(&b.key) {
            groups
                .entry(stack.last().copied())
                .or_default()
                .push(id.clone());
        }
        stack.push(b.key);
    }
    groups
}

struct Inserts<'a> {
    source: &'a str,
    db: Option<&'a Connection>,
    known: HashMap<BlockId, String>,
    groups: HashMap<Option<BlockId>, Vec<String>>,
}

impl Inserts<'_> {
    fn append(&mut self, api: &mut impl Api, link: &mut Link, mut batch: Batch) -> Result<()> {
        for item in &mut batch.items {
            if let Some(pic) = item.picture.as_ref() {
                item.body["image"]["file_upload"]["id"] = api.upload(item.key, pic)?.into();
            }
        }
        let resolve = |key: &BlockId| self.known.get(key).map(String::as_str).context(STRUCTURE);
        let parent = batch
            .parent
            .as_ref()
            .map(resolve)
            .transpose()?
            .unwrap_or(&link.remote);
        let after = batch.after.as_ref().map(resolve).transpose()?;
        let siblings = self.groups.entry(batch.parent).or_default();
        let before = children(api, parent)?
            .into_iter()
            .map(|v| api::id(v["id"].as_str().unwrap_or_default()))
            .collect::<Result<Vec<_>>>()?;
        ensure!(
            before == *siblings,
            "The insertion point changed in Notion. No further blocks were added."
        );
        let at = if let Some(a) = after {
            siblings.iter().position(|id| id == a).context(STRUCTURE)? + 1
        } else {
            0
        };
        let response = api
            .request(
                &format!("blocks/{parent}/children"),
                Some(&batch.body(after)),
            )
            .context("Could not confirm the insert. Check the Notion page before retrying.")?;
        let values = response["results"].as_array().context(UNKNOWN)?;
        ensure!(
            values.len() == batch.items.len() && response["has_more"] != true,
            "{UNKNOWN}"
        );
        let mut receipts = vec![];
        for (v, add) in values.iter().zip(batch.items) {
            let remote = api::id(v["id"].as_str().unwrap_or_default())?;
            ensure!(
                !link.keys.contains_key(&remote)
                    && remote != link.remote
                    && v["in_trash"] != true
                    && (v["type"].is_null() || v["type"] == add.body["type"]),
                "{UNKNOWN}"
            );
            link.keys.insert(remote.clone(), add.key);
            self.known.insert(add.key, remote.clone());
            receipts.push(cache::Receipt {
                remote,
                key: add.key,
                original: add.original,
            });
        }
        siblings.splice(at..at, receipts.iter().map(|r| r.remote.clone()));
        if let Some(db) = self.db {
            cache::record(db,self.source,&receipts)
                .context("Notion accepted the insert but the local receipt could not be saved. Check Notion before retrying.")?;
        }
        Ok(())
    }
}

pub(super) struct Plan {
    expected: Page,
    pub mapping: Link,
    changes: Vec<Edit>,
    details: Value,
    initial: Head,
    batches: Vec<Batch>,
    source: String,
}

impl Plan {
    pub fn prepare(
        job: &Job,
        snapshot: &mut Snapshot,
        meta: &Value,
        db: Option<&Connection>,
    ) -> Result<Self> {
        let local = job.local.as_ref().context("Missing local page.")?;
        let old = job.previous.as_ref().context("Missing link.")?;
        let mut mapping = old.clone();
        let source = hash((&old.bot, &old.remote, &old.baseline));
        let mut known: HashMap<_, _> = old
            .keys
            .iter()
            .filter(|(id, _)| !id.is_empty())
            .map(|(id, k)| (*k, id.clone()))
            .collect();
        ensure!(
            known.len() == old.keys.len() - usize::from(old.keys.contains_key("")),
            "{STRUCTURE}"
        );
        let mut unique = HashSet::new();
        ensure!(
            local.blocks.len() <= 10000 && local.blocks.iter().all(|b| unique.insert(b.key)),
            "Duplicate or excessive local blocks."
        );
        let placeholder =
            known.is_empty() && local.blocks.len() == 1 && local.blocks[0].empty_placeholder();
        let local_order: Vec<_> = local
            .blocks
            .iter()
            .filter_map(|b| known.get(&b.key).cloned())
            .collect();
        ensure!(
            local_order.len() == known.len() && (old.order.is_empty() || old.order == local_order),
            "{STRUCTURE}"
        );
        let adding = !placeholder && local.blocks.len() > known.len();
        if adding {
            if let Some(db) = db {
                for receipt in cache::receipts(db, &source)? {
                    ensure!(
                        unique.contains(&receipt.key)
                            && !mapping.keys.contains_key(&receipt.remote)
                            && known.insert(receipt.key, receipt.remote.clone()).is_none(),
                        "{UNKNOWN}"
                    );
                    mapping.keys.insert(receipt.remote.clone(), receipt.key);
                    mapping.originals.insert(receipt.remote, receipt.original);
                }
            }
        }

        let mut expected = materialize(snapshot, Some(&mapping));
        // Preserve IDs first observed in this pull for the post-write readback.
        // These blocks came from another editor, so never plan writes to them.
        for row in &snapshot.rows {
            mapping.keys.insert(row.remote.clone(), row.block.key);
        }
        let head = head(meta, snapshot)?;
        let details = page_patch(local, old, &head, meta, &mut expected)?;
        api::validate_size(&details)?;
        let remote_order: Vec<_> = snapshot
            .rows
            .iter()
            .filter(|r| !r.remote.is_empty())
            .map(|r| &r.remote)
            .collect();
        let mut changes = vec![];
        let rows: HashMap<_, _> = snapshot.rows.iter().map(|r| (r.block.key, r)).collect();
        if adding {
            if !local
                .blocks
                .iter()
                .filter_map(|b| known.get(&b.key))
                .eq(remote_order.iter().copied())
            {
                // Never bind an unconfirmed insert to a remote block by content.
                // Only split the copies if both sides have additional blocks.
                if local.blocks.iter().any(|b| !known.contains_key(&b.key))
                    && remote_order
                        .iter()
                        .any(|id| !mapping.originals.contains_key(*id))
                {
                    return Err(ConcurrentInsert.into());
                }
                bail!("{UNKNOWN}");
            }
        } else if old.order.is_empty() && !placeholder {
            ensure!(
                local_order.iter().eq(remote_order.iter().copied()),
                "{STRUCTURE}"
            );
        }
        let new = if adding {
            batches(local, &known, &rows)?
        } else {
            vec![]
        };
        let by_key: HashMap<_, _> = local.blocks.iter().map(|b| (b.key, b)).collect();
        if !adding {
            // A remote-only reorder, deletion or insertion can accompany a text
            // edit. A removed block must have been untouched on this computer.
            for (key, id) in &known {
                if !rows.contains_key(key) {
                    ensure!(
                        old.originals.get(id) == Some(&hash(canonical(by_key[key]))),
                        "{CONFLICT}"
                    );
                }
            }
        }
        let mut merged = HashMap::new();
        for row in &snapshot.rows {
            if row.remote.is_empty() || !known.contains_key(&row.block.key) {
                continue;
            }
            let b = by_key.get(&row.block.key).copied().context(STRUCTURE)?;
            let clean = canonical(b);
            let remote = canonical(&row.block);
            let prior = mapping.originals.get(&row.remote).context(CONFLICT)?;
            let result = if clean == remote {
                clean
            } else if *prior == hash(&clean) {
                ensure!(!adding || clean.level == remote.level, "{STRUCTURE}");
                remote
            } else if row.kind == "table" {
                tables::plan(row, b, old, &mut changes)?
            } else {
                ensure!(clean.level == remote.level, "{STRUCTURE}");
                let clean = if *prior == hash(&remote) {
                    clean
                } else {
                    merge_text(old, &row.remote, &clean, &remote).context(CONFLICT)?
                };
                if let Some(body) = blocks::patch(&clean, row)? {
                    if clean.kind.is_heading()
                        && clean.toggle_open().is_none()
                        && row.block.toggle_open().is_some()
                    {
                        let index = local.blocks.iter().position(|x| x.key == b.key).unwrap();
                        ensure!(
                            local.tree_end(index) == index + 1,
                            "A heading with children must remain a toggle."
                        );
                    }
                    changes.push(Edit::block(row, body));
                }
                clean
            };
            merged.insert(b.key, result);
        }
        if adding {
            expected.blocks.clone_from(&local.blocks);
        }
        for block in &mut expected.blocks {
            if let Some(result) = merged.remove(&block.key) {
                *block = result;
            }
        }
        for edit in &changes {
            api::validate_size(&edit.body)?;
        }
        Ok(Self {
            expected,
            mapping,
            changes,
            details,
            initial: head,
            batches: new,
            source,
        })
    }

    pub fn send(
        &mut self,
        api: &mut impl Api,
        snapshot: &Snapshot,
        db: Option<&Connection>,
    ) -> Result<usize> {
        let mut sent = 0;
        if self.details != json!({}) {
            let check = metadata(api, &self.mapping.remote)?;
            ensure!(
                check["is_locked"] != true && head(&check, snapshot)? == self.initial,
                "{CONFLICT}"
            );
            let saved = api.request(
                &format!("pages/{}", self.mapping.remote),
                Some(&self.details),
            )?;
            ensure!(
                api::id(saved["id"].as_str().unwrap_or_default())? == self.mapping.remote,
                "Unexpected page response."
            );
            sent += 1;
        }
        for edit in &self.changes {
            edit.send(api, sent)?;
            sent += 1;
        }
        if !self.batches.is_empty() {
            let known: HashMap<_, _> = self
                .mapping
                .keys
                .iter()
                .filter(|(id, _)| !id.is_empty())
                .map(|(id, k)| (*k, id.clone()))
                .collect();
            let mut inserts = Inserts {
                source: &self.source,
                db,
                groups: children_by_parent(&self.expected, &known),
                known,
            };
            for batch in self.batches.drain(..) {
                let n = batch.items.len();
                inserts.append(api, &mut self.mapping, batch)?;
                sent += n;
            }
        }
        Ok(sent)
    }

    pub fn verify(&self, page: &Page) -> Result<()> {
        // Readback gives the uploaded image a new CDN cache path. Verify
        // its mapped block and decoded PNG before ignoring that path change.
        let mut expected = self.expected.clone();
        for (block, returned) in expected.blocks.iter_mut().zip(&page.blocks) {
            if block.key == returned.key
                && let (Some(local), Some(remote)) = (&block.image, &returned.image)
                && local.pasted()
                && local.path != remote.path
                && local.width == remote.width
                && local.height == remote.height
                && let Some(a) = crate::emoji::local_path(&local.path)
                && let Some(b) = crate::emoji::local_path(&remote.path)
                && std::fs::read(a)? == std::fs::read(b)?
            {
                block.image.clone_from(&returned.image);
            }
        }
        ensure!(
            fingerprint(&expected) == fingerprint(page),
            "Notion returned different content. The local version was kept."
        );
        Ok(())
    }
}
