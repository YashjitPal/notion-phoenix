use super::*;
use serde_json::json;
use uuid::Uuid;
const PAGE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const A: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const B: &str = "cccccccccccccccccccccccccccccccc";
const C: &str = "dddddddddddddddddddddddddddddddd";

struct Server {
    blocks: Vec<Value>,
    writes: Vec<Value>,
    reads: usize,
    rev: u32,
    fail: Option<usize>,
    race: bool,
}
fn text(s: &str) -> Value {
    json!([{"type":"text","text":{"content":s},"plain_text":s}])
}
impl Default for Server {
    fn default() -> Self {
        Self {
            blocks: vec![
                json!({"id":A,"type":"callout","has_children":true,"callout":{"icon":{"type":"emoji","emoji":"💡"},"color":"gray_background","rich_text":text("Plan")}}),
                json!({"id":B,"type":"to_do","has_children":false,"to_do":{"checked":false,"rich_text":text("Walk")}}),
                json!({"id":C,"type":"paragraph","has_children":false,"paragraph":{"rich_text":text("Notes")}}),
            ],
            writes: vec![],
            reads: 0,
            rev: 1,
            fail: None,
            race: false,
        }
    }
}
impl Api for Server {
    fn request(&mut self, path: &str, body: Option<&Value>) -> Result<Value> {
        self.reads += 1;
        if path == format!("pages/{PAGE}") {
            return Ok(
                json!({"object":"page","id":PAGE,"properties":{"Name":{"type":"title","title":text("Daily")}},"last_edited_time":self.rev.to_string()}),
            );
        }
        if path == format!("blocks/{PAGE}/children?page_size=100") {
            return Ok(json!({"results":[self.blocks[0]],"has_more":true,"next_cursor":"x/y"}));
        }
        if path == format!("blocks/{A}/children?page_size=100") {
            return Ok(json!({"results":[self.blocks[1]],"has_more":false}));
        }
        if path == format!("blocks/{PAGE}/children?page_size=100&start_cursor=x%2Fy") {
            return Ok(json!({"results":[self.blocks[2]],"has_more":false}));
        }
        let block = self
            .blocks
            .iter_mut()
            .find(|b| path == format!("blocks/{}", b["id"].as_str().unwrap()))
            .context("unexpected endpoint")?;
        if let Some(body) = body {
            if self.fail == Some(self.writes.len()) {
                bail!("simulated interruption");
            }
            self.writes.push(body.clone());
            let kind = block["type"].as_str().unwrap().to_owned();
            block[&kind]
                .as_object_mut()
                .unwrap()
                .extend(body[&kind].as_object().unwrap().clone());
            self.rev += 1;
        } else if self.race {
            block["to_do"]["checked"] = json!(true);
        }
        Ok(block.clone())
    }
}
fn run(ws: &mut Workspace, api: &mut Server, mode: Mode) -> Result<usize> {
    let update = ws
        .notion_job(PAGE.into(), mode)?
        .execute(api, "bot".into(), None)?;
    ws.apply_notion(update)
}
#[test]
fn accepts_notion_links_without_forwarding_an_arbitrary_url() {
    for s in [
        PAGE.to_string(),
        format!("https://www.notion.so/User/My-page-{PAGE}?v=xyz#block"),
        format!("https://abc.notion.site/{B}?p={PAGE}"),
    ] {
        assert_eq!(page_id(&s).unwrap(), PAGE);
    }
    assert!(page_id(&format!("https://notion.so.example.org/{PAGE}")).is_err());
    assert!(page_id("not a page").is_err());
}
#[test]
fn pagination_stable_ids_incremental_cache_and_offline_reopen() -> Result<()> {
    let mut ws = Workspace::sample();
    let mut api = Server::default();
    let dir = std::env::temp_dir().join(Uuid::new_v4().to_string());
    std::fs::create_dir(&dir)?;
    let file = dir.join("ws.json");
    {
        let db = cache::open(&file)?;
        let job = ws.notion_job(PAGE.into(), Mode::Pull)?;
        let i = ws.apply_notion(job.execute(&mut api, "bot".into(), Some(&db))?)?;
        let p = &ws.pages[i];
        assert!(
            p.title == "Daily"
                && p.blocks.len() == 3
                && p.blocks[1].level == 1
                && p.blocks[0].callout_symbol() == "💡"
        );
        let key = p.blocks[1].key;
        ws.write(&file)?;
        ws = Workspace::read(&file)?;
        assert!(!ws.notion[&i].dirty(&ws.pages[i]));
        api.reads = 0;
        let job = ws.notion_job(PAGE.into(), Mode::Auto)?;
        assert_eq!(
            ws.apply_notion(job.execute(&mut api, "bot".into(), Some(&db))?)?,
            i
        );
        assert_eq!(api.reads, 1);
        // A second edit can have the same Notion last_edited_time.
        api.blocks[2]["paragraph"]["rich_text"] = text("Same revision");
        db.execute("UPDATE snapshots SET fetched = fetched - 6", [])?;
        let job = ws.notion_job(PAGE.into(), Mode::Auto)?;
        ws.apply_notion(job.execute(&mut api, "bot".into(), Some(&db))?)?;
        assert_eq!(ws.pages[i].blocks[2].text, "Same revision");
        api.rev += 1;
        api.blocks[2]["paragraph"]["rich_text"] = text("Changed");
        let job = ws.notion_job(PAGE.into(), Mode::Auto)?;
        assert_eq!(
            ws.apply_notion(job.execute(&mut api, "bot".into(), Some(&db))?)?,
            i
        );
        assert_eq!(ws.pages[i].blocks[1].key, key);
        assert_eq!(ws.pages[i].blocks[2].text, "Changed");
    }
    std::fs::remove_file(file.with_extension("notion.sqlite3"))?;
    std::fs::remove_file(file)?;
    std::fs::remove_dir(dir)?;
    Ok(())
}
#[test]
fn partial_write_resumes_without_replaying_successful_edits() -> Result<()> {
    let (mut ws, mut api) = (Workspace::sample(), Server::default());
    let i = run(&mut ws, &mut api, Mode::Pull)?;
    ws.pages[i].blocks[1].kind = Kind::Todo(true);
    let b = &mut ws.pages[i].blocks[2];
    b.text = "Café 🌱".into();
    b.marks
        .toggle(0..b.text.len(), crate::rich_text::Format::Bold);
    assert!(ws.notion_job(PAGE.into(), Mode::Pull).is_err());
    api.fail = Some(1);
    assert!(run(&mut ws, &mut api, Mode::Send).is_err());
    assert_eq!(api.writes, vec![json!({"to_do":{"checked":true}})]);
    api.fail = None;
    run(&mut ws, &mut api, Mode::Send)?;
    assert_eq!(api.writes.len(), 2);
    assert_eq!(
        api.writes[1]["paragraph"]["rich_text"][0]["annotations"]["bold"],
        true
    );
    assert!(!ws.notion[&i].dirty(&ws.pages[i]));
    Ok(())
}
#[test]
fn rejects_conflicts_reordering_and_account_changes_before_upload() -> Result<()> {
    let (mut ws, mut api) = (Workspace::sample(), Server::default());
    let i = run(&mut ws, &mut api, Mode::Pull)?;
    ws.pages[i].blocks[1].kind = Kind::Todo(true);
    api.race = true;
    assert!(run(&mut ws, &mut api, Mode::Send).is_err());
    api.race = false;
    ws.pages[i].blocks.swap(1, 2);
    assert!(run(&mut ws, &mut api, Mode::Send).is_err());
    ws.pages[i].blocks.swap(1, 2);
    api.blocks[1]["to_do"]["rich_text"] = text("Remote change");
    assert!(run(&mut ws, &mut api, Mode::Send).is_err());
    let job = ws.notion_job(PAGE.into(), Mode::Send)?;
    assert!(job.execute(&mut api, "another".into(), None).is_err());
    assert!(api.writes.is_empty());
    Ok(())
}
#[test]
fn local_typing_during_transfer_survives() -> Result<()> {
    let (mut ws, mut api) = (Workspace::sample(), Server::default());
    let i = run(&mut ws, &mut api, Mode::Pull)?;
    ws.pages[i].blocks[2].text = "First".into();
    let job = ws.notion_job(PAGE.into(), Mode::Auto)?;
    ws.pages[i].blocks[2].text = "Second".into();
    ws.apply_notion(job.execute(&mut api, "bot".into(), None)?)?;
    assert_eq!(ws.pages[i].blocks[2].text, "Second");
    assert!(ws.notion[&i].dirty(&ws.pages[i]));
    run(&mut ws, &mut api, Mode::Auto)?;
    api.blocks[2]["paragraph"]["rich_text"] = text("From server");
    let job = ws.notion_job(PAGE.into(), Mode::Pull)?;
    ws.pages[i].blocks[2].text = "Third".into();
    assert!(
        ws.apply_notion(job.execute(&mut api, "bot".into(), None)?)
            .is_err()
    );
    assert_eq!(ws.pages[i].blocks[2].text, "Third");
    Ok(())
}
#[test]
fn never_replace_mentions_or_split_utf16_surrogates() -> Result<()> {
    let (mut ws, mut api) = (Workspace::sample(), Server::default());
    api.blocks[2]["paragraph"]["rich_text"] = json!([{"type":"mention","plain_text":"Alice"}]);
    let i = run(&mut ws, &mut api, Mode::Pull)?;
    ws.pages[i].blocks[2].text = "Alicia".into();
    assert!(run(&mut ws, &mut api, Mode::Send).is_err());
    assert!(api.writes.is_empty());
    api.blocks[2]["paragraph"]["rich_text"] = text("Alice");
    ws.pages[i].blocks[2].text = format!("{}🌱", "a".repeat(1999));
    run(&mut ws, &mut api, Mode::Send)?;
    assert_eq!(
        api.writes[0]["paragraph"]["rich_text"][1]["text"]["content"],
        "🌱"
    );
    Ok(())
}

