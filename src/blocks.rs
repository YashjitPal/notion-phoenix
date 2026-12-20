//! Copy-on-write page bodies. A cold page still serializes as an ordinary
//! block array, including when a different page or window triggers a save.
use crate::{Block, Kind, block::BlockId};
use serde::{Deserialize, Serialize};
use std::{
    io::Write,
    ops::{Deref, DerefMut},
    sync::{Arc, OnceLock},
};

#[derive(Clone, Default)]
pub(crate) struct Blocks {
    data: Arc<Body>,
    // Preserved on eviction, replaced on mutation. Comparing shared workspace
    // snapshots must not fault in the very page that was just evicted.
    version: Arc<()>,
}

#[derive(Default)]
struct Body {
    rows: OnceLock<Vec<Block>>,
    disk: Option<Disk>,
}

struct Disk {
    json: memmap2::Mmap,
    children: Vec<usize>,
    links: Vec<(usize, BlockId)>,
    content: bool,
    cards: Vec<(String, String)>,
}

fn links(b: &Block) -> impl Iterator<Item = usize> + '_ {
    b.target
        .filter(|_| b.kind == Kind::PageLink)
        .into_iter()
        .chain(b.marks.page_links())
        .chain(
            b.table
                .iter()
                .flat_map(|t| t.rows.iter().flatten())
                .flat_map(|cell| cell.marks.page_links()),
        )
}

impl Blocks {
    pub fn has_content(&self) -> bool {
        self.data.disk.as_ref().map_or_else(
            || {
                self.iter().any(|b| {
                    !b.text.trim().is_empty()
                        || b.kind != Kind::Text
                        || b.image.is_some()
                        || b.presentation.is_some()
                        || b.target.is_some()
                })
            },
            |d| d.content,
        )
    }

    pub fn children(&self) -> impl Iterator<Item = usize> + '_ {
        let disk = self.data.disk.as_ref();
        disk.into_iter()
            .flat_map(|d| d.children.iter().copied())
            .chain(
                disk.is_none()
                    .then(|| self.iter())
                    .into_iter()
                    .flatten()
                    .filter(|b| b.kind == Kind::Page)
                    .filter_map(|b| b.target),
            )
    }

    pub fn backlink(&self, id: usize) -> Option<BlockId> {
        if let Some(d) = &self.data.disk {
            return d
                .links
                .iter()
                .find(|(target, _)| *target == id)
                .map(|p| p.1);
        }
        self.iter()
            .find(|b| links(b).any(|t| t == id))
            .map(|b| b.key)
    }

    pub fn child_cards(&self) -> impl Iterator<Item = (&String, &String)> {
        let disk = self.data.disk.as_ref();
        disk.into_iter()
            .flat_map(|d| d.cards.iter().map(|(k, r)| (k, r)))
            .chain(
                disk.is_none()
                    .then(|| self.iter())
                    .into_iter()
                    .flatten()
                    .filter_map(|b| {
                        if let Some(crate::notion::Presentation::Card { kind, remote, .. }) =
                            &b.presentation
                            && matches!(kind.as_str(), "child_page" | "child_database")
                        {
                            return Some((kind, remote));
                        }
                        None
                    }),
            )
    }

    // Read-only cross-workspace scans should not permanently activate tabs.
    pub fn inspect<T>(&self, visit: impl FnOnce(&[Block]) -> T) -> T {
        if let Some(d) = &self.data.disk
            && self.cold()
        {
            return visit(
                &serde_json::from_slice::<Vec<Block>>(&d.json).expect("verified immutable page"),
            );
        }
        visit(self)
    }

    pub fn cold(&self) -> bool {
        self.data.disk.is_some() && self.data.rows.get().is_none()
    }

    pub fn evict(&mut self) -> anyhow::Result<()> {
        if self.cold() {
            return Ok(());
        }
        // Never map workspace.json. It can be replaced or edited externally.
        let mut file = tempfile::tempfile()?;
        let bytes = serde_json::to_vec(&**self)?;
        file.write_all(&bytes)?;
        file.sync_data()?;
        // SAFETY: this private temporary file has no exported path or handle.
        // The sole writer is dropped here and the mapping is read-only.
        let json = unsafe { memmap2::Mmap::map(&file)? };
        drop(file);
        anyhow::ensure!(
            serde_json::from_slice::<Vec<Block>>(&json)? == **self,
            "Page cannot be cached losslessly"
        );
        let disk = Disk {
            json,
            children: self.children().collect(),
            links: self
                .iter()
                .flat_map(|b| links(b).map(move |id| (id, b.key)))
                .collect(),
            content: self.has_content(),
            cards: self
                .child_cards()
                .map(|(k, r)| (k.clone(), r.clone()))
                .collect(),
        };
        self.data = Arc::new(Body {
            disk: Some(disk),
            rows: OnceLock::new(),
        });
        Ok(())
    }
}

