//! Stateful Notion fixtures. No test contacts a workspace or uses OS credentials.
use super::*;
use crate::table::{Area, Axis, Coord};
use serde_json::json;
use uuid::Uuid;
const PAGE: &str = "11111111111111111111111111111111";

fn text(value: &str) -> Value {
    json!([{"type":"text","plain_text":value,"text":{"content":value}}])
}

fn paragraph(value: &str) -> Value {
    json!({"type":"paragraph","paragraph":{"rich_text":text(value)}})
}

fn block(value: &str, level: u16) -> Block {
    Block {
        text: value.into(),
        level,
        ..Default::default()
    }
}

struct Tree {
    root: Value,
    rows: HashMap<String, Vec<String>>,
    nodes: HashMap<String, Value>,
    calls: Vec<(String, Value)>,
    fail_at: Option<usize>,
    lose_response: bool,
    uploaded: Option<media::Picture>,
    revision: u64,
}

impl Tree {
    fn new(values: Vec<Value>) -> Self {
        let mut tree = Self {
            root: json!({"object":"page","id":PAGE,"icon":null,"is_locked":false,
                "properties":{"Name":{"id":"title","type":"title","title":text("Trip")}}}),
            rows: HashMap::new(),
            nodes: HashMap::new(),
            calls: vec![],
            fail_at: None,
            lose_response: false,
            uploaded: None,
            revision: 1,
        };
        for item in values {
            tree.insert(PAGE, item, usize::MAX);
        }
        tree
    }

    fn insert(&mut self, parent: &str, mut item: Value, at: usize) -> String {
        let id = Uuid::new_v4().simple().to_string();
        let kind = item["type"].as_str().unwrap_or("table_row").to_string();
        item["type"] = json!(kind);
        let children = item[&kind]
            .as_object_mut()
            .unwrap()
            .remove("children")
            .unwrap_or_default();
        item["object"] = json!("block");
        item["id"] = json!(id);
        item["has_children"] = json!(false);
        if let Some(p) = self.nodes.get_mut(parent) {
            p["has_children"] = json!(true);
        }
        let rows = self.rows.entry(parent.to_owned()).or_default();
        rows.insert(at.min(rows.len()), id.clone());
        self.nodes.insert(id.clone(), item);
        if let Some(contents) = children.as_array() {
            for c in contents {
                self.insert(&id, c.clone(), usize::MAX);
            }
        }
        id
    }

    fn run(&mut self, ws: &mut Workspace, mode: Mode) -> Result<usize> {
        self.sync(ws, mode, None)
    }

    fn sync(
        &mut self,
        ws: &mut Workspace,
        mode: Mode,
        db: Option<&rusqlite::Connection>,
    ) -> Result<usize> {
        let job = ws.notion_job(PAGE.into(), mode)?;
        ws.apply_notion(job.execute(self, "bot".into(), db)?)
    }
}