#[test]
fn discovers_all_pages_without_duplicates_or_trash() -> Result<()> {
    struct Search;
    impl Api for Search {
        fn request(&mut self, path: &str, body: Option<&Value>) -> Result<Value> {
            let body = body.unwrap();
            assert_eq!(path, "search");
            assert!(body["filter"].is_null());
            Ok(if body["start_cursor"].is_null() {
                json!({"results":[{"object":"page","id":A},{"object":"page","id":B,"in_trash":true}],
                    "has_more":true,"next_cursor":"cursor"})
            } else {
                assert_eq!(body["start_cursor"], "cursor");
                json!({"results":[{"object":"page","id":A},{"object":"page","id":C},{"object":"data_source","id":B}],"has_more":false})
            })
        }
    }
    let entries = discover_with(&mut Search)?;
    assert_eq!(
        entries.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(),
        vec![A, C, B]
    );
    assert!(entries[2].database);
    Ok(())
}

#[test]
fn queue_avoids_local_edits_and_restores_nested_pages() -> Result<()> {
    let mut ws = Workspace::sample();
    let id = run(&mut ws, &mut Server::default(), Mode::Pull)?;
    let entry = Found {
        id: PAGE.into(),
        database: false,
        revision: "2".into(),
    };
    let scan = |ws: &Workspace| {
        crate::ui::sync::plan_downloads(ws, vec![entry.clone(), entry.clone()], now())
    };
    assert_eq!(scan(&ws).len(), 1);
    let link = ws.notion.get_mut(&id).unwrap();
    link.revision = "2".into();
    link.children.push(A.into());
    assert_eq!(scan(&ws)[0].id, A);
    ws.excluded.insert(A.into());
    assert!(scan(&ws).is_empty());
    ws.notion.get_mut(&id).unwrap().missing = 1;
    assert_eq!(scan(&ws)[0].id, PAGE);
    ws.pages[id].title = "Pending".into();
    assert!(scan(&ws).is_empty());
    assert!(ws.notion[&id].automatic);
    let l = ws.notion.get_mut(&id).unwrap();
    l.auto_configured = false;
    l.automatic = false;
    assert!(!ws.configure_auto_sync("wrong account"));
    assert!(ws.configure_auto_sync("bot"));
    assert!(!ws.notion[&id].automatic);
    assert!(ws.notion_job(PAGE.into(), Mode::Auto).is_err());
    assert!(!ws.configure_auto_sync("bot"));
    Ok(())
}

