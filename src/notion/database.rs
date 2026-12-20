//! A data source is a linked page with a single native table. Each row
//! corresponds to a Notion page. Never address a row by its position or name.
use super::*;
use crate::table::{Cell, Table};
use serde_json::json;

#[cfg(test)]
mod tests;
mod values;

const RELOAD: &str = "The database layout changed. Keep a local copy before refreshing.";
const MAX_CELLS: usize = 12000;

#[derive(Clone)]
pub struct Source {
    pub id: String,
    pub name: String,
}

pub fn sources(token: String, id: String) -> Result<Vec<Source>> {
    sources_with(&mut api::Notion::connect(token)?, &id)
}

pub(super) fn sources_with(client: &mut impl Api, id: &str) -> Result<Vec<Source>> {
    let id = api::id(id)?;
    let database = client.get(&format!("databases/{id}"))?;
    ensure!(
        database["object"] == "database"
            && api::id(database["id"].as_str().unwrap_or_default())? == id
            && database["in_trash"] != true,
        "This database is unavailable."
    );
    let mut seen = HashSet::new();
    let mut sources = Vec::new();
    for value in database["data_sources"]
        .as_array()
        .context("Share the database with this connection.")?
    {
        let id = api::id(value["id"].as_str().unwrap_or_default())?;
        if seen.insert(id.clone()) {
            let name = value["name"]
                .as_str()
                .filter(|s| !s.is_empty())
                .unwrap_or("Untitled data source")
                .to_owned();
            sources.push(Source { id, name });
        }
    }
    ensure!(
        !sources.is_empty(),
        "No data sources were shared with this connection."
    );
    Ok(sources)
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Index {
    #[serde(default)]
    pub parent: Option<String>,
    #[serde(default)]
    pub views: Vec<View>,
    #[serde(default)]
    pub view_revision: u8,
    #[serde(default)]
    pub is_inline: Option<bool>,
    key: BlockId,
    header: BlockId,
    columns: Vec<Column>,
    records: Vec<Record>,
    details: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct Column {
    key: BlockId,
    id: String,
    name: String,
    kind: String,
    options: BTreeMap<String, String>,
    #[serde(default)]
    colors: BTreeMap<String, String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct Record {
    key: BlockId,
    id: String,
    cells: Vec<Baseline>,
    locked: bool,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct Baseline {
    local: String,
    remote: String,
    writable: bool,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct View {
    pub database: String,
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub group: Option<usize>,
    #[serde(default)]
    pub date: Option<usize>,
    #[serde(default)]
    pub unavailable: bool,
    #[serde(default)]
    pub end_date: Option<usize>,
    #[serde(default)]
    pub map_by: Option<usize>,
    #[serde(default)]
    pub form_closed: Option<bool>,
    #[serde(default)]
    pub chart_type: String,
    #[serde(default)]
    pub operation: String,
    #[serde(default)]
    pub measure: Option<usize>,
    #[serde(default)]
    pub dashboard: Option<String>,
    #[serde(default)]
    pub widgets: Vec<Vec<String>>,
    pub gallery: bool,
    pub columns: Vec<(usize, Option<u32>)>,
    pub rows: Option<Vec<String>>,
}

// A linked database has a different container ID from its source. Query
// its saved order separately, never using a filtered subset as a write baseline.
fn saved_rows(client: &mut impl Api, id: &str) -> Result<Vec<String>> {
    let path = format!("views/{id}/queries");
    let mut response = client.request(&path, Some(&json!({"page_size":100})))?;
    let query = api::id(response["id"].as_str().unwrap_or_default())?;
    let mut rows = Vec::new();
    let mut seen = HashSet::new();
    loop {
        ensure!(
            response["request_status"]["type"] != "incomplete",
            "Incomplete view"
        );
        for p in response["results"]
            .as_array()
            .context("Missing view rows")?
        {
            rows.push(api::id(p["id"].as_str().unwrap_or_default())?);
        }
        if response["has_more"] == false {
            return Ok(rows);
        }
        let cursor = response["next_cursor"]
            .as_str()
            .context("Missing view cursor")?;
        ensure!(
            seen.insert(cursor.to_owned()) && seen.len() < 100,
            "Invalid view cursor"
        );
        let params = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("start_cursor", cursor)
            .finish();
        response = client.get(&format!("{path}/{query}?{params}&page_size=100"))?;
    }
}
fn view_rows(client: &mut impl Api, source: &str, view: &Value) -> Result<Vec<String>> {
    let mut query = json!({"result_type":"page","page_size":100});
    for key in ["sorts", "filter"] {
        if !view[key].is_null() && view[key] != json!([]) {
            query[key] = view[key].clone();
        }
    }
    let mut ids = Vec::new();
    let mut cursors = HashSet::new();
    loop {
        let response = client.request(
            &format!("data_sources/{source}/query?filter_properties=title"),
            Some(&query),
        )?;
        ensure!(
            response["request_status"]["type"] != "incomplete",
            "Incomplete view"
        );
        for p in response["results"].as_array().context("Missing rows")? {
            ids.push(api::id(p["id"].as_str().unwrap_or_default())?);
        }
        if response["has_more"] == false {
            return Ok(ids);
        }
        let cursor = response["next_cursor"]
            .as_str()
            .context("Missing view cursor")?;
        ensure!(
            cursors.insert(cursor.to_owned()) && cursors.len() < 100,
            "Invalid view cursor"
        );
        query["start_cursor"] = cursor.into();
    }
}

fn view_ids(client: &mut impl Api, base: String) -> Vec<String> {
    let mut path = base.clone();
    let mut ids = Vec::new();
    let mut seen = HashSet::new();
    let mut cursors = HashSet::new();
    while let Ok(list) = client.get(&path) {
        for entry in list["results"].as_array().into_iter().flatten() {
            if let Ok(id) = api::id(entry["id"].as_str().unwrap_or_default())
                && seen.insert(id.clone())
            {
                ids.push(id);
            }
        }
        if list["has_more"] != true {
            break;
        }
        let Some(cursor) = list["next_cursor"].as_str() else {
            break;
        };
        if cursor.is_empty() || !cursors.insert(cursor.to_owned()) || cursors.len() >= 100 {
            break;
        }
        let params = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("start_cursor", cursor)
            .finish();
        path = format!("{base}&{params}");
    }
    ids
}

fn property_index(columns: &[Column], raw: &Value) -> Option<usize> {
    let id = raw.as_str()?;
    columns.iter().position(|c| c.id == id).or_else(|| {
        columns
            .iter()
            .position(|c| percent_encoding::percent_decode_str(&c.id).eq(id.bytes()))
    })
}
fn views(
    client: &mut impl Api,
    source: &str,
    columns: &[Column],
    parent: Option<&str>,
) -> Vec<View> {
    let mut result = vec![];
    let ids = view_ids(client, format!("views?data_source_id={source}"));
    let mut seen: HashSet<String> = ids.iter().cloned().collect();
    let mut pending: std::collections::VecDeque<_> = ids.into_iter().collect();
    if let Some(parent) = parent {
        for id in view_ids(client, format!("views?database_id={parent}")) {
            if seen.insert(id.clone()) {
                pending.push_back(id);
            }
        }
    }
    while let Some(id) = pending.pop_front() {
        let Ok(v) = client.get(&format!("views/{id}")) else {
            continue;
        };
        let is_dashboard = v["type"] == "dashboard" && v["data_source_id"].is_null();
        if !is_dashboard
            && api::id(v["data_source_id"].as_str().unwrap_or_default())
                .as_deref()
                .ok()
                != Some(source)
        {
            continue;
        }
        let container = v["parent"]["database_id"].as_str().or_else(|| {
            if v["dashboard_view_id"].is_string() {
                parent
            } else {
                None
            }
        });
        let Ok(database) = api::id(container.unwrap_or_default()) else {
            continue;
        };
        let mut widgets = vec![];
        if is_dashboard {
            for row in v["configuration"]["rows"].as_array().into_iter().flatten() {
                let row: Vec<_> = row["widgets"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|w| api::id(w["view_id"].as_str()?).ok())
                    .take(4)
                    .collect();
                for key in &row {
                    if seen.len() < 1000 && seen.insert(key.clone()) {
                        pending.push_back(key.clone());
                    }
                }
                widgets.push(row);
            }
        }
        let mut layout = vec![];
        for prop in v["configuration"]["properties"]
            .as_array()
            .into_iter()
            .flatten()
        {
            if prop["visible"] == false {
                continue;
            }
            // View configuration can return decoded short IDs while the
            // schema returns URL-encoded IDs. Keep original IDs for writes.
            if let Some(c) = property_index(columns, &prop["property_id"])
                && !layout.iter().any(|&(n, _)| n == c)
            {
                layout.push((c, prop["width"].as_u64().map(|w| w.clamp(60, 900) as u32)));
            }
        }
        let config = &v["configuration"];
        if config["properties"]
            .as_array()
            .is_some_and(|props| !props.is_empty())
            && !layout.iter().any(|p| p.0 == 0)
        {
            layout.insert(0, (0, None));
        }
        let group = property_index(columns, &config["group_by"]["property_id"])
            .or_else(|| property_index(columns, &config["x_axis"]["property_id"]));
        let date = [
            "date_property_id",
            "calendar_by",
            "timeline_by",
            "start_date_property_id",
        ]
        .into_iter()
        .find_map(|key| {
            property_index(columns, &config[key])
                .or_else(|| property_index(columns, &config[key]["property_id"]))
        });
        let rows = if is_dashboard || v["type"] == "form" || v["type"] == "custom" {
            Some(vec![])
        } else {
            saved_rows(client, &id)
                .or_else(|_| view_rows(client, source, &v))
                .ok()
        };
        let metric = if config["chart_type"] == "number" {
            &config["value"]
        } else {
            &config["y_axis"]
        };
        // Never silently expose a whole source through a filtered view.
        let unavailable = rows.is_none() && !v["filter"].is_null();
        let rows = if unavailable { Some(vec![]) } else { rows };
        result.push(View {
            database,
            id,
            group,
            date,
            unavailable,
            widgets,
            dashboard: v["dashboard_view_id"]
                .as_str()
                .and_then(|s| api::id(s).ok()),
            end_date: property_index(columns, &config["end_date_property_id"]),
            map_by: property_index(columns, &config["map_by"]),
            form_closed: config["is_form_closed"].as_bool(),
            chart_type: config["chart_type"].as_str().unwrap_or_default().to_owned(),
            operation: metric["aggregator"].as_str().unwrap_or_default().to_owned(),
            measure: property_index(columns, &metric["property_id"]),
            name: v["name"].as_str().unwrap_or_default().to_owned(),
            kind: v["type"].as_str().unwrap_or("table").to_owned(),
            gallery: v["type"] == "gallery",
            columns: layout,
            rows,
        });
    }
    result
}

impl Index {
    pub fn contains_database(&self, id: &str) -> bool {
        self.parent.as_deref() == Some(id) || self.views.iter().any(|v| v.database == id)
    }
    pub fn color(&self, c: usize, label: &str) -> &str {
        self.columns
            .get(c)
            .and_then(|col| col.colors.get(label))
            .map_or("default", String::as_str)
    }
    pub fn record_ids(&self) -> impl Iterator<Item = &str> {
        self.records.iter().map(|r| r.id.as_str())
    }

    pub fn count(&self) -> usize {
        self.records.len()
    }

    pub fn matches(&self, block: &Block) -> bool {
        block.key == self.key && block.kind == Kind::Table
    }

    pub fn can_edit(&self, row: usize, col: usize) -> bool {
        row.checked_sub(1)
            .and_then(|i| self.records.get(i))
            .is_some_and(|r| !r.locked && r.cells.get(col).is_some_and(|v| v.writable))
    }

    pub fn text_input(&self, row: usize, col: usize) -> bool {
        self.can_edit(row, col) && !matches!(self.kind(col), "checkbox" | "select" | "status")
    }

    pub fn kind(&self, col: usize) -> &str {
        self.columns.get(col).map_or("", |c| c.kind.as_str())
    }

    pub fn options(&self, col: usize) -> impl Iterator<Item = &str> {
        self.columns
            .get(col)
            .into_iter()
            .flat_map(|c| c.options.keys().map(String::as_str))
    }

    pub fn aligned(&self, t: &Table) -> bool {
        t.column_keys
            .iter()
            .copied()
            .eq(self.columns.iter().map(|c| c.key))
            && t.row_keys
                .iter()
                .copied()
                .eq(std::iter::once(self.header).chain(self.records.iter().map(|r| r.key)))
            && t.rows.len() == self.records.len() + 1
            && t.widths.len() == self.columns.len()
            && t.spans.is_empty()
    }

    pub fn row_page(&self, key: BlockId) -> Option<&str> {
        self.records
            .iter()
            .find(|r| r.key == key)
            .map(|r| r.id.as_str())
    }
}

impl Workspace {
    pub fn database_job(&self, remote: String) -> Result<Job> {
        let mut job = self.notion_job(remote, Mode::Pull)?;
        ensure!(
            job.id.is_none() || job.database,
            "This ID belongs to a linked page."
        );
        job.database = true;
        Ok(job)
    }
}

fn columns(schema: &Value, prior: Option<&Index>) -> Result<Vec<Column>> {
    let mut columns = vec![];
    let mut seen = HashSet::new();
    for (name, property) in schema["properties"]
        .as_object()
        .context("Missing data source schema.")?
    {
        let id = property["id"].as_str().context("Missing property ID.")?;
        let kind = property["type"]
            .as_str()
            .context("Missing property type.")?;
        ensure!(
            !id.is_empty() && seen.insert(id),
            "Duplicate data source property."
        );
        let key = prior
            .and_then(|i| i.columns.iter().find(|c| c.id == id))
            .map(|c| c.key)
            .unwrap_or_default();
        let mut options = BTreeMap::new();
        let mut colors = BTreeMap::new();
        if matches!(kind, "select" | "status" | "multi_select")
            && let Some(choices) = property[kind]["options"].as_array()
        {
            for choice in choices {
                if let (Some(name), Some(id)) = (choice["name"].as_str(), choice["id"].as_str()) {
                    if let Some(color) = choice["color"].as_str() {
                        colors.insert(name.to_owned(), color.to_owned());
                    }
                    ensure!(
                        options.insert(name.into(), id.into()).is_none(),
                        "Ambiguous database options."
                    );
                }
            }
        }
        columns.push(Column {
            key,
            id: id.into(),
            name: name.clone(),
            kind: kind.into(),
            options,
            colors,
        });
    }
    ensure!(
        columns.iter().filter(|c| c.kind == "title").count() == 1,
        "Missing or ambiguous data source title."
    );
    ensure!(
        columns.len() <= 100,
        "This database has more than 100 columns."
    );
    columns.sort_by_key(|c| (c.kind != "title", c.name.to_lowercase(), c.id.clone()));
    Ok(columns)
}

fn read_schema(client: &mut impl Api, id: &str) -> Result<Value> {
    let schema = client.get(&format!("data_sources/{id}"))?;
    ensure!(
        schema["object"] == "data_source"
            && api::id(schema["id"].as_str().unwrap_or_default())? == id
            && schema["in_trash"] != true,
        "Data source is missing or in Trash."
    );
    Ok(schema)
}

fn parent(page: &Value, source: &str) -> Result<()> {
    ensure!(
        page["object"] == "page"
            && page["parent"]["type"] == "data_source_id"
            && api::id(
                page["parent"]["data_source_id"]
                    .as_str()
                    .unwrap_or_default()
            )? == source
            && page["in_trash"] != true
            && page["archived"] != true
            && page["is_archived"] != true,
        "A database row was moved, archived or removed."
    );
    Ok(())
}

fn property<'a>(row: &'a Value, col: &Column) -> Result<&'a Value> {
    let fields = row["properties"].as_object().context(RELOAD)?;
    let value = fields
        .get(&col.name)
        .filter(|v| v["id"] == col.id)
        .or_else(|| fields.values().find(|v| v["id"] == col.id))
        .context(RELOAD)?;
    ensure!(
        value["type"] == col.kind && value.get(&col.kind).is_some(),
        "{RELOAD}"
    );
    Ok(value)
}

// Missing or unsupported properties must not turn into editable blank cells.
// Keep write checks strict, including the ID and the type on readback.
fn read_cell(row: &Value, col: &Column) -> Result<(Cell, Baseline)> {
    let (cell, writable, remote) = match property(row, col) {
        Ok(value) => {
            let (cell, writable) = values::decode(col, value)?;
            (cell, writable, hash(&value[&col.kind]))
        }
        Err(e) if col.kind == "title" => return Err(e),
        Err(_) => (
            Cell {
                text: if col.kind == "button" {
                    "Open in Notion"
                } else {
                    "Unavailable"
                }
                .into(),
                ..Default::default()
            },
            false,
            String::new(),
        ),
    };
    let base = Baseline {
        local: hash(&cell),
        remote,
        writable,
    };
    Ok((cell, base))
}

fn download(client: &mut impl Api, source: &str, prior: Option<&Index>) -> Result<(Page, Index)> {
    let schema = read_schema(client, source)?;
    let columns = columns(&schema, prior)?;
    let name = blocks::rich(&schema["title"])?.0;
    let icon = media::icon(client, &schema["icon"]);
    let header = prior.map(|i| i.header).unwrap_or_default();
    let mut records = Vec::new();
    let mut table = Table {
        header_row: true,
        header_column: false,
        rows: vec![
            columns
                .iter()
                .map(|c| Cell {
                    text: c.name.clone(),
                    ..Default::default()
                })
                .collect(),
        ],
        row_keys: vec![header],
        column_keys: columns.iter().map(|c| c.key).collect(),
        widths: columns
            .iter()
            .map(|c| match c.kind.as_str() {
                "title" => 250.,
                "rich_text" => 220.,
                "checkbox" => 110.,
                "number" => 120.,
                _ => 165.,
            })
            .collect(),
        spans: vec![],
    };
    let keys: HashMap<_, _> = prior
        .into_iter()
        .flat_map(|i| &i.records)
        .map(|r| (&r.id, r.key))
        .collect();
    // Since 2026-12-01, unprojected queries only include titles.
    let fields = url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs(
            columns
                .iter()
                .map(|c| ("filter_properties", c.name.as_str())),
        )
        .finish();
    let path = format!("data_sources/{source}/query?{fields}");
    let mut query = json!({"result_type":"page","page_size":100,
        "sorts":[{"timestamp":"created_time","direction":"ascending"}]});
    let mut cursors = HashSet::new();
    let mut seen = HashSet::new();
    loop {
        let response = client.request(&path, Some(&query))?;
        ensure!(
            response["request_status"]["type"] != "incomplete",
            "Notion returned an incomplete database. Kept your local copy."
        );
        for p in response["results"]
            .as_array()
            .context("Missing database rows.")?
        {
            if p["is_archived"] == true || p["in_trash"] == true || p["archived"] == true {
                continue;
            }
            parent(p, source)?;
            let id = api::id(p["id"].as_str().unwrap_or_default())?;
            ensure!(
                seen.insert(id.clone()),
                "Duplicate row in the Notion query. Retry the download."
            );
            ensure!(
                seen.len() <= 10000 && seen.len() * columns.len() <= MAX_CELLS,
                "This database exceeds Notion Phoenix’s 12,000-cell limit. No partial copy was saved."
            );
            let key = keys.get(&id).copied().unwrap_or_default();
            let mut cells = Vec::new();
            let mut bases = Vec::new();
            for col in &columns {
                let (cell, base) = read_cell(p, col)?;
                bases.push(base);
                cells.push(cell);
            }
            table.rows.push(cells);
            table.row_keys.push(key);
            records.push(Record {
                id,
                key,
                cells: bases,
                locked: p["is_locked"] == true,
            });
        }
        if !response["has_more"]
            .as_bool()
            .context("Missing data source pagination status.")?
        {
            break;
        }
        let cursor = response["next_cursor"]
            .as_str()
            .context("Missing data source cursor.")?;
        ensure!(
            !cursor.is_empty() && cursors.insert(cursor.to_string()) && cursors.len() <= 150,
            "Invalid data source pagination."
        );
        query["start_cursor"] = cursor.into();
    }
    ensure!(table.valid(), "Invalid Notion table.");
    let key = prior.map(|i| i.key).unwrap_or_default();
    let parent = schema["parent"]["database_id"]
        .as_str()
        .and_then(|s| api::id(s).ok());
    let is_inline = parent
        .as_ref()
        .and_then(|id| client.get(&format!("databases/{id}")).ok())
        .and_then(|db| db["is_inline"].as_bool())
        .or_else(|| {
            prior
                .filter(|db| db.parent == parent)
                .and_then(|db| db.is_inline)
        });
    let index = Index {
        view_revision: 5,
        views: vec![],
        parent,
        is_inline,
        key,
        header,
        columns,
        records,
        details: hash((&name, &icon)),
    };
    let page = Page {
        title: name,
        icon,
        cover: client
            .cover(&schema["cover"])
            .map(|p| p.path)
            .unwrap_or_default(),
        wide: true,
        created: Some(now()),
        edited: Some(now()),
        blocks: vec![Block {
            key,
            kind: Kind::Table,
            table: Some(Box::new(table)),
            ..Default::default()
        }]
        .into(),
        ..Default::default()
    };
    Ok((page, index))
}

struct Change {
    id: String,
    body: Value,
    fields: Vec<(usize, String, Cell)>,
}

fn plan(local: &Page, old: &Index, remote: &Index) -> Result<Vec<Change>> {
    ensure!(
        // The editor can add an empty paragraph after a full-page table.
        // Never discard an actual note, image, styled paragraph or second table.
        !local.blocks.is_empty()
            && local.blocks[1..].iter().all(Block::empty_placeholder)
            && old.matches(&local.blocks[0])
            && hash((&local.title, &local.icon)) == old.details
            && old.columns == remote.columns,
        "{RELOAD}"
    );
    let b = canonical(&local.blocks[0]);
    let t = local.blocks[0].table.as_ref().context(RELOAD)?;
    let mut clean = b;
    let data = clean.table.take().context(RELOAD)?;
    ensure!(
        clean
            == Block {
                key: old.key,
                kind: Kind::Table,
                ..Default::default()
            }
            && t.valid()
            && t.spans.is_empty()
            && t.header_row
            && !t.header_column
            && t.column_keys
                .iter()
                .copied()
                .eq(old.columns.iter().map(|c| c.key))
            && t.row_keys
                .iter()
                .copied()
                .eq(std::iter::once(old.header).chain(old.records.iter().map(|r| r.key)))
            && t.rows.len() == old.records.len() + 1
            && t.widths.len() == old.columns.len()
            && data.rows[0].iter().zip(&old.columns).all(|(v, c)| *v
                == Cell {
                    text: c.name.clone(),
                    ..Default::default()
                }),
        "{RELOAD}"
    );
    let by_id: HashMap<_, _> = remote.records.iter().map(|r| (&r.id, r)).collect();
    let mut changes = Vec::new();
    for (record, cells) in old.records.iter().zip(data.rows.iter().skip(1)) {
        ensure!(record.cells.len() == cells.len(), "{RELOAD}");
        let mut properties = json!({});
        let mut fields = vec![];
        for (col, (cell, base)) in cells.iter().zip(&record.cells).enumerate() {
            let local_hash = hash(cell);
            if local_hash == base.local {
                continue;
            }
            let other = by_id
                .get(&record.id)
                .context("An edited database row was removed or archived.")?;
            let fresh = &other.cells[col];
            if local_hash == fresh.local {
                continue;
            }
            let field = &old.columns[col];
            ensure!(
                !other.locked && !record.locked,
                "Unlock this database row in Notion before sending changes."
            );
            ensure!(
                fresh.remote == base.remote,
                "Both copies changed the {} property. Local edits were kept.",
                field.name
            );
            ensure!(
                fresh.writable && base.writable,
                "{} is read-only or contains unsupported content.",
                field.name
            );
            let (value, expected) =
                values::encode(field, cell).with_context(|| format!("Check {}.", field.name))?;
            properties[&field.id] = value;
            fields.push((col, fresh.remote.clone(), expected));
        }
        if !fields.is_empty() {
            let body = json!({"properties":properties});
            api::validate_size(&body)?;
            changes.push(Change {
                id: record.id.clone(),
                body,
                fields,
            });
        }
    }
    Ok(changes)
}

fn check_row(
    p: &Value,
    source: &str,
    columns: &[Column],
    change: &Change,
    after: bool,
) -> Result<()> {
    parent(p, source)?;
    ensure!(
        p["is_locked"] != true && api::id(p["id"].as_str().unwrap_or_default())? == change.id,
        "The database row changed or was locked."
    );
    for (i, prior, expected) in &change.fields {
        let field = &columns[*i];
        let value = property(p, field)?;
        if after {
            ensure!(
                values::decode(field, value)?.0 == *expected,
                "Notion returned a different value for {}. Local changes were kept.",
                field.name
            );
        } else {
            ensure!(
                hash(&value[&field.kind]) == *prior,
                "{} changed before upload. Refresh the row.",
                field.name
            );
        }
    }
    Ok(())
}

pub(super) fn execute(job: Job, client: &mut impl Api, bot: String) -> Result<Update> {
    let old = job.previous.as_ref().and_then(|l| l.database.as_ref());
    let (mut page, mut index) = download(client, &job.remote, old)?;
    let mut sent = 0;
    if let (Some(local), Some(old), Some(link)) = (&job.local, old, &job.previous)
        && job.mode != Mode::Recover
        && link.dirty(local)
    {
        ensure!(job.mode != Mode::Pull, "Pending database changes.");
        let changes = plan(local, old, &index)?;
        let row_numbers: HashMap<_, _> = index
            .records
            .iter()
            .enumerate()
            .map(|(i, r)| (r.id.clone(), i))
            .collect();
        for change in &changes {
            let path = format!("pages/{}", change.id);
            check_row(
                &metadata(client, &change.id)?,
                &job.remote,
                &index.columns,
                change,
                false,
            )?;
            let response = client.request(&path, Some(&change.body)).with_context(|| {
                format!(
                    "Stopped after {sent} confirmed database rows. Check Notion before retrying."
                )
            })?;
            check_row(&response, &job.remote, &index.columns, change, true)?;
            let i = row_numbers[&change.id];
            let t = page.blocks[0].table.as_mut().unwrap();
            for (col, field) in index.columns.iter().enumerate() {
                let (cell, base) = read_cell(&response, field)?;
                index.records[i].cells[col] = base;
                t.rows[i + 1][col] = cell;
            }
            sent += 1;
        }
    }
    index.views = views(client, &job.remote, &index.columns, index.parent.as_deref());
    // Preserve known view IDs during a temporary discovery outage. Never
    // present stale filtered rows as current or use them for a write.
    if index.views.is_empty()
        && let Some(old) = old
    {
        index.views = old.views.clone();
        for view in &mut index.views {
            view.unavailable = true;
            view.rows = Some(vec![]);
        }
    }
    let link = Link {
        remote: job.remote.clone(),
        bot,
        automatic: job.previous.as_ref().is_none_or(|l| l.automatic),
        auto_configured: true,
        recover_from_notion: false,
        saved_draft: job.previous.as_ref().and_then(|l| l.saved_draft),
        revision: String::new(),
        cover: page.cover.clone(),
        missing: client.missing(),
        children: Vec::new(),
        synced: now(),
        baseline: fingerprint(&page),
        keys: BTreeMap::new(),
        originals: BTreeMap::new(),
        plain_base: BTreeMap::new(),
        head: None,
        order: vec![],
        tables: BTreeMap::new(),
        database: Some(index),
        comments: BTreeMap::new(),
    };
    Ok(Update {
        job,
        page,
        link,
        sent,
    })
}