impl Api for Tree {
    fn upload(&mut self, _key: super::BlockId, pic: &media::Picture) -> Result<String> {
        let path = crate::emoji::local_path(&pic.path).unwrap();
        let copy = path.with_file_name("cached.png");
        std::fs::copy(path, &copy)?;
        self.uploaded = Some(media::Picture {
            path: format!("file:{}", copy.display()),
            ..pic.clone()
        });
        Ok(PAGE.into())
    }
    fn picture(&mut self, value: &Value) -> Option<media::Picture> {
        if value["type"] != "file_upload" {
            return None;
        }
        assert_eq!(value["file_upload"]["id"], PAGE);
        self.uploaded.clone()
    }
    fn request(&mut self, path: &str, body: Option<&Value>) -> Result<Value> {
        if let Some(data) = body {
            ensure!(self.fail_at != Some(self.calls.len()), "interrupted");
            self.calls.push((path.into(), data.clone()));
            self.revision += 1;
        }
        if path == "pages" {
            let body = body.context("Expected a page creation")?;
            assert_eq!(
                body["parent"]["page_id"],
                "11111111111111111111111111111111"
            );
            self.root["last_edited_time"] = json!(self.revision.to_string());
            return Ok(self.root.clone());
        }
        if path == format!("pages/{PAGE}") {
            if let Some(patch) = body {
                if let Some(items) = patch["properties"]["title"]["title"].as_array() {
                    let mut title = items.clone();
                    for t in &mut title {
                        t["plain_text"] = t["text"]["content"].clone();
                    }
                    self.root["properties"]["Name"]["title"] = json!(title);
                }
                if let Some(icon) = patch.get("icon") {
                    self.root["icon"] = icon.clone();
                }
            }
            self.root["last_edited_time"] = json!(self.revision.to_string());
            return Ok(self.root.clone());
        }
        let tail = path.strip_prefix("blocks/").context("unknown path")?;
        if let Some((parent, _)) = tail.split_once("/children") {
            let ids = if let Some(data) = body {
                let at = match data["position"]["type"].as_str() {
                    Some("start") => 0,
                    Some("after_block") => {
                        self.rows[parent]
                            .iter()
                            .position(|id| data["position"]["after_block"]["id"] == *id)
                            .unwrap()
                            + 1
                    }
                    _ => bail!("bad insert position"),
                };
                let items = data["children"].as_array().unwrap();
                ensure!(items.len() <= 100);
                let ids = items
                    .iter()
                    .enumerate()
                    .map(|(i, v)| self.insert(parent, v.clone(), at + i))
                    .collect::<Vec<_>>();
                if self.lose_response {
                    bail!("response lost");
                }
                ids
            } else {
                self.rows.get(parent).cloned().unwrap_or_default()
            };
            return Ok(
                json!({"results":ids.iter().map(|id| &self.nodes[id]).collect::<Vec<_>>(),"has_more":false}),
            );
        }
        let node = self.nodes.get_mut(tail).context("missing node")?;
        let kind = node["type"].as_str().unwrap().to_owned();
        if let Some(data) = body {
            node[&kind]
                .as_object_mut()
                .unwrap()
                .extend(data[&kind].as_object().unwrap().clone());
        }
        Ok(node.clone())
    }
}

#[test]
fn empty_child_uses_the_block_id_even_without_a_link_span() -> Result<()> {
    let mut tree = Tree::new(vec![json!({"type":"child_page","child_page":{"title":""}})]);
    let mut ws = Workspace::blank();
    let i = tree.run(&mut ws, Mode::Pull)?;
    let block = &ws.pages[i].blocks[0];
    assert!(block.marks.link_at(0).is_none());
    assert_eq!(ws.visible_text(block), "New page");
    let mut child = ws.notion[&i].clone();
    child.remote = child.children[0].clone();
    child.children.clear();
    ws.notion.insert(0, child);
    ws.pages[0].title = "Renamed".into();
    assert_eq!(ws.visible_text(&ws.pages[i].blocks[0]), "Renamed");
    assert!(
        !ws.section_ids(crate::navigation::Section::Private)
            .contains(&0)
    );
    let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
    std::fs::create_dir_all(&dir)?;
    let path = dir.join("backup.json");
    let restored = dir.join("workspace.json");
    crate::local_files::backup(ws, &path)?;
    crate::local_files::restore(&path, &restored)?;
    let ws = Workspace::read(&restored)?;
    assert!(ws.notion.is_empty());
    assert_eq!(ws.parent_of(0), Some(i));
    std::fs::remove_dir_all(dir)?;
    Ok(())
}

#[test]
fn empty_notion_page_is_created_once_and_accepts_later_typing() -> Result<()> {
    let mut tree = Tree::new(vec![]);
    tree.root["properties"]["Name"]["title"] = json!([]);
    let mut ws = Workspace::blank();
    ws.new_page_parent = Some(PAGE.into());
    ws.queue_page(0, "bot".into());
    let pending = ws.pending_pages[&0].clone();
    let dir = std::env::temp_dir().join(Uuid::new_v4().to_string());
    let link = pending.create_with(&mut tree, &dir.join("workspace.json"), "")?;
    ws.bind_created(0, &pending, link)?;
    tree.run(&mut ws, Mode::Auto)?;
    assert!(!ws.notion[&0].dirty(&ws.pages[0]));
    assert_eq!(tree.calls.len(), 1);
    ws.pages[0].title = "After creation".into();
    ws.pages[0].blocks[0].text = "First paragraph".into();
    tree.run(&mut ws, Mode::Auto)?;
    assert_eq!(ws.pages[0].title, "After creation");
    assert_eq!(ws.pages[0].blocks[0].text, "First paragraph");
    assert_eq!(tree.calls.iter().filter(|(p, _)| p == "pages").count(), 1);
    std::fs::remove_dir_all(dir)?;
    Ok(())
}