#[test]
fn migration_reuses_only_clean_linked_pages_and_isolates_logins() -> Result<()> {
    let dir = std::env::temp_dir().join(Uuid::new_v4().to_string());
    let root = dir.join("ws.json");
    let mut ws = Workspace::sample();
    let id = run(&mut ws, &mut Server::default(), Mode::Pull)?;
    ws.notion.get_mut(&id).unwrap().automatic = true;
    ws.write(&root)?;
    let mut data = crate::spaces::Catalog::load(root.clone())?;
    let first = data.add(Some("bot".into()), Some(&ws))?;
    let second = data.add(Some("other".into()), None)?;
    let third = data.add(None, None)?;
    assert_eq!(data.add(Some("bot".into()), None)?, first);
    assert_eq!(data.credential(first), crate::spaces::key(&root));
    assert_ne!(data.credential(first), data.credential(second));
    assert_ne!(data.file(second), data.file(third));
    let mut migrated = Workspace::read(&data.file(first))?;
    assert_eq!(migrated.pages.len(), 1);
    assert_eq!(migrated.pages[0].title, "Daily");
    assert!(!migrated.notion[&0].automatic);
    assert!(migrated.configure_auto_sync("bot"));
    assert!(migrated.notion[&0].automatic);
    migrated.notion.get_mut(&0).unwrap().automatic = false;
    assert!(!migrated.configure_auto_sync("bot"));
    assert!(!migrated.notion[&0].automatic);
    assert_eq!(migrated.notion[&0].synced, 0);
    assert!(Workspace::read(&data.file(second))?.notion.is_empty());
    assert!(Workspace::read(&data.file(third))?.notion.is_empty());
    assert_eq!(Workspace::read(&root)?.pages.len(), ws.pages.len());
    for i in [first, second, third] {
        std::fs::remove_file(data.file(i))?;
        std::fs::remove_dir(data.file(i).parent().unwrap())?;
    }
    std::fs::remove_file(root.with_extension("workspaces.json"))?;
    std::fs::remove_dir(root.with_extension("workspaces"))?;
    std::fs::remove_file(root)?;
    std::fs::remove_dir(dir)?;
    Ok(())
}

