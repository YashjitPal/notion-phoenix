//! Disposable cache. Missing, busy or corrupt entries fall back to a fresh pull.
//! Never store HTTP responses, access tokens, file URLs or request headers.
use super::*;
use rusqlite::{Connection, params};

pub fn open(file: &Path) -> Result<Connection> {
    let db = Connection::open(file.with_extension("notion.sqlite3"))?;
    db.execute_batch(
        "PRAGMA journal_mode=WAL;
        PRAGMA cache_size=-16384;
        CREATE TABLE IF NOT EXISTS snapshots(
            page TEXT PRIMARY KEY, revision TEXT NOT NULL,
            fetched INTEGER NOT NULL, payload BLOB NOT NULL
        );
        CREATE TABLE IF NOT EXISTS appended(
            source TEXT NOT NULL, remote TEXT NOT NULL, receipt BLOB NOT NULL,
            recorded INTEGER NOT NULL, PRIMARY KEY(source,remote)
        );",
    )?;
    db.execute(
        "DELETE FROM snapshots WHERE fetched < ?1",
        [now().saturating_sub(86400)],
    )?;
    db.execute(
        "DELETE FROM appended WHERE recorded < ?1",
        [now().saturating_sub(86400 * 7)],
    )?;
    Ok(db)
}
pub(super) fn read(db: &Connection, id: &str, rev: &str) -> Option<Snapshot> {
    let bytes:Vec<u8>=db.query_row(
        "SELECT payload FROM snapshots WHERE page=?1 AND revision=?2 AND fetched BETWEEN ?3 AND ?4",
        params![id,rev,now().saturating_sub(5),now()],|r|r.get(0)).ok()?;
    let data: Snapshot = serde_json::from_slice(&bytes).ok()?;
    if data.rows.is_empty()
        || data.rows.iter().any(|r| {
            !r.block.marks.valid_for(&r.block.text)
                || match &r.block.table {
                    Some(t) => !t.valid() || r.block.kind != Kind::Table,
                    None => r.block.kind == Kind::Table,
                }
        })
    {
        return None;
    }
    Some(data)
}
pub(super) fn write(db: &Connection, id: &str, rev: &str, snapshot: &Snapshot) -> Result<()> {
    db.execute(
        "INSERT OR REPLACE INTO snapshots VALUES (?1,?2,?3,?4)",
        params![id, rev, now(), serde_json::to_vec(snapshot)?],
    )?;
    Ok(())
}

// Confirmed append results survive a failed final pull, a process restart or
// a second edit before the next sync. An unknown remote ID is never inferred
// by comparing text, since collaborators can type identical content.
#[derive(Serialize, Deserialize)]
pub(super) struct Receipt {
    pub remote: String,
    pub key: BlockId,
    pub original: String,
}

pub(super) fn record(db: &Connection, source: &str, batch: &[Receipt]) -> Result<()> {
    let tx = db.unchecked_transaction()?;
    for receipt in batch {
        tx.execute(
            "INSERT INTO appended VALUES (?1,?2,?3,?4)",
            params![source, receipt.remote, serde_json::to_vec(receipt)?, now()],
        )?;
    }
    tx.commit()?;
    Ok(())
}

pub(super) fn receipts(db: &Connection, source: &str) -> Result<Vec<Receipt>> {
    let mut q = db.prepare("SELECT receipt FROM appended WHERE source=?1")?;
    let mut rows = q.query([source])?;
    let mut items = vec![];
    while let Some(row) = rows.next()? {
        items.push(serde_json::from_slice(&row.get::<_, Vec<u8>>(0)?)?);
    }
    Ok(items)
}

#[test]
fn bounded_indexed_snapshot_cache() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let db = open(&dir.path().join("workspace.json"))?;
    assert_eq!(
        db.query_row("PRAGMA journal_mode", [], |r| r.get::<_, String>(0))?,
        "wal"
    );
    assert_eq!(
        db.query_row("PRAGMA cache_size", [], |r| r.get::<_, i64>(0))?,
        -16384
    );
    for query in [
        "SELECT payload FROM snapshots WHERE page=?1 AND revision=?2",
        "SELECT receipt FROM appended WHERE source=?1 AND remote=?2",
    ] {
        let plan: String =
            db.query_row(&format!("EXPLAIN QUERY PLAN {query}"), ["a", "b"], |r| {
                r.get(3)
            })?;
        assert!(plan.contains("SEARCH") && plan.contains("INDEX"), "{plan}");
    }
    Ok(())
}