#[test]
fn create_page_then_publish_offline_body_without_duplicate_posts() -> Result<()> {
    let mut tree = Tree::new(vec![]);
    let mut ws = Workspace::blank();
    ws.pages[0].title = "Trip".into();
    ws.pages[0].blocks[0].text = "written offline".into();
    ws.new_page_parent = Some("11111111111111111111111111111111".into());
    ws.queue_page(0, "bot".into());
    let request = ws.pending_pages[&0].clone();
    let dir = std::env::temp_dir().join(Uuid::new_v4().to_string());
    let file = dir.join("workspace.json");
    let link = request.create_with(&mut tree, &file, "Trip")?;
    ws.pages[0].blocks[0].text.push_str(" and updated");
    ws.bind_created(0, &request, link)?;
    tree.run(&mut ws, Mode::Auto)?;
    assert!(!ws.notion[&0].dirty(&ws.pages[0]));
    assert_eq!(ws.pages[0].blocks[0].text, "written offline and updated");
    let count = tree.calls.len();
    assert_eq!(
        tree.calls
            .iter()
            .filter(|(path, _)| path == "pages")
            .count(),
        1
    );
    tree.run(&mut ws, Mode::Auto)?;
    assert_eq!(count, tree.calls.len());
    std::fs::remove_dir_all(dir)?;
    Ok(())
}

#[test]
fn offline_same_cursor_inserts_stop_before_any_upload_and_recover_both() -> Result<()> {
    let mut tree = Tree::new(vec![paragraph("Friday at noon")]);
    let mut ws = Workspace::blank();
    let i = tree.run(&mut ws, Mode::Pull)?;
    let first = tree.rows[PAGE][0].clone();
    ws.pages[i].blocks[0].text = "Friday at around noon".into();
    let mut ws: Workspace = serde_json::from_slice(&serde_json::to_vec(&ws)?)?;
    tree.nodes.get_mut(&first).unwrap()["paragraph"]["rich_text"] = text("Friday at exactly noon");
    assert!(tree.run(&mut ws, Mode::Auto).is_err());
    assert_eq!(ws.pages[i].blocks[0].text, "Friday at around noon");
    assert!(ws.notion[&i].dirty(&ws.pages[i]));
    tree.run(&mut ws, Mode::Recover)?;
    let draft = ws.notion[&i].saved_draft.unwrap();
    assert_eq!(ws.pages[draft].blocks[0].text, "Friday at around noon");
    assert_eq!(ws.pages[i].blocks[0].text, "Friday at exactly noon");
    assert!(tree.calls.is_empty());
    Ok(())
}

#[test]
fn concurrent_inserts_keep_local_draft_and_resume_without_writes() -> Result<()> {
    let mut tree = Tree::new(vec![paragraph("first")]);
    let mut ws = Workspace::blank();
    let i = tree.run(&mut ws, Mode::Pull)?;
    let count = ws.pages.len();
    ws.pages[i].blocks.push(block("only in Phoenix", 0));
    tree.insert(PAGE, paragraph("only in Notion"), usize::MAX);
    ws.pause_imports = true;
    assert!(tree.run(&mut ws, Mode::Auto).is_err());
    ws.pause_imports = false;
    let job = ws.notion_job(PAGE.into(), Mode::Auto)?;
    let result = job.execute(&mut tree, "bot".into(), None)?;
    ws.pages[i].blocks[1].text.push('!');
    assert!(ws.apply_notion(result).is_err());
    assert_eq!(ws.pages.len(), count);
    tree.run(&mut ws, Mode::Auto)?;
    assert_eq!(ws.pages[i].blocks[1].text, "only in Notion");
    assert_eq!(ws.notion[&i].saved_draft, Some(count));
    assert_eq!(ws.pages[count].blocks[1].text, "only in Phoenix!");
    assert!(!ws.notion.contains_key(&count));
    assert!(!ws.pending_pages.contains_key(&count));
    assert!(!ws.notion[&i].dirty(&ws.pages[i]));
    tree.insert(PAGE, paragraph("another remote change"), usize::MAX);
    tree.run(&mut ws, Mode::Recheck)?;
    assert_eq!(ws.pages[i].blocks[2].text, "another remote change");
    assert_eq!(ws.notion[&i].saved_draft, Some(count));
    assert_eq!(ws.pages.len(), count + 1);
    assert!(tree.calls.is_empty());
    Ok(())
}