#[test]
fn imports_native_icons_cover_callouts_images_and_columns_without_signed_urls() -> Result<()> {
    struct Images;
    impl Api for Images {
        fn picture(&mut self, v: &Value) -> Option<media::Picture> {
            v["type"].as_str().map(|_| media::Picture {
                path: "file:cached.png".into(),
                width: 640,
                height: 480,
            })
        }
        fn request(&mut self, path: &str, body: Option<&Value>) -> Result<Value> {
            assert!(body.is_none());
            let file = json!({"type":"file","file":{"url":"https://example.com/asset.jpg?private-signature"}});
            if path.starts_with("pages/") {
                return Ok(
                    json!({"id":PAGE,"object":"page","properties":{"Name":{"type":"title","title":text("Plan")}},"last_edited_time":"1","icon":{"type":"icon","icon":{"name":"star","color":"red"}},"cover":file}),
                );
            }
            let rows = if path.contains(PAGE) {
                json!([{"id":A,"type":"column","column":{},"has_children":true}])
            } else {
                json!([{"id":B,"type":"image","image":{"type":"file","file":file["file"],"caption":text("Photo")},"has_children":false},
                  {"id":C,"type":"callout","callout":{"icon":{"type":"custom_emoji","custom_emoji":{"url":"https://example.com/asset"}},"rich_text":text("hello")},"has_children":false}])
            };
            Ok(json!({"results":rows,"has_more":false}))
        }
    }
    let mut ws = Workspace::sample();
    let job = ws.notion_job(PAGE.into(), Mode::Pull)?;
    let id = ws.apply_notion(job.execute(&mut Images, "bot".into(), None)?)?;
    let page = &ws.pages[id];
    assert_eq!(page.cover, "file:cached.png");
    assert_eq!(page.cover_y(), 0.5);
    assert_eq!(page.icon, "icon:star:red");
    assert_eq!(page.blocks[1].image.as_ref().unwrap().width, 640);
    assert_eq!(page.blocks[1].text, "Photo");
    assert_eq!(page.blocks[2].callout_symbol(), "file:cached.png");
    ws.pages[id].cover_position = Some(24);
    let pull = ws.notion_job(PAGE.into(), Mode::Pull)?;
    ws.apply_notion(pull.execute(&mut Images, "bot".into(), None)?)?;
    assert_eq!(ws.pages[id].cover_y(), 0.24);
    assert!(!ws.notion[&id].dirty(&ws.pages[id]));
    assert!(!serde_json::to_string(&ws)?.contains("private-signature"));
    Ok(())
}

