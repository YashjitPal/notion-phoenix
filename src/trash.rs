//! Local Trash keeps IDs stable. Opening an item never changes its live state.
use super::*;
use crate::reference::*;
use std::collections::HashSet;

#[derive(Default)]
pub(crate) struct Trash {
    pub from_footer: bool,
    pub trigger: ScrollHandle,
    pub link: ScrollHandle,
    pub panel: ScrollHandle,
    pub rows: ScrollHandle,
    pub first_restore: ScrollHandle,
    pub first_delete: ScrollHandle,
    pub preview_scroll: ScrollHandle,
    pub document: Page,
    pub grids: crate::table::Tables,
    pub header: crate::ui::Header,
    pub preview: Option<usize>,
    pub confirm: Option<usize>,
    pub cursor: Option<usize>,
    pub limit: usize,
}

impl Trash {
    pub fn reset_list(&mut self) {
        self.cursor = None;
        self.limit = TRASH_LIMIT as usize;
        self.rows.set_offset(Point::default());
    }
}

impl Workspace {
    pub fn in_trash(&self, id: usize) -> bool {
        self.pages.get(id).is_some_and(|p| p.trashed && !p.purged)
    }
    // A separate deletion detaches the page, so a regular ancestors() walk
    // would lose the location at which the user put the page in Trash.
    pub fn trash_path(&self, id: usize) -> Vec<usize> {
        let Some((parent, _, _)) = self.pages[id].trash_parent else {
            return Vec::new();
        };
        if !self.pages.get(parent).is_some_and(|p| !p.purged) {
            return Vec::new();
        }
        let mut path = self.ancestors(parent);
        path.push(parent);
        path
    }
    pub fn deleted_pages(&self, query: &str, parents: &[usize]) -> Vec<usize> {
        let query = query.trim().to_lowercase();
        let children: HashSet<_> = self
            .pages
            .iter()
            .filter(|p| p.trashed)
            .flat_map(Page::children)
            .collect();
        let mut candidates: Vec<_> = self
            .pages
            .iter()
            .enumerate()
            .filter_map(|(id, page)| {
                if !self.in_trash(id) || children.contains(&id) {
                    return None;
                }
                if !parents.is_empty() && !self.trash_path(id).iter().any(|a| parents.contains(a)) {
                    return None;
                }
                let title = page.name().to_lowercase();
                let offset = title.find(&query)?;
                let rank = if query.is_empty() || title == query {
                    0
                } else if offset == 0 {
                    1
                } else {
                    2
                };
                Some((
                    rank,
                    std::cmp::Reverse(page.edited.or(page.created)),
                    std::cmp::Reverse(id),
                ))
            })
            .collect();
        candidates.sort_unstable();
        candidates
            .into_iter()
            .map(|(_, _, std::cmp::Reverse(id))| id)
            .collect()
    }
    fn purge(&mut self, id: usize) -> bool {
        if !self.in_trash(id) || self.parent_of(id).is_some() {
            return false;
        }
        let removed: HashSet<_> = self.subtree(id).into_iter().collect();
        if removed.iter().any(|&n| !self.in_trash(n)) {
            return false;
        }
        self.threads
            .retain(|_, thread| !removed.contains(&thread.home));
        for &i in &removed {
            self.notion.remove(&i);
            self.pages[i] = Page {
                purged: true,
                trashed: true,
                title: TRASH_DELETED.into(),
                blocks: vec![Block::default()].into(),
                ..Default::default()
            };
        }
        for p in &mut self.pages {
            if p.trash_parent
                .is_some_and(|(parent, _, _)| removed.contains(&parent))
            {
                p.trash_parent = None;
            }
        }
        true
    }
}

