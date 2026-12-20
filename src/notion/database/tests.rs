use super::*;
use serde_json::json;

const DB: &str = "01010101010101010101010101010101";
const SOURCE: &str = "02020202020202020202020202020202";
const FIRST: &str = "03030303030303030303030303030303";
const SECOND: &str = "04040404040404040404040404040404";

fn rich(s: &str) -> Value {
    json!([{"type":"text","plain_text":s,"text":{"content":s}}])
}

struct Data {
    schema: Value,
    pages: Vec<Value>,
    writes: Vec<(String, Value)>,
    incomplete: bool,
    race: bool,
    interrupted: bool,
}
impl Default for Data {
    fn default() -> Self {
        let schema = json!({"object":"data_source","id":SOURCE,"parent":{"database_id":DB},"title":rich("Reading list"),"properties":{
            "Name":{"type":"title","id":"title"},
            "Read":{"type":"checkbox","id":"r%2F"},
            "Pages":{"type":"number","id":"num"},
            "Notes":{"type":"rich_text","id":"notes"},
            "Summary":{"type":"formula","id":"derived"},
            "Stage":{"type":"status","id":"status","status":{"options":[{"name":"Next","id":"a"},{"name":"Done","id":"b"}]}}
        }});
        let pages=[(FIRST,"Nori"),(SECOND,"Seas")].into_iter().map(|(id,name)|json!({
            "object":"page","id":id,"last_edited_time":"2026-12-13T00:00:00Z",
            "parent":{"type":"data_source_id","data_source_id":SOURCE,"database_id":DB},
            "properties":{
                "Name":{"type":"title","id":"title","title":rich(name)},
                "Read":{"type":"checkbox","id":"r%2F","checkbox":false},
                "Pages":{"type":"number","id":"num","number":128},
                "Notes":{"type":"rich_text","id":"notes","rich_text":rich("Short")},
                "Summary":{"type":"formula","id":"derived","formula":{"type":"string","string":"Ready"}},
                "Stage":{"type":"status","id":"status","status":{"name":"Next","id":"a"}}
            }
        })).collect();
        Self {
            schema,
            pages,
            writes: vec![],
            incomplete: false,
            race: false,
            interrupted: false,
        }
    }
}
impl Api for Data {
    fn request(&mut self, path: &str, body: Option<&Value>) -> Result<Value> {
        if path == format!("databases/{DB}") {
            return Ok(json!({"object":"database","id":DB,"data_sources":[
                {"id":SOURCE,"name":"Reading list"},{"id":SECOND,"name":"Authors"}]}));
        }
        if path == format!("data_sources/{SOURCE}") {
            return Ok(self.schema.clone());
        }
        if path == format!("views?data_source_id={SOURCE}") {
            return Ok(json!({"results":[{"id":SECOND}]}));
        }
        if path == format!("views/{SECOND}/queries") {
            assert_eq!(body.unwrap()["page_size"], 100);
            return Ok(
                json!({"id":FIRST,"results":[{"id":SECOND}],"has_more":true,"next_cursor":"a/b"}),
            );
        }
        if path == format!("views/{SECOND}/queries/{FIRST}?start_cursor=a%2Fb&page_size=100") {
            return Ok(json!({"results":[{"id":FIRST}],"has_more":false}));
        }
        if path == format!("views/{SECOND}") {
            return Ok(
                json!({"type":"gallery","parent":{"database_id":SECOND},"data_source_id":SOURCE,"configuration":{"properties":[{"property_id":"notes","visible":false},{"property_id":"num","visible":true,"width":123},{"property_id":"r/","visible":true}]}}),
            );
        }
        if path.starts_with(&format!("data_sources/{SOURCE}/query?")) {
            if !path.ends_with("?filter_properties=title") {
                let props: Vec<_> =
                    url::form_urlencoded::parse(path.split_once('?').unwrap().1.as_bytes())
                        .map(|(_, v)| v.into_owned())
                        .collect();
                for name in self.schema["properties"].as_object().unwrap().keys() {
                    assert!(props.contains(name));
                }
            }
            let query = body.unwrap();
            assert_eq!(query["result_type"], "page");
            let first = query["start_cursor"].is_null();
            if !first {
                assert_eq!(query["start_cursor"], "after one");
            }
            return Ok(
                json!({"results":[self.pages[usize::from(!first)]],"has_more":first,
                "next_cursor":"after one","request_status":{"type":if self.incomplete {"incomplete"} else {"complete"}}}),
            );
        }
        let id = path.strip_prefix("pages/").context("unknown route")?;
        let page = self
            .pages
            .iter_mut()
            .find(|p| p["id"] == id)
            .context("unknown row")?;
        if let Some(patch) = body {
            ensure!(!self.interrupted || self.writes.is_empty(), "interrupted");
            self.writes.push((id.to_string(), patch.clone()));
            for (id, prop) in patch["properties"].as_object().unwrap() {
                let p = page["properties"]
                    .as_object_mut()
                    .unwrap()
                    .values_mut()
                    .find(|p| p["id"] == *id)
                    .unwrap();
                let kind = p["type"].as_str().unwrap().to_owned();
                p[&kind] = prop[&kind].clone();
                if kind == "status" && p[&kind]["id"] == "b" {
                    p[&kind]["name"] = json!("Done");
                }
            }
        } else if self.race {
            page["properties"]["Pages"]["number"] = json!(300);
        }
        Ok(page.clone())
    }
}
fn sync(ws: &mut Workspace, server: &mut Data, mode: Mode) -> Result<usize> {
    let job = if mode == Mode::Pull {
        ws.database_job(SOURCE.into())?
    } else {
        ws.notion_job(SOURCE.into(), mode)?
    };
    ws.apply_notion(job.execute(server, "bot".into(), None)?)
}
fn table(ws: &mut Workspace, i: usize) -> &mut Table {
    ws.pages[i].blocks[0].table.as_mut().unwrap()
}