impl Deref for Blocks {
    type Target = Vec<Block>;
    fn deref(&self) -> &Self::Target {
        self.data.rows.get_or_init(|| {
            self.data.disk.as_ref().map_or_else(Vec::new, |d| {
                serde_json::from_slice(&d.json).expect("verified immutable page")
            })
        })
    }
}
impl DerefMut for Blocks {
    fn deref_mut(&mut self) -> &mut Self::Target {
        if self.data.disk.is_some() || Arc::get_mut(&mut self.data).is_none() {
            *self = (**self).clone().into();
        } else if Arc::strong_count(&self.version) > 1 {
            self.version = Arc::new(());
        }
        let rows = &mut Arc::get_mut(&mut self.data).unwrap().rows;
        rows.get_or_init(Vec::new);
        rows.get_mut().unwrap()
    }
}
impl PartialEq for Blocks {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.version, &other.version) || **self == **other
    }
}
impl From<Vec<Block>> for Blocks {
    fn from(rows: Vec<Block>) -> Self {
        Self {
            data: Arc::new(Body {
                rows: OnceLock::from(rows),
                disk: None,
            }),
            version: Arc::new(()),
        }
    }
}
impl FromIterator<Block> for Blocks {
    fn from_iter<T: IntoIterator<Item = Block>>(rows: T) -> Self {
        Vec::from_iter(rows).into()
    }
}
impl<'a> IntoIterator for &'a Blocks {
    type Item = &'a Block;
    type IntoIter = std::slice::Iter<'a, Block>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl<'a> IntoIterator for &'a mut Blocks {
    type Item = &'a mut Block;
    type IntoIter = std::slice::IterMut<'a, Block>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}
impl Serialize for Blocks {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        if let Some(d) = &self.data.disk {
            let raw: &serde_json::value::RawValue =
                serde_json::from_slice(&d.json).map_err(serde::ser::Error::custom)?;
            return raw.serialize(s);
        }
        (**self).serialize(s)
    }
}
impl<'de> Deserialize<'de> for Blocks {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Vec::<Block>::deserialize(d).map(Into::into)
    }
}

#[test]
fn offloaded_pages_survive_search_save_and_concurrent_edits() -> anyhow::Result<()> {
    let mut ws = crate::Workspace::sample();
    let mut rows = vec![
        Block {
            text: "offline test α".into(),
            ..Default::default()
        },
        Block {
            kind: Kind::PageLink,
            target: Some(1),
            ..Default::default()
        },
    ];
    let key = rows[1].key;
    rows[0]
        .marks
        .apply(0..7, |m| m.link = Some("nori://local/page/2".into()));
    ws.pages[0].blocks = rows.into();
    let original = ws.pages[0].clone();
    ws.pages[0].blocks.evict()?;
    let b = &ws.pages[0].blocks;
    assert!(*b == original.blocks && b.has_content());
    assert_eq!(b.backlink(1), Some(key));
    assert!(b.backlink(2).is_some());
    assert!(ws.search("test α").contains(&0));
    let bytes = serde_json::to_vec_pretty(&ws)?;
    assert!(ws.pages[0].blocks.cold());
    let saved: crate::Workspace = serde_json::from_slice(&bytes)?;
    assert!(saved.pages[0] == original);
    let mut copy = ws.clone();
    copy.pages[0].blocks[0].text.push('!');
    assert!(copy.pages[0] != original);
    assert!(ws.pages[0] == original);
    assert!(ws.pages[0].blocks[0].text == "offline test α");
    Ok(())
}