#[test]
fn paste_into_new_untitled_page_while_renaming() -> Result<()> {
    let mut tree = Tree::new(vec![]);
    tree.root["properties"]["Name"]["title"] = json!([]);
    let mut ws = Workspace::blank();
    ws.new_page_parent = Some(PAGE.into());
    ws.queue_page(0, "bot".into());
    let pending = ws.pending_pages[&0].clone();
    let dir = std::env::temp_dir().join(Uuid::new_v4().to_string());
    let file = dir.join("workspace.json");
    let link = pending.create_with(&mut tree, &file, "")?;
    ws.bind_created(0, &pending, link)?;
    ws.pages[0].title = "A new page".into();
    tree.root["properties"]["Name"]["title"] = text("Different");
    assert!(tree.run(&mut ws, Mode::Auto).is_err());
    assert_eq!(tree.calls.len(), 1);
    tree.root["properties"]["Name"]["title"] = text("A new");
    let picture = media::paste(&file, include_bytes!("../../assets/phoenix-96.png"))?;
    ws.pages[0].insert_picture(0, 0..0, picture);
    tree.run(&mut ws, Mode::Auto)?;
    assert_eq!(ws.pages[0].title, "A new page");
    assert!(ws.pages[0].blocks[0].image.is_some());
    assert!(tree.uploaded.is_some());
    assert!(!ws.notion[&0].dirty(&ws.pages[0]));
    assert_eq!(tree.rows[PAGE].len(), 2);
    std::fs::remove_dir_all(dir)?;
    Ok(())
}

#[test]
fn paste_image_upload_roundtrip() -> Result<()> {
    let mut tree = Tree::new(vec![paragraph("abcd")]);
    let mut ws = Workspace::blank();
    let i = tree.run(&mut ws, Mode::Pull)?;
    let dir = std::env::temp_dir().join(Uuid::new_v4().to_string());
    let file = dir.join("demo.json");
    let picture = media::paste(&file, include_bytes!("../../assets/phoenix-96.png"))?;
    assert!(media::Store::new(&file).upload_bytes(&picture).is_ok());
    assert!(
        media::Store::new(&dir.join("other.json"))
            .upload_bytes(&picture)
            .is_err()
    );
    ws.pages[i].insert_picture(0, 1..3, picture);
    ws.pages[i].blocks[1].text = "An image caption".into();
    ws.pages[i].blocks[1].image_layout = Some(crate::workspace::ImageLayout {
        width: Some(84.),
        ..Default::default()
    });
    tree.run(&mut ws, Mode::Auto)?;
    assert_eq!(ws.pages[i].blocks[0].text, "a");
    assert_eq!(ws.pages[i].blocks[2].text, "d");
    assert!(ws.pages[i].blocks[1].image.is_some());
    assert_eq!(ws.pages[i].blocks[1].text, "An image caption");
    assert_eq!(ws.pages[i].blocks[1].image_layout.unwrap().width, Some(84.));
    let layout = ws.pages[i].blocks[1].image_layout.as_mut().unwrap();
    layout.crop = Some([0., 0., 0.6, 0.75]);
    layout.width = Some(144.);
    layout.align = Some(crate::workspace::Alignment::Right);
    // A legacy image color alone must neither upload nor pause the page.
    let legacy_color = crate::block::Color::named("Brown text").unwrap();
    ws.pages[i].blocks[1].color = Some(legacy_color);
    assert!(!ws.notion[&i].dirty(&ws.pages[i]));
    let sent = tree.calls.len();
    tree.run(&mut ws, Mode::Auto)?;
    assert_eq!(sent, tree.calls.len());
    ws.pages[i].blocks[1].text = "Edited caption".into();
    tree.run(&mut ws, Mode::Auto)?;
    assert_eq!(tree.calls.len(), sent + 1);
    assert_eq!(ws.pages[i].blocks[1].text, "Edited caption");
    assert_eq!(ws.pages[i].blocks[1].color, Some(legacy_color));
    let layout = ws.pages[i].blocks[1].image_layout.unwrap();
    assert_eq!(layout.width, Some(144.));
    assert!(layout.align == Some(crate::workspace::Alignment::Right));
    assert_eq!(layout.crop, Some([0., 0., 0.6, 0.75]));
    std::fs::remove_dir_all(dir)?;
    Ok(())
}