impl Nori {
    pub(crate) fn trash_preview(&self) -> Option<usize> {
        self.trash
            .preview
            .filter(|&id| self.popup == Some(Popup::Trash) && self.workspace.in_trash(id))
    }
    pub(crate) fn open_trash(&mut self, query: String, w: &mut Window, cx: &mut Context<Self>) {
        self.show(Popup::Trash, w, cx);
        self.trash = Trash {
            trigger: self.trash.trigger.clone(),
            link: self.trash.link.clone(),
            ..Default::default()
        };
        self.trash.reset_list();
        self.search = Default::default();
        self.search.filters.me = true;
        self.query.update(cx, |f, cx| {
            f.placeholder(TRASH_HINT);
            let len = query.len();
            f.set(query, w, cx);
            f.focus_at(len, w, cx);
        });
        cx.notify()
    }
    pub(crate) fn sync_trash(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self
            .trash
            .preview
            .is_some_and(|i| !self.workspace.in_trash(i))
            || self
                .trash
                .confirm
                .is_some_and(|i| !self.workspace.in_trash(i))
        {
            self.trash.preview = None;
            self.trash.confirm = None;
            self.trash.reset_list();
            self.close_filter(w, cx);
        }
        self.search
            .filters
            .parents
            .retain(|&p| self.workspace.live(p));
    }
    pub(crate) fn trash_ids(&self, cx: &App) -> Vec<usize> {
        self.workspace
            .deleted_pages(&self.query.read(cx).content, &self.search.filters.parents)
    }
    pub(crate) fn trash_back(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.trash.confirm.take().is_some() {
            if self.trash.preview.is_none() {
                self.close_filter(w, cx)
            }
        } else if self.trash.preview.take().is_some() || self.search.menu.is_some() {
            self.close_filter(w, cx)
        } else {
            self.popup = None;
            self.focus.focus(w, cx);
        }
        cx.notify();
    }
    pub(crate) fn trash_view(&mut self, id: usize, w: &mut Window, cx: &mut Context<Self>) {
        if self.workspace.in_trash(id) {
            let mut snapshot = self.workspace.pages[id].clone();
            snapshot.locked = true;
            snapshot.hide_discussions = true;
            snapshot.toc = Some(false);
            self.trash.grids = crate::table::Tables::new(&snapshot, w, cx);
            self.trash.document = snapshot;
            self.trash.preview = Some(id);
            self.trash.preview_scroll = ScrollHandle::new();
            self.search.menu = None;
            self.focus.focus(w, cx);
            cx.notify();
        }
    }
    pub(crate) fn trash_confirm(&mut self, id: usize, w: &mut Window, cx: &mut Context<Self>) {
        if self.workspace.in_trash(id) && self.workspace.parent_of(id).is_none() {
            self.trash.confirm = Some(id);
            self.search.menu = None;
            self.focus.focus(w, cx);
            cx.notify()
        }
    }
    pub(crate) fn trash_accept(&mut self, id: usize, w: &mut Window, cx: &mut Context<Self>) {
        if self.popup != Some(Popup::Trash) || self.trash.confirm != Some(id) {
            return;
        }
        self.trash.confirm = None;
        self.trash.preview = None;
        if self.workspace.purge(id) {
            self.editor_state
                .history
                .retain(|&id, _| !self.workspace.pages[id].purged);
            self.save(cx);
        }
        self.trash.reset_list();
        self.close_filter(w, cx);
    }
    pub(crate) fn trash_restore(&mut self, id: usize, w: &mut Window, cx: &mut Context<Self>) {
        if self.popup != Some(Popup::Trash) || !self.workspace.in_trash(id) {
            return;
        }
        self.workspace.restore(id);
        if self.trash.preview.take().is_some() {
            self.open(id, false, w, cx);
            return;
        }
        self.rebuild(w, cx);
        self.trash.cursor = None;
        self.close_filter(w, cx);
        self.save(cx);
    }
    pub(crate) fn trash_input(&mut self, event: &Edit, w: &mut Window, cx: &mut Context<Self>) {
        if self.trash.confirm.is_some() || self.trash.preview.is_some() {
            return;
        }
        if self.search.menu.is_some() {
            self.filter_edit(event, w, cx);
            return;
        }
        match event {
            Edit::Change => self.trash.reset_list(),
            Edit::Step(d) => {
                let count = self.trash_ids(cx).len();
                if count > 0 {
                    let next = self
                        .trash
                        .cursor
                        .map_or(if *d < 0 { count - 1 } else { 0 }, |i| {
                            i.saturating_add_signed(*d).min(count - 1)
                        });
                    self.trash.cursor = Some(next);
                    self.trash.limit = self.trash.limit.max(next + 1);
                    self.trash.rows.scroll_to_item(next)
                }
            }
            Edit::Submit => {
                if let Some(i) = self.trash.cursor
                    && let Some(&id) = self.trash_ids(cx).get(i)
                {
                    self.trash_view(id, w, cx)
                }
            }
            _ => {}
        }
        cx.notify()
    }
    pub(crate) fn trash_key(&mut self, key: &str, w: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.popup != Some(Popup::Trash) {
            return false;
        }
        if key == "escape" {
            self.trash_back(w, cx)
        }
        // Do not pass shortcuts through to the live editor behind the dialog.
        self.trash.confirm.is_some() || self.trash.preview.is_some() || key == "escape"
    }
}