#[test]
fn presentation_does_not_change_sync_content() -> Result<()> {
    let data = json!({"rich_text":[{"type":"mention","plain_text":"Example","mention":{"page":{"id":A}}}]});
    let (mut block, writable) =
        blocks::decode(&json!({"type":"paragraph","paragraph":data}), 0, None)?;
    assert!(!writable);
    assert_eq!(
        block.marks.link_at(0).unwrap().1,
        format!("https://www.notion.so/{A}")
    );
    block.presentation = presentation::describe("paragraph", B, &data);
    assert_eq!(block.presentation, Some(Presentation::Mention(A.into())));
    let mut p = Page {
        blocks: vec![block].into(),
        ..Default::default()
    };
    let before = fingerprint(&p);
    p.blocks[0].presentation =
        presentation::describe("unsupported", B, &json!({"block_type":"button"}));
    assert!(
        matches!(&p.blocks[0].presentation,Some(Presentation::Card{kind,..}) if kind=="button")
    );
    p.cover_position = Some(17);
    assert_eq!(before, fingerprint(&p));
    p.blocks[0].text.push('!');
    assert_ne!(before, fingerprint(&p));
    Ok(())
}

#[test]
fn local_button_text_matches_preview_and_search() {
    let mut ws = Workspace::sample();
    let button = Block {
        text: "[unsupported]".into(),
        presentation: Some(Presentation::Card {
            kind: "button".into(),
            remote: A.into(),
            label: "Preview sample".into(),
            symbol: String::new(),
        }),
        ..Default::default()
    };
    ws.pages[0].blocks = vec![button].into();
    assert_eq!(ws.visible_text(&ws.pages[0].blocks[0]), "Preview sample");
    assert!(ws.search("Preview sample").contains(&0));
    assert!(!ws.search("[unsupported]").contains(&0));
}