#[test]
fn trailing_database_caret_does_not_stop_refresh_or_drop_a_note() -> Result<()> {
    let mut server = Data::default();
    let mut ws = Workspace::sample();
    let i = sync(&mut ws, &mut server, Mode::Pull)?;
    ws.pages[i].blocks.push(Block::default());
    server.pages[0]["properties"]["Pages"]["number"] = json!(142);
    sync(&mut ws, &mut server, Mode::Auto)?;
    assert_eq!(table(&mut ws, i).rows[1][2].text, "142");
    assert!(!ws.notion[&i].dirty(&ws.pages[i]));
    ws.pages[i].blocks.push(Block {
        text: "Personal note".into(),
        ..Default::default()
    });
    assert!(sync(&mut ws, &mut server, Mode::Auto).is_err());
    assert_eq!(ws.pages[i].blocks[1].text, "Personal note");
    assert!(server.writes.is_empty());
    Ok(())
}

#[test]
fn paginates_sources_keeps_stable_rows_and_updates_only_changed_properties() -> Result<()> {
    let mut server = Data::default();
    let sources = sources_with(&mut server, DB)?;
    assert_eq!(sources.len(), 2);
    assert_eq!(sources[0].name, "Reading list");
    assert_eq!(sources[0].id, SOURCE);
    let mut ws = Workspace::sample();
    let i = sync(&mut ws, &mut server, Mode::Pull)?;
    let index = ws.notion[&i].database.as_ref().unwrap();
    assert_eq!(index.count(), 2);
    assert_eq!(index.kind(0), "title");
    assert!(index.can_edit(1, 2) && !index.can_edit(1, 5));
    assert_eq!(index.options(4).collect::<Vec<_>>(), vec!["Done", "Next"]);
    assert_eq!(index.row_page(index.records[0].key), Some(FIRST));
    let t = table(&mut ws, i);
    assert_eq!(t.rows[1][5].text, "Ready");
    let first = t.row_keys[1];
    t.rows[1][3].text = "true".into();
    t.rows[1][4].text = "Done".into();
    t.rows[1][0].text = "A title".into();
    t.widths[1] = 216.;
    server.pages[0]["properties"]["Pages"]["number"] = json!(140);
    server.pages.swap(0, 1);
    assert!(sync(&mut ws, &mut server, Mode::Pull).is_err());
    assert!(ws.notion[&i].automatic);
    assert!(server.writes.is_empty());
    sync(&mut ws, &mut server, Mode::Auto)?;
    assert!(ws.notion[&i].automatic);
    assert_eq!(server.writes.len(), 1);
    assert_eq!(server.writes[0].0, FIRST);
    let patch = &server.writes[0].1["properties"];
    assert_eq!(patch.as_object().unwrap().len(), 3);
    assert_eq!(patch["title"]["title"][0]["text"]["content"], "A title");
    assert_eq!(patch["r%2F"], json!({"checkbox":true}));
    assert_eq!(patch["status"], json!({"status":{"id":"b"}}));
    let t = table(&mut ws, i);
    assert_eq!(t.row_keys[2], first);
    assert_eq!(t.rows[2][2].text, "140");
    assert_eq!(t.widths[1], 216.);
    assert!(!ws.notion[&i].dirty(&ws.pages[i]));
    let bytes = serde_json::to_vec(&ws)?;
    let ws: Workspace = serde_json::from_slice(&bytes)?;
    assert!(!ws.notion[&i].dirty(&ws.pages[i]));
    Ok(())
}