#[test]
fn inserts_at_start_middle_end_and_below_new_parent_before_reusing_ids() -> Result<()> {
    let mut tree = Tree::new(vec![paragraph("one"), paragraph("two")]);
    let mut ws = Workspace::sample();
    let i = tree.run(&mut ws, Mode::Pull)?;
    let p = &mut ws.pages[i];
    p.blocks.insert(0, block("first", 0));
    p.blocks.insert(
        2,
        Block {
            kind: Kind::Toggle(false),
            ..block("middle", 0)
        },
    );
    p.blocks.insert(
        3,
        Block {
            kind: Kind::Todo(true),
            ..block("nested", 1)
        },
    );
    p.blocks.insert(4, block("deep", 2));
    p.blocks.push(block("last", 0));
    let keys: Vec<_> = p.blocks.iter().map(|b| b.key).collect();
    tree.run(&mut ws, Mode::Auto)?;
    assert_eq!(tree.calls.len(), 5);
    assert_eq!(tree.rows[PAGE].len(), 5);
    assert_eq!(tree.calls[0].1["position"]["type"], "start");
    assert_eq!(
        tree.calls[1].1["position"]["after_block"]["id"],
        tree.rows[PAGE][1]
    );
    assert_eq!(
        tree.calls[2].0,
        format!("blocks/{}/children", tree.rows[PAGE][2])
    );
    assert_eq!(ws.pages[i].blocks[2].toggle_open(), Some(false));
    assert_eq!(ws.pages[i].blocks[4].level, 2);
    assert_eq!(
        ws.pages[i].blocks.iter().map(|b| b.key).collect::<Vec<_>>(),
        keys
    );
    ws.pages[i].blocks[4].text = "deeper".into();
    tree.run(&mut ws, Mode::Auto)?;
    assert_eq!(tree.calls.len(), 6);
    assert_eq!(ws.pages[i].blocks[4].text, "deeper");
    Ok(())
}

#[test]
fn empty_page_placeholder_and_long_batch() -> Result<()> {
    let mut tree = Tree::new(vec![]);
    let mut ws = Workspace::sample();
    let i = tree.run(&mut ws, Mode::Pull)?;
    let key = ws.pages[i].blocks[0].key;
    ws.pages[i].title = "Summer trip".into();
    tree.run(&mut ws, Mode::Send)?;
    assert!(!tree.rows.contains_key(PAGE));
    let p = &mut ws.pages[i];
    p.blocks[0].text = "Start".into();
    p.blocks
        .extend((1..=101).map(|n| block(&format!("line {n}"), 0)));
    tree.run(&mut ws, Mode::Send)?;
    assert_eq!(ws.pages[i].blocks[0].key, key);
    assert_eq!(tree.rows[PAGE].len(), 102);
    assert_eq!(tree.calls.len(), 3);
    assert_eq!(
        tree.calls[2].1["position"]["after_block"]["id"],
        tree.rows[PAGE][99]
    );
    assert!(!ws.notion[&i].dirty(&ws.pages[i]));
    Ok(())
}