#[test]
fn active_page_poll_and_background_upload_are_separate() -> Result<()> {
    use crate::ui::sync::next_auto;
    let mut ws = Workspace::sample();
    let i = run(&mut ws, &mut Server::default(), Mode::Pull)?;
    let time = ws.notion[&i].synced;
    let mut retry = HashMap::new();
    assert!(next_auto(&ws, i, time + 1, &retry).is_none());
    assert_eq!(next_auto(&ws, i, time + 2, &retry), Some((true, time, i)));
    ws.pause_imports = true;
    assert!(next_auto(&ws, i, time + 60, &retry).is_none());
    ws.pause_imports = false;
    assert!(next_auto(&ws, 0, time + 10, &retry).is_none());
    assert_eq!(next_auto(&ws, i, time + 10, &retry), Some((true, time, i)));
    ws.pages[i].blocks[2].text = "in progress".into();
    ws.pages[i].edited = Some(time + 10);
    assert!(next_auto(&ws, 0, time + 11, &retry).is_none());
    assert_eq!(next_auto(&ws, 0, time + 12, &retry), Some((false, time, i)));
    retry.insert(i, time + 100);
    assert!(next_auto(&ws, 0, time + 12, &retry).is_none());
    ws.notion.get_mut(&i).unwrap().automatic = false;
    assert!(next_auto(&ws, i, time + 200, &retry).is_none());
    Ok(())
}

#[test]
fn quick_edit_checks_parent_and_verifies_the_single_block() -> Result<()> {
    let (mut ws, mut api) = (Workspace::sample(), Server::default());
    api.blocks[2]["parent"] = json!({"page_id":PAGE});
    let i = run(&mut ws, &mut api, Mode::Pull)?;
    ws.pages[i].blocks[2].text = "Edited".into();
    api.reads = 0;
    run(&mut ws, &mut api, Mode::Auto)?;
    assert_eq!(api.reads, 3);
    assert_eq!(api.writes.len(), 1);
    assert!(ws.notion[&i].revision.is_empty());
    ws.pages[i].blocks[2].text = "Another edit".into();
    api.blocks[2]["paragraph"]["rich_text"] = text("Concurrent edit");
    assert!(run(&mut ws, &mut api, Mode::Auto).is_err());
    assert_eq!(api.writes.len(), 1);
    Ok(())
}
#[test]
fn restore_drafts_only_after_a_verified_read_and_never_send() -> Result<()> {
    let (mut ws, mut api) = (Workspace::sample(), Server::default());
    let i = run(&mut ws, &mut api, Mode::Pull)?;
    ws.notion.get_mut(&i).unwrap().automatic = false;
    ws.pages[i].blocks[2].text = "My draft".into();
    api.blocks[2]["paragraph"]["rich_text"] = text("New in Notion");
    let count = ws.pages.len();
    let job = ws.notion_job(PAGE.into(), Mode::Recover)?;
    ws.pages[i].blocks[2].text = "Still typing".into();
    assert!(
        ws.apply_notion(job.execute(&mut api, "bot".into(), None)?)
            .is_err()
    );
    assert_eq!(ws.pages.len(), count);
    run(&mut ws, &mut api, Mode::Recover)?;
    assert!(api.writes.is_empty());
    assert_eq!(ws.pages[count].blocks[2].text, "Still typing");
    assert!(!ws.notion.contains_key(&count));
    assert_eq!(ws.pages[i].blocks[2].text, "New in Notion");
    assert!(ws.notion[&i].automatic && !ws.notion[&i].dirty(&ws.pages[i]));
    Ok(())
}

#[test]
fn merges_only_disjoint_plain_text_edits_including_unicode() -> Result<()> {
    for quick in [true, false] {
        let (mut ws, mut api) = (Workspace::sample(), Server::default());
        if quick {
            api.blocks[2]["parent"] = json!({"page_id":PAGE});
        }
        api.blocks[2]["paragraph"]["rich_text"] = text("A café in Paris");
        let i = run(&mut ws, &mut api, Mode::Pull)?;
        ws.pages[i].blocks[2].text = "A café in Tokyo".into();
        api.blocks[2]["paragraph"]["rich_text"] = text("A ☕ in Paris");
        run(&mut ws, &mut api, Mode::Auto)?;
        assert_eq!(ws.pages[i].blocks[2].text, "A ☕ in Tokyo");
        assert_eq!(api.writes.len(), 1);
        ws.pages[i].blocks[2].text = "A ☕ in Rome".into();
        api.blocks[2]["paragraph"]["rich_text"] = text("A ☕ in Nice");
        assert!(run(&mut ws, &mut api, Mode::Auto).is_err());
        assert_eq!(api.writes.len(), 1);
    }
    Ok(())
}