#[test]
fn rejects_incomplete_queries_invalid_cells_locks_and_late_conflicts_before_write() -> Result<()> {
    let mut ws = Workspace::sample();
    let mut server = Data {
        incomplete: true,
        ..Default::default()
    };
    assert!(sync(&mut ws, &mut server, Mode::Pull).is_err());
    assert!(ws.notion.is_empty());
    server.incomplete = false;
    let i = sync(&mut ws, &mut server, Mode::Pull)?;
    table(&mut ws, i).rows[1][2].text = "180".into();
    for (col, bad) in [(5, "invalid"), (4, "unknown"), (2, "NaN"), (3, "unknown")] {
        let prior = std::mem::replace(&mut table(&mut ws, i).rows[2][col].text, bad.into());
        assert!(sync(&mut ws, &mut server, Mode::Send).is_err());
        table(&mut ws, i).rows[2][col].text = prior;
    }
    server.pages[0]["is_locked"] = json!(true);
    assert!(sync(&mut ws, &mut server, Mode::Send).is_err());
    server.pages[0]["is_locked"] = json!(false);
    server.race = true;
    assert!(sync(&mut ws, &mut server, Mode::Send).is_err());
    server.race = false;
    assert!(sync(&mut ws, &mut server, Mode::Send).is_err());
    assert!(server.writes.is_empty());
    Ok(())
}

#[test]
fn refuses_reordered_rows_and_preserves_partial_uploads() -> Result<()> {
    use crate::table::{Axis, Coord};
    let mut ws = Workspace::sample();
    let mut server = Data::default();
    let i = sync(&mut ws, &mut server, Mode::Pull)?;
    let a = Coord {
        row: 1,
        ..Default::default()
    };
    let b = Coord { row: 2, ..a };
    table(&mut ws, i).reorder(a, b, Axis::Row);
    assert!(sync(&mut ws, &mut server, Mode::Send).is_err());
    assert!(server.writes.is_empty());
    table(&mut ws, i).reorder(b, a, Axis::Row);
    for row in [1, 2] {
        table(&mut ws, i).rows[row][1].text = "New".into();
    }
    server.interrupted = true;
    assert!(sync(&mut ws, &mut server, Mode::Send).is_err());
    assert_eq!(server.writes.len(), 1);
    server.interrupted = false;
    sync(&mut ws, &mut server, Mode::Send)?;
    assert_eq!(server.writes.len(), 2);
    assert_ne!(server.writes[0].0, server.writes[1].0);
    Ok(())
}