#[test]
fn retries_confirmed_insert_after_restart_but_never_guesses_unconfirmed_ids() -> Result<()> {
    let mut tree = Tree::new(vec![paragraph("existing")]);
    let mut ws = Workspace::sample();
    let i = tree.run(&mut ws, Mode::Pull)?;
    ws.pages[i].blocks.push(block("new parent", 0));
    ws.pages[i].blocks.push(block("new child", 1));
    let file = std::env::temp_dir().join(format!("nori-{}.json", Uuid::new_v4()));
    ws.write(&file)?;
    {
        let db = cache::open(&file)?;
        tree.fail_at = Some(1);
        assert!(tree.sync(&mut ws, Mode::Send, Some(&db)).is_err());
        assert_eq!(tree.rows[PAGE].len(), 2);
    }
    ws = Workspace::read(&file)?;
    ws.pages[i].blocks[1].text = "edited after interruption".into();
    tree.fail_at = None;
    {
        let db = cache::open(&file)?;
        tree.sync(&mut ws, Mode::Send, Some(&db))?;
        assert_eq!(tree.rows[PAGE].len(), 2);
        assert_eq!(tree.rows[&tree.rows[PAGE][1]].len(), 1);
        assert_eq!(ws.pages[i].blocks[1].text, "edited after interruption");
        ws.pages[i].blocks.push(block("lost response", 0));
        tree.lose_response = true;
        assert!(tree.sync(&mut ws, Mode::Send, Some(&db)).is_err());
        tree.lose_response = false;
        let n = tree.calls.len();
        assert!(tree.sync(&mut ws, Mode::Send, Some(&db)).is_err());
        assert_eq!(tree.calls.len(), n);
        assert_eq!(tree.rows[PAGE].len(), 3);
    }
    std::fs::remove_file(file.with_extension("notion.sqlite3"))?;
    std::fs::remove_file(file)?;
    Ok(())
}

#[test]
fn independent_edits_merge_but_same_block_and_reorders_stop_the_batch() -> Result<()> {
    let mut tree = Tree::new(vec![paragraph("one"), paragraph("two")]);
    let mut ws = Workspace::sample();
    let i = tree.run(&mut ws, Mode::Pull)?;
    let first = tree.rows[PAGE][0].clone();
    tree.nodes.get_mut(&first).unwrap()["paragraph"]["rich_text"] = text("other editor");
    tree.insert(PAGE, paragraph("collaborator"), 0);
    ws.pages[i].blocks[1].text = "mine".into();
    tree.run(&mut ws, Mode::Auto)?;
    assert_eq!(tree.calls.len(), 1);
    assert_eq!(ws.pages[i].blocks[0].text, "collaborator");
    assert_eq!(ws.pages[i].blocks[1].text, "other editor");
    assert_eq!(ws.pages[i].blocks[2].text, "mine");
    tree.nodes.get_mut(&first).unwrap()["paragraph"]["rich_text"] = text("their second change");
    ws.pages[i].blocks[0].text = "different".into();
    ws.pages[i].blocks[1].text = "conflicting".into();
    assert!(tree.run(&mut ws, Mode::Send).is_err());
    assert_eq!(tree.calls.len(), 1);
    ws.pages[i].blocks.swap(0, 1);
    assert!(tree.run(&mut ws, Mode::Send).is_err());
    assert_eq!(tree.calls.len(), 1);
    Ok(())
}

#[test]
fn metadata_is_automatic_precise_and_checked_before_any_write() -> Result<()> {
    let mut tree = Tree::new(vec![paragraph("test")]);
    let mut ws = Workspace::sample();
    let i = tree.run(&mut ws, Mode::Pull)?;
    ws.pages[i].title = "Spring ✓".into();
    ws.pages[i].icon = "🌱".into();
    ws.pages[i].blocks[0].color = crate::block::Color::named("Blue background");
    ws.pages[i].blocks.push(Block {
        kind: Kind::PageLink,
        target: Some(0),
        ..Default::default()
    });
    assert!(tree.run(&mut ws, Mode::Send).is_err());
    assert!(tree.calls.is_empty());
    ws.pages[i].blocks.pop();
    tree.run(&mut ws, Mode::Auto)?;
    assert_eq!(tree.calls.len(), 2);
    assert_eq!(tree.calls[0].1["icon"]["emoji"], "🌱");
    assert_eq!(
        tree.calls[0].1["properties"]["title"]["title"][0]["text"]["content"],
        "Spring ✓"
    );
    assert_eq!(
        tree.calls[1].1,
        json!({"paragraph":{"color":"blue_background"}})
    );
    ws.pages[i].title = "Summer".into();
    tree.root["properties"]["Name"]["title"] = text("Winter");
    assert!(tree.run(&mut ws, Mode::Send).is_err());
    assert_eq!(tree.calls.len(), 2);
    Ok(())
}

