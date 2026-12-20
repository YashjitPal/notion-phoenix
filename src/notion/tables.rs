//! Simple tables use the block API. Row IDs are kept outside the editable
//! cells so moving a row cannot accidentally overwrite a different record.
use super::*;
use crate::{rich_text::Marks, table::Table};
use serde_json::json;

#[derive(Serialize, Deserialize)]
pub(super) struct RowInfo {
    id: String,
    version: String,
    safe: bool,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct Index {
    rows: Vec<(String, BlockId, String)>,
    columns: Vec<BlockId>,
    header: String,
    spans: String,
}

pub(super) fn inspect(rows: Option<&[Value]>, seen: &mut HashSet<String>) -> Result<Vec<RowInfo>> {
    let mut result = Vec::new();
    for row in rows.unwrap_or_default() {
        let id = api::id(row["id"].as_str().unwrap_or_default())?;
        ensure!(
            row["type"] == "table_row"
                && row["in_trash"] != true
                && seen.insert(id.clone())
                && seen.len() <= 10000,
            "Invalid or excessive table rows."
        );
        let mut safe = true;
        for cell in row["table_row"]["cells"]
            .as_array()
            .context("Incomplete table row.")?
        {
            safe &= blocks::rich(cell)?.2;
        }
        result.push(RowInfo {
            id,
            version: hash(&row["table_row"]),
            safe,
        });
    }
    Ok(result)
}

pub(super) fn bind(row: &mut Row, index: Option<&Index>) {
    let Some(t) = &mut row.block.table else {
        return;
    };
    if t.rows.len() != row.cells.len() {
        return;
    }
    let keys: HashMap<_, _> = index
        .into_iter()
        .flat_map(|i| &i.rows)
        .map(|(id, key, _)| (id, *key))
        .collect();
    t.row_keys = row
        .cells
        .iter()
        .map(|r| keys.get(&r.id).copied().unwrap_or_default())
        .collect();
    t.column_keys = index
        .filter(|i| i.columns.len() == t.widths.len())
        .map(|i| i.columns.clone())
        .unwrap_or_else(|| (0..t.widths.len()).map(|_| BlockId::default()).collect());
}

pub(super) fn index(row: &Row) -> Option<(String, Index)> {
    let t = row.block.table.as_ref()?;
    Some((
        row.remote.clone(),
        Index {
            rows: row
                .cells
                .iter()
                .zip(&t.row_keys)
                .zip(&t.rows)
                .map(|((r, key), cells)| (r.id.clone(), *key, hash(cells)))
                .collect(),
            columns: t.column_keys.clone(),
            header: hash((t.header_row, t.header_column)),
            spans: hash(&t.spans),
        },
    ))
}

pub(super) fn restore(
    t: &mut Table,
    old: &Table,
    mut restore: impl FnMut(&Marks, &mut Marks, usize),
) {
    if t.widths.len() == old.widths.len()
        && (old.column_keys.is_empty() || old.column_keys == t.column_keys)
    {
        t.widths.clone_from(&old.widths);
    }
    let keys: HashMap<_, _> = old.row_keys.iter().zip(&old.rows).collect();
    for (i, row) in t.rows.iter_mut().enumerate() {
        let Some(prior) = t
            .row_keys
            .get(i)
            .and_then(|k| keys.get(k).copied())
            .or_else(|| old.row_keys.is_empty().then(|| old.rows.get(i)).flatten())
        else {
            continue;
        };
        for (c, p) in row.iter_mut().zip(prior) {
            if c.text == p.text {
                restore(&p.marks, &mut c.marks, c.text.len());
            }
        }
    }
}

pub(super) fn plan(
    row: &Row,
    local: &Block,
    old: &Link,
    changes: &mut Vec<publish::Edit>,
) -> Result<Block> {
    let index = old
        .tables
        .get(&row.remote)
        .context("Pull this table before sending edits.")?;
    let local_table = local
        .table
        .as_ref()
        .context("Changing the type of a table is unsupported.")?;
    let remote = row
        .block
        .table
        .as_ref()
        .context("The linked table changed.")?;
    ensure!(
        local_table.valid()
            && local_table.column_keys == index.columns
            && remote.column_keys == index.columns
            && local_table.row_keys == remote.row_keys
            && index.rows.len() == remote.rows.len()
            && index
                .rows
                .iter()
                .map(|(_, key, _)| key)
                .eq(local_table.row_keys.iter())
            && row.cells.len() == index.rows.len()
            && index.spans == hash(&remote.spans)
            && remote.spans == local_table.spans,
        "Table rows, columns or merged cells changed. Keep a local copy before refreshing."
    );
    let mut merged = canonical(local);
    let mut check = merged.clone();
    check.table = canonical(&row.block).table;
    ensure!(
        check == canonical(&row.block),
        "Unsupported table block change."
    );
    let result = merged.table.as_mut().unwrap();
    let headers = |t: &Table| (t.header_row, t.header_column);
    if headers(result) != headers(remote) {
        if hash(headers(result)) == index.header {
            (result.header_row, result.header_column) = headers(remote);
        } else {
            ensure!(
                hash(headers(remote)) == index.header,
                "The table headers changed in both copies."
            );
            changes.push(publish::Edit::block(
                row,
                json!({"table":{
                    "has_column_header":result.header_row, "has_row_header":result.header_column
                }}),
            ));
        }
    }
    for (i, (id, _, prior)) in index.rows.iter().enumerate() {
        let cells = &mut result.rows[i];
        if cells == &remote.rows[i] {
            continue;
        }
        if hash(&*cells) == *prior {
            cells.clone_from(&remote.rows[i]);
            continue;
        }
        let info = &row.cells[i];
        ensure!(
            info.id == *id && hash(&remote.rows[i]) == *prior,
            "Table row {} changed in both copies.",
            i + 1
        );
        ensure!(
            info.safe,
            "Table row {} contains unsupported Notion content.",
            i + 1
        );
        changes.push(publish::Edit {
            id: id.clone(),
            kind: "table_row".to_string(),
            version: info.version.clone(),
            body: blocks::table_row(cells)?,
        });
    }
    Ok(merged)
}