#[test]
fn open_rechecks_warm_snapshot_even_if_timestamp_matches() -> Result<()> {
    let mut ws = Workspace::blank();
    let mut api = Server::default();
    let file = std::env::temp_dir().join(Uuid::new_v4().to_string());
    let db = cache::open(&file)?;
    let job = ws.notion_job(PAGE.into(), Mode::Pull)?;
    let i = ws.apply_notion(job.execute(&mut api, "bot".into(), Some(&db))?)?;
    api.reads = 0;
    api.blocks[1]["to_do"]["checked"] = json!(true);
    let job = ws.notion_job(PAGE.into(), Mode::Recheck)?;
    let update = job.execute(&mut api, "bot".into(), Some(&db))?;
    assert_eq!(
        api.reads, 5,
        "metadata twice plus two pages of results and nested children"
    );
    assert!(api.writes.is_empty());
    ws.apply_notion(update)?;
    assert!(matches!(ws.pages[i].blocks[1].kind, Kind::Todo(true)));
    assert!(!ws.notion[&i].dirty(&ws.pages[i]));
    drop(db);
    std::fs::remove_file(file.with_extension("notion.sqlite3"))?;
    Ok(())
}

#[test]
fn reopening_while_editing_keeps_both_versions_and_merges_separate_blocks() -> Result<()> {
    let mut ws = Workspace::blank();
    let mut api = Server::default();
    let i = run(&mut ws, &mut api, Mode::Pull)?;
    api.blocks[1]["to_do"]["checked"] = json!(true);
    let response =
        ws.notion_job(PAGE.into(), Mode::Recheck)?
            .execute(&mut api, "bot".into(), None)?;
    ws.pages[i].blocks[2].text = "Local change".into();
    assert!(ws.apply_notion(response).is_err());
    assert_eq!(ws.pages[i].blocks[2].text, "Local change");
    assert!(ws.notion_job(PAGE.into(), Mode::Recheck).is_err());
    assert!(api.writes.is_empty());
    run(&mut ws, &mut api, Mode::Auto)?;
    assert_eq!(ws.pages[i].blocks[2].text, "Local change");
    assert!(matches!(ws.pages[i].blocks[1].kind, Kind::Todo(true)));
    assert_eq!(api.writes.len(), 1);
    assert!(!ws.notion[&i].dirty(&ws.pages[i]));
    Ok(())
}

#[test]
fn pending_edits_follow_changes_in_other_windows_and_new_baselines() -> Result<()> {
    use crate::ui::sync::watch::PendingEdits;
    let mut ws = Workspace::blank();
    let mut api = Server::default();
    let i = run(&mut ws, &mut api, Mode::Pull)?;
    let mut pending = PendingEdits::default();
    assert!(pending.get(&ws).is_empty());
    let initial = ws.clone();
    ws.pages[i].blocks[2].text = "A second window edited this".into();
    pending.track(&initial, &ws);
    assert!(pending.get(&ws).contains(&i));
    let edited = ws.clone();
    run(&mut ws, &mut api, Mode::Auto)?;
    pending.track(&edited, &ws);
    assert!(pending.get(&ws).is_empty());
    pending.track(&ws, &edited);
    assert!(pending.get(&edited).contains(&i));
    ws.notion.remove(&i);
    pending.track(&edited, &ws);
    assert!(pending.get(&ws).is_empty());
    Ok(())
}