#[test]
fn local_annotations_are_preserved_and_unresolved_suggestions_never_upload() -> Result<()> {
    let mut tree = Tree::new(vec![paragraph("A test")]);
    let mut ws = Workspace::sample();
    let i = tree.run(&mut ws, Mode::Pull)?;
    let b = &mut ws.pages[i].blocks[0];
    b.threads.push(11);
    b.marks.apply(0..1, |s| s.threads.push(12));
    assert!(!ws.notion[&i].dirty(&ws.pages[i]));
    ws.pages[i].blocks[0].text.push('!');
    tree.run(&mut ws, Mode::Send)?;
    assert_eq!(
        ws.pages[i].blocks[0].marks.threads().collect::<Vec<_>>(),
        vec![12]
    );
    assert!(!tree.calls[0].1.to_string().contains("threads"));
    let id = tree.rows[PAGE][0].clone();
    tree.nodes.get_mut(&id).unwrap()["paragraph"]["rich_text"] = text("Remote");
    tree.run(&mut ws, Mode::Pull)?;
    assert_eq!(ws.pages[i].blocks[0].threads, vec![11, 12]);
    ws.pages[i].blocks[0].marks.apply(0..2, |s| {
        s.threads.push(13);
        s.suggestion = Some((13, true));
    });
    assert!(tree.run(&mut ws, Mode::Send).is_err());
    assert_eq!(tree.calls.len(), 1);
    Ok(())
}

#[test]
fn simple_tables_create_patch_merge_and_detect_row_motion() -> Result<()> {
    let mut tree = Tree::new(vec![paragraph("top")]);
    let mut ws = Workspace::sample();
    let i = tree.run(&mut ws, Mode::Pull)?;
    ws.pages[i].blocks.push(Block {
        kind: Kind::Table,
        table: Some(Default::default()),
        ..Default::default()
    });
    tree.run(&mut ws, Mode::Send)?;
    let id = tree.rows[PAGE][1].clone();
    let first = tree.rows[&id][0].clone();
    let second = tree.rows[&id][1].clone();
    let t = ws.pages[i].blocks[1].table.as_mut().unwrap();
    t.rows[0][0].text = "Updated".into();
    t.widths[0] = 215.;
    t.header_row = true;
    tree.nodes.get_mut(&second).unwrap()["table_row"]["cells"][1] = text("From Notion");
    assert_eq!(tree.calls.len(), 1);
    tree.run(&mut ws, Mode::Auto)?;
    assert_eq!(tree.calls.len(), 3);
    assert_eq!(tree.calls[2].0, format!("blocks/{first}"));
    let t = ws.pages[i].blocks[1].table.as_mut().unwrap();
    assert_eq!(t.rows[1][1].text, "From Notion");
    assert_eq!(t.widths[0], 215.);
    assert!(t.header_row);
    let a = Coord::default();
    t.reorder(a, Coord { row: 1, ..a }, Axis::Row);
    assert!(tree.run(&mut ws, Mode::Send).is_err());
    assert_eq!(tree.calls.len(), 3);
    tree.run(&mut ws, Mode::Pull).unwrap_err();
    Ok(())
}

#[test]
fn linked_table_keys_follow_insert_duplicate_paste_and_delete() {
    let mut t = crate::table::Table::default();
    t.row_keys.resize_with(t.rows.len(), BlockId::default);
    t.column_keys.resize_with(t.widths.len(), BlockId::default);
    let old = t.row_keys[0];
    let at = Coord::default();
    let area = Area {
        start: at,
        end: at,
        axis: Axis::Row,
    };
    for action in [
        crate::reference::TABLE_DUP,
        crate::reference::TABLE_ABOVE,
        crate::reference::TABLE_DELETE,
    ] {
        t.apply(area, action);
        assert!(t.valid());
    }
    assert_eq!(t.row_keys[0], old);
    assert_ne!(t.row_keys[1], old);
    t.paste(Area::single(at), "a\tb\tc\td\te\nf\ng\nh\ni\nj");
    assert!(t.valid());
}