#[test]
fn date_ranges_and_unsupported_content_stay_read_only() -> Result<()> {
    let mut field = Column {
        colors: Default::default(),
        key: Default::default(),
        id: "d".into(),
        kind: "date".into(),
        name: "Due".into(),
        options: Default::default(),
    };
    let date = json!({"type":"date","date":{"start":"2027-02-01","end":"2027-02-05"}});
    assert!(!values::decode(&field, &date)?.1);
    let mut cell = Cell {
        text: "2027-02-29".into(),
        ..Default::default()
    };
    assert!(values::encode(&field, &cell).is_err());
    cell.text = "2028-02-29".into();
    assert_eq!(
        values::encode(&field, &cell)?.0,
        json!({"date":{"start":"2028-02-29"}})
    );
    field.kind = "rich_text".into();
    assert!(
        !values::decode(
            &field,
            &json!({"rich_text":[{"type":"mention","plain_text":"You"}]})
        )?
        .1
    );
    Ok(())
}

#[test]
fn linked_database_resolves_shared_table_without_duplicate_downloads() -> Result<()> {
    let mut api = Data::default();
    let mut found = Vec::new();
    include_sources(&mut api, &mut found, vec![DB.to_owned(), DB.to_owned()]);
    assert_eq!(found.len(), 2);
    assert!(found.iter().all(|i| i.database));
    let mut ws = Workspace::sample();
    let id = sync(&mut ws, &mut api, Mode::Pull)?;
    assert_eq!(ws.local_target(DB), Some(id));
    assert_eq!(ws.local_target(SECOND), Some(id));
    let db = ws.notion[&id].database.as_ref().unwrap();
    assert!(db.views[0].gallery);
    assert_eq!(db.views[0].rows.as_ref().unwrap(), &[SECOND, FIRST]);
    assert_eq!(db.views[0].columns.len(), 3);
    assert_eq!(db.kind(db.views[0].columns[2].0), "checkbox");
    assert_eq!(db.views[0].columns[1].1, Some(123));
    assert_eq!(ws.local_target(SOURCE), Some(id));
    use crate::navigation::Section;
    assert!(ws.section_ids(Section::Private).contains(&id));
    ws.pages[0].blocks.push(Block {
        presentation: Some(Presentation::Card {
            kind: "child_database".into(),
            remote: DB.into(),
            label: String::new(),
            symbol: String::new(),
        }),
        ..Default::default()
    });
    assert!(!ws.section_ids(Section::Private).contains(&id));
    ws.recent.insert(0, id);
    for inline in [true, false] {
        ws.notion
            .get_mut(&id)
            .unwrap()
            .database
            .as_mut()
            .unwrap()
            .is_inline = Some(inline);
        for section in [Section::Private, Section::Recents] {
            assert_eq!(ws.section_ids(section).contains(&id), !inline);
        }
    }
    assert!(ws.search("Reading list").contains(&id));
    assert!(api.writes.is_empty());
    Ok(())
}

#[test]
fn incomplete_rows_preserve_readable_values_and_block_unknown_writes() -> Result<()> {
    let mut server = Data::default();
    let fields = server.pages[0]["properties"].as_object_mut().unwrap();
    fields.remove("Notes");
    let renamed = fields.remove("Pages").unwrap();
    fields.insert("Page count".into(), renamed);
    let mut ws = Workspace::sample();
    let i = sync(&mut ws, &mut server, Mode::Pull)?;
    let index = ws.notion[&i].database.as_ref().unwrap();
    assert!(!index.can_edit(1, 1));
    assert!(index.can_edit(2, 1));
    let row = &mut table(&mut ws, i).rows[1];
    assert_eq!(row[1].text, "Unavailable");
    assert_eq!(row[2].text, "128");
    row[1].text = "overwrite".into();
    assert!(sync(&mut ws, &mut server, Mode::Send).is_err());
    assert!(server.writes.is_empty());
    Ok(())
}