#[cfg(test)]
mod tests {
    use super::{Block, Kind, TRASH_DELETED, Workspace};
    use crate::discussion::Thread;
    #[test]
    fn deleted_titles_keep_location_and_restore_the_tree() {
        let mut w = Workspace::sample();
        let parent = w.add_child(0, None, "Projects".into());
        let a = w.add_child(parent, None, "Garden".into());
        let b = w.add_child(a, None, "Garden child".into());
        let c = w.add_child(0, None, "My Garden".into());
        w.pages[c].blocks[0].text = "zzbody".into();
        w.trash(a);
        w.trash(c);
        w.pages[a].edited = Some(2);
        w.pages[c].edited = Some(3);
        assert_eq!(w.deleted_pages("", &[]), [c, a]);
        assert_eq!(w.deleted_pages(" gArDen ", &[]), [a, c]);
        assert_eq!(w.deleted_pages("garden", &[parent]), [a]);
        assert!(w.deleted_pages("zzbody", &[]).is_empty());
        assert_eq!(w.trash_path(a), [0, parent]);
        assert!(w.in_trash(b));
        assert!(!w.purge(b));
        w.restore(a);
        assert!(w.live(b));
        assert_eq!(w.parent_of(b), Some(a));
        assert_eq!(w.parent_of(a), Some(parent));
        assert!(w.valid_structure());
    }
    #[test]
    fn purge_keeps_link_slots_and_removes_subtree_data() {
        let mut w = Workspace::sample();
        let parent = w.add_child(0, None, "erase-me-1".into());
        let child = w.add_child(parent, None, "erase-me-2".into());
        let independent = w.add_child(parent, None, "Still in Trash".into());
        let intact = w.add_child(0, None, "Keep".into());
        w.pages[intact].blocks.push(Block {
            kind: Kind::PageLink,
            target: Some(child),
            ..Default::default()
        });
        w.threads.insert(
            21,
            Thread {
                home: child,
                posts: vec![],
                resolved: false,
            },
        );
        assert!(!w.purge(parent));
        w.trash(independent);
        w.trash(parent);
        assert!(w.purge(parent));
        assert!(!w.threads.contains_key(&21));
        assert!(!w.purge(parent));
        w.restore(child);
        assert!(!w.live(child));
        assert_eq!(w.deleted_pages("", &[]), [independent]);
        let inserted = w.add_child(0, None, "Next".into());
        assert!(inserted > intact);
        assert_eq!(w.pages[child].name(), TRASH_DELETED);
        assert!(w.trash_path(independent).is_empty());
        w.restore(independent);
        assert!(w.live(independent) && w.live(intact) && w.valid_structure());
        let json = serde_json::to_string(&w).unwrap();
        assert!(!json.contains("erase-me"));
        let read: Workspace = serde_json::from_str(&json).unwrap();
        assert!(read.valid_structure() && read.pages[child].purged);
    }
}