#[test]
fn window_events_survive_busy_worker_and_follow_latest_page() -> Result<()> {
    use crate::ui::sync::watch::{PendingEdits, Watch};
    use std::sync::atomic::Ordering;
    let mut ws = Workspace::blank();
    let mut api = Server::default();
    let id = run(&mut ws, &mut api, Mode::Pull)?;
    let t = ws.notion[&id].synced;
    let mut watch = Watch::default();
    let a = 1u64.into();
    let b = 2u64.into();
    let mut pending = PendingEdits::default();
    let no_retry = HashMap::new();
    watch.show(a, Some(id), true);
    assert_eq!(watch.take(&ws, t, &no_retry), Some(id));
    let scan = watch.reading(None);
    watch.show(a, Some(id), true);
    assert!(scan.load(Ordering::Relaxed));
    watch.finished();
    let flag = watch.reading(Some(id));
    watch.show(a, Some(id), true);
    watch.show(a, Some(id), true);
    assert!(!flag.load(Ordering::Relaxed));
    assert_eq!(watch.take(&ws, t, &no_retry), Some(id));
    assert_eq!(watch.take(&ws, t, &no_retry), None);
    watch.blur(a);
    assert!(!watch.foreground());
    assert!(watch.due(&ws, t + 2, &no_retry, pending.get(&ws)).is_none());
    assert_eq!(
        watch.due(&ws, t + 15, &no_retry, pending.get(&ws)),
        Some((true, t, id))
    );
    let other = ws.pages.len();
    ws.pages.push(ws.pages[id].clone());
    let mut link = ws.notion[&id].clone();
    link.remote = B.into();
    ws.notion.insert(other, link);
    watch.show(b, Some(other), true);
    assert!(flag.load(Ordering::Relaxed));
    watch.finished();
    assert_eq!(
        watch.due(&ws, t + 2, &no_retry, pending.get(&ws)),
        Some((true, t, other))
    );
    watch.show(b, Some(id), true);
    assert_eq!(watch.take(&ws, t, &no_retry), Some(id));
    assert!(watch.take(&ws, t, &no_retry).is_none());
    watch.show(b, None, false);
    watch.show(a, None, false);
    assert!(
        watch
            .due(&ws, t + 100, &no_retry, pending.get(&ws))
            .is_none()
    );
    Ok(())
}

#[test]
fn recheck_respects_pause_retry_lock_and_unsent_changes() -> Result<()> {
    use crate::ui::sync::{plan_downloads, retry_delay, watch::Watch};
    let mut ws = Workspace::blank();
    let i = run(&mut ws, &mut Server::default(), Mode::Pull)?;
    let mut watch = Watch::default();
    watch.show(1u64.into(), Some(i), true);
    let retry = HashMap::from([(i, 20)]);
    assert_eq!(watch.take(&ws, 19, &retry), None);
    ws.pause_imports = true;
    assert_eq!(watch.take(&ws, 20, &retry), None);
    ws.pause_imports = false;
    ws.pages[i].locked = true;
    assert_eq!(watch.take(&ws, 20, &retry), None);
    ws.pages[i].locked = false;
    ws.pages[i].title.push('!');
    assert_eq!(watch.take(&ws, 20, &retry), None);
    ws.pages[i].title.pop();
    assert_eq!(watch.take(&ws, 20, &retry), Some(i));
    ws.notion.get_mut(&i).unwrap().automatic = false;
    watch.show(1u64.into(), Some(i), true);
    assert_eq!(watch.take(&ws, 21, &retry), None);
    assert!(ws.notion_job(PAGE.into(), Mode::Recheck).is_err());
    assert!(
        plan_downloads(
            &ws,
            vec![Found {
                id: PAGE.into(),
                database: false,
                revision: "new".into()
            }],
            now()
        )
        .is_empty()
    );
    assert_eq!([1, 2, 3, 4, 5, 99].map(retry_delay), [2, 4, 8, 16, 30, 30]);
    Ok(())
}