#[test]
fn view_pagination_filtered_failure_and_duplicate_ids() -> Result<()> {
    struct Client;
    impl Api for Client {
        fn request(&mut self, path: &str, _: Option<&Value>) -> Result<Value> {
            if path.starts_with("views?") {
                let id = if path.contains("start_cursor=") {
                    SECOND
                } else {
                    FIRST
                };
                return Ok(
                    json!({"results":[{"id":id},{"id":id}],"has_more":true,"next_cursor":"cursor/1"}),
                );
            }
            if path == format!("views/{FIRST}") || path == format!("views/{SECOND}") {
                return Ok(
                    json!({"parent":{"database_id":DB},"name":"Board","type":"board","data_source_id":SOURCE,
                    "filter":{"property":"Stage"},"configuration":{"group_by":{"property_id":"status"}}}),
                );
            }
            bail!("View unavailable")
        }
    }
    let cols = columns(&Data::default().schema, None)?;
    let result = views(&mut Client, SOURCE, &cols, None);
    assert_eq!(result.len(), 2);
    assert!(
        result
            .iter()
            .all(|v| v.unavailable && v.group == Some(4) && v.rows == Some(vec![]))
    );
    Ok(())
}

#[test]
fn dashboard_and_chart_metadata_preserve_ids_and_positions() -> Result<()> {
    struct Client;
    impl Api for Client {
        fn request(&mut self, path: &str, _: Option<&Value>) -> Result<Value> {
            if path == format!("views?data_source_id={SOURCE}") {
                return Ok(json!({"results":[]}));
            }
            if path == format!("views?database_id={DB}") {
                return Ok(json!({"results":[{"id":FIRST}]}));
            }
            if path == format!("views/{FIRST}") {
                return Ok(
                    json!({"type":"dashboard","parent":{"database_id":DB},"configuration":{"rows":[{"widgets":[{"view_id":SECOND}]}]}}),
                );
            }
            if path == format!("views/{SECOND}") {
                return Ok(
                    json!({"type":"chart","dashboard_view_id":FIRST,"parent":{"database_id":DB},"data_source_id":SOURCE,"configuration":{"chart_type":"number","value":{"property_id":"num","aggregator":"sum"}}}),
                );
            }
            bail!("No saved rows")
        }
    }
    let cols = columns(&Data::default().schema, None)?;
    let data = views(&mut Client, SOURCE, &cols, Some(DB));
    assert_eq!(data.len(), 2);
    assert_eq!(data[0].widgets[0][0], SECOND);
    assert_eq!(data[1].operation, "sum");
    assert_eq!(cols[data[1].measure.unwrap()].id, "num");
    assert_eq!(data[1].dashboard.as_deref(), Some(FIRST));
    Ok(())
}
#[test]
fn multi_select_accepts_only_known_unique_options() -> Result<()> {
    let mut server = Data::default();
    server.schema["properties"]["Tags"] = json!({"id":"tags","type":"multi_select","multi_select":{"options":[{"id":"one","name":"UI"},{"id":"two","name":"Docs"}]}});
    let cols = columns(&server.schema, None)?;
    let tags = cols.iter().find(|c| c.id == "tags").unwrap();
    let (mut cell, writable) = values::decode(
        tags,
        &json!({"type":"multi_select","multi_select":[{"id":"one","name":"UI"}]}),
    )?;
    assert!(writable);
    cell.text = "Docs, UI".into();
    assert_eq!(
        values::encode(tags, &cell)?.0,
        json!({"multi_select":[{"id":"two"},{"id":"one"}]})
    );
    for bad in ["UI, UI", "Unknown", "Docs,"] {
        cell.text = bad.into();
        assert!(values::encode(tags, &cell).is_err());
    }
    Ok(())
}

#[test]
fn database_reopen_reloads_rows_but_protects_local_changes() -> Result<()> {
    let mut server = Data::default();
    let mut ws = Workspace::blank();
    let i = sync(&mut ws, &mut server, Mode::Pull)?;
    server.pages[0]["properties"]["Pages"]["number"] = json!(455);
    sync(&mut ws, &mut server, Mode::Recheck)?;
    assert_eq!(table(&mut ws, i).rows[1][2].text, "455");
    table(&mut ws, i).rows[1][2].text = "688".into();
    assert!(sync(&mut ws, &mut server, Mode::Recheck).is_err());
    assert_eq!(table(&mut ws, i).rows[1][2].text, "688");
    assert!(server.writes.is_empty());
    Ok(())
}
