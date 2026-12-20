//! Text anchors live on the same UTF-8 runs as formatting. Only the thread
//! key travels with a split, join, move or undo. Replies have their own lifetime.
use super::*;
use crate::{
    reference::*,
    table::{Cell, Coord},
};
use std::{
    collections::{BTreeSet, HashMap},
    ops::Range,
    rc::Rc,
};

#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Post {
    pub body: String,
    pub created: u64,
    pub edited: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub reaction: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub suggestion: bool,
}

#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Thread {
    pub home: usize,
    pub posts: Vec<Post>,
    pub resolved: bool,
}
impl Thread {
    pub fn open(&self) -> bool {
        !self.resolved && !self.posts.is_empty()
    }
}

#[derive(Clone, Default)]
pub struct Highlights {
    pub open: Rc<BTreeSet<u64>>,
    pub active: Option<u64>,
}
impl Highlights {
    pub fn tint(&self, ids: &[u64]) -> Option<usize> {
        let mut count = 0;
        let mut active = false;
        for &id in ids {
            if self.open.contains(&id) {
                count += 1;
                active |= self.active == Some(id);
            }
        }
        (count > 0).then_some(2 * usize::from(count > 1) + usize::from(active))
    }
}
impl Cell {
    pub fn duplicate(&self) -> Self {
        Self {
            marks: self.marks.clone().without_threads(),
            ..self.clone()
        }
    }
}
impl Block {
    pub fn thread_ids(&self) -> impl Iterator<Item = u64> + '_ {
        self.threads
            .iter()
            .copied()
            .chain(self.marks.threads())
            .chain(
                self.table
                    .iter()
                    .flat_map(|t| t.rows.iter().flatten())
                    .flat_map(|cell| cell.marks.threads()),
            )
    }
    pub fn detach_threads(&mut self) {
        self.threads.clear();
        self.marks = std::mem::take(&mut self.marks).without_threads();
        if let Some(t) = &mut self.table {
            for cell in t.rows.iter_mut().flatten() {
                cell.marks = std::mem::take(&mut cell.marks).without_threads();
            }
        }
    }
}

#[derive(Clone)]
struct Anchor {
    block: usize,
    cell: Option<Coord>,
    range: Range<usize>,
}
impl Anchor {
    fn attach(&self, page: &mut Page, id: u64) {
        let b = &mut page.blocks[self.block];
        if self.range.is_empty() {
            b.threads.push(id);
            return;
        }
        let marks = match self.cell {
            Some(at) => &mut b.table.as_mut().unwrap().rows[at.row][at.col].marks,
            None => &mut b.marks,
        };
        marks.apply(self.range.clone(), |s| s.threads.push(id));
    }
}

#[derive(Default, Clone, Copy, PartialEq)]
pub enum Prompt {
    #[default]
    None,
    Actions(usize),
    Delete(usize),
    Discard,
}

#[derive(Default)]
pub struct Discussion {
    pub id: Option<u64>,
    pub block: Option<usize>,
    pub hovered: Option<u64>,
    pub shifts: HashMap<u64, Tween>,
    pub active_shift: f32,
    pub origin: Point<Pixels>,
    pub prompt: Prompt,
    pub edit: Option<usize>,
    pub scroll: ScrollHandle,
    pub accept: ScrollHandle,
    pub reject: ScrollHandle,
    pub panel: ScrollHandle,
    pub cards: HashMap<u64, ScrollHandle>,
    pub highlights: Highlights,
    page: usize,
    targets: Vec<Anchor>,
    selection: Option<(usize, Option<crate::selection::Selection>)>,
    previous: String,
}
impl Discussion {
    pub fn margin(page: &Page, width: f32) -> bool {
        width >= DISCUSSION_BREAKPOINT && !page.minimal_comments
    }
}

impl Nori {
    pub(crate) fn refresh_threads(&mut self, cx: &mut Context<Self>) {
        self.discussion.highlights.open = Rc::new(
            self.workspace
                .threads
                .iter()
                .filter_map(|(&id, t)| t.open().then_some(id))
                .collect(),
        );
        self.discussion
            .cards
            .retain(|id, _| self.discussion.highlights.open.contains(id));
        self.discussion
            .shifts
            .retain(|id, _| self.discussion.highlights.open.contains(id));
        self.paint_threads(cx);
    }
    pub(crate) fn paint_threads(&mut self, cx: &mut Context<Self>) {
        let highlights = &mut self.discussion.highlights;
        highlights.active = if self.popup == Some(Popup::Thread) {
            self.discussion.id
        } else {
            self.discussion.hovered
        };
        for field in self.fields.iter().chain(
            self.tables
                .grids
                .values()
                .flat_map(|g| g.fields.iter().flatten()),
        ) {
            if field.read(cx).marks.threads().next().is_some() {
                field.update(cx, |q, cx| {
                    q.highlights = highlights.clone();
                    cx.notify()
                });
            }
        }
        cx.notify()
    }
    pub(crate) fn thread_locations(&self) -> Vec<(u64, Option<usize>)> {
        let mut seen = BTreeSet::new();
        let mut entries = Vec::new();
        for (i, b) in self.page().blocks.iter().enumerate() {
            for id in b.thread_ids() {
                if seen.insert(id)
                    && self
                        .workspace
                        .threads
                        .get(&id)
                        .is_some_and(|t| !t.posts.is_empty())
                {
                    entries.push((id, Some(i)));
                }
            }
        }
        // An annotation can disappear with the final selected character or
        // reappear on undo. A move to another page is not a deletion.
        for (&id, t) in &self.workspace.threads {
            if t.home == self.id()
                && !t.posts.is_empty()
                && !t.posts[0].suggestion
                && !seen.contains(&id)
                && !self
                    .workspace
                    .pages
                    .iter()
                    .flat_map(|p| &p.blocks)
                    .flat_map(Block::thread_ids)
                    .any(|v| v == id)
            {
                entries.push((id, None));
            }
        }
        entries
    }
    fn composer(&mut self, text: String, w: &mut Window, cx: &mut Context<Self>) {
        let hint = if self.discussion.id.is_some() {
            THREAD_REPLY
        } else {
            THREAD_COMMENT
        };
        self.discussion.previous = text.clone();
        self.discussion.prompt = Prompt::None;
        self.comment.update(cx, |q, cx| {
            q.placeholder(hint);
            let end = text.len();
            q.set(text, w, cx);
            q.focus_at(end, w, cx)
        });
        cx.notify();
    }
    pub(crate) fn start_thread(
        &mut self,
        field: usize,
        whole: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if field == 0 || field > self.page().blocks.len() {
            self.show(Popup::Comments, w, cx);
            return;
        }
        let q = self.format_field(field).read(cx);
        let targets = if !whole && let Some(range) = self.editor_state.multi {
            range
                .spans(self.page())
                .into_iter()
                .filter(|(_, r)| !r.is_empty())
                .map(|(i, range)| Anchor {
                    block: i - 1,
                    range,
                    cell: None,
                })
                .collect::<Vec<_>>()
        } else {
            vec![Anchor {
                block: field - 1,
                range: if whole {
                    0..0
                } else {
                    q.selected_range.clone()
                },
                cell: self.tables.rich.filter(|at| at.block + 1 == field),
            }]
        };
        let Some(first) = targets.first() else {
            return;
        };
        self.discussion.origin = if whole {
            w.mouse_position()
        } else {
            q.comment_origin().unwrap_or(w.mouse_position())
        };
        self.discussion.block = Some(first.block);
        self.discussion.id = None;
        self.discussion.hovered = None;
        self.discussion.selection = (!whole).then_some((field, self.editor_state.multi));
        self.discussion.targets = targets;
        self.discussion.page = self.id();
        self.discussion.edit = None;
        self.show(Popup::Thread, w, cx);
        self.composer(String::new(), w, cx);
        // Preserve selection paint until the user posts or dismisses the draft.
        for target in &self.discussion.targets {
            if !target.range.is_empty() {
                self.format_field(target.block + 1).update(cx, |q, cx| {
                    q.extended = Some(target.range.clone());
                    cx.notify()
                });
            }
        }
    }
    pub(crate) fn open_thread(
        &mut self,
        id: u64,
        block: Option<usize>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self
            .workspace
            .threads
            .get(&id)
            .is_none_or(|t| t.posts.is_empty())
        {
            return;
        }
        self.discussion.origin = w.mouse_position();
        self.discussion.page = self.id();
        self.discussion.id = Some(id);
        self.discussion.block = block;
        self.discussion.targets.clear();
        self.discussion.selection = None;
        self.discussion.edit = None;
        self.discussion.scroll = ScrollHandle::new();
        self.discussion.hovered = None;
        self.show(Popup::Thread, w, cx);
        self.composer(String::new(), w, cx);
        self.paint_threads(cx);
    }
    pub(crate) fn edit_post(&mut self, index: usize, w: &mut Window, cx: &mut Context<Self>) {
        if !self.comment.read(cx).content.is_empty() {
            return;
        }
        if let Some(post) = self
            .discussion
            .id
            .and_then(|id| self.workspace.threads.get(&id))
            .and_then(|t| t.posts.get(index))
        {
            self.discussion.edit = Some(index);
            self.composer(post.body.clone(), w, cx);
        }
    }
    pub(crate) fn submit_thread(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.discussion.page != self.id() || self.discussion.prompt != Prompt::None {
            return;
        }
        let body = self.comment.read(cx).content.trim().to_string();
        if body.is_empty() {
            return;
        }
        let created = workspace::now();
        let post = Post {
            body,
            created,
            edited: false,
            reaction: self.popup == Some(Popup::Reaction),
            suggestion: false,
        };
        if let Some(id) = self.discussion.id {
            let Some(t) = self.workspace.threads.get_mut(&id).filter(|t| t.open()) else {
                return;
            };
            if let Some(index) = self.discussion.edit.take() {
                let Some(old) = t.posts.get_mut(index) else {
                    return;
                };
                if old.body != self.discussion.previous {
                    return;
                }
                old.body = post.body;
                old.edited = true;
            } else {
                t.posts.push(post);
            }
            self.discussion.scroll.scroll_to_item(t.posts.len() - 1);
            self.save(cx);
            self.composer(String::new(), w, cx);
        } else if !self.discussion.targets.is_empty() {
            // Never recycle deleted keys. Old revisions may still reference them.
            let Some(id) = self
                .workspace
                .threads
                .keys()
                .next_back()
                .copied()
                .unwrap_or_default()
                .checked_add(1)
            else {
                return;
            };
            let home = self.id();
            for target in std::mem::take(&mut self.discussion.targets) {
                target.attach(self.page_mut(), id);
            }
            self.workspace.threads.insert(
                id,
                Thread {
                    home,
                    posts: vec![post],
                    resolved: false,
                },
            );
            self.popup = None;
            self.focus.focus(w, cx);
            self.save(cx);
            self.rebuild(w, cx);
        }
    }
    pub(crate) fn resolve_thread(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.discussion.page != self.id() || !self.comment.read(cx).content.is_empty() {
            return;
        }
        if let Some(t) = self
            .discussion
            .id
            .and_then(|id| self.workspace.threads.get_mut(&id))
        {
            t.resolved = !t.resolved;
            self.save(cx);
            self.close_thread(w, cx);
            self.refresh_threads(cx);
        }
    }
    pub(crate) fn delete_post(&mut self, index: usize, w: &mut Window, cx: &mut Context<Self>) {
        if self.discussion.page != self.id() || self.discussion.prompt != Prompt::Delete(index) {
            return;
        }
        if let Some(t) = self
            .discussion
            .id
            .and_then(|id| self.workspace.threads.get_mut(&id))
            && index < t.posts.len()
        {
            t.posts.remove(index);
            let empty = t.posts.is_empty();
            self.discussion.prompt = Prompt::None;
            self.save(cx);
            if empty {
                self.close_thread(w, cx);
                self.refresh_threads(cx);
            } else {
                self.composer(String::new(), w, cx);
            }
        }
    }
    pub(crate) fn close_thread(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.discussion.prompt != Prompt::None {
            self.discussion.prompt = Prompt::None;
            self.comment.read(cx).focus_handle(cx).focus(w, cx);
        } else if self.popup == Some(Popup::Thread)
            && self.comment.read(cx).content.as_ref() != self.discussion.previous
        {
            self.discussion.prompt = Prompt::Discard;
            self.focus.focus(w, cx);
        } else {
            self.discard_thread(w, cx);
        }
        cx.notify()
    }
    pub(crate) fn discard_thread(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.discussion.edit.take().is_some() && self.popup == Some(Popup::Thread) {
            self.composer(String::new(), w, cx);
            return;
        }
        self.discussion.prompt = Prompt::None;
        self.discussion.hovered = None;
        self.popup = None;
        self.focus.focus(w, cx);
        for target in std::mem::take(&mut self.discussion.targets) {
            if target.block < self.page().blocks.len() {
                self.format_field(target.block + 1).update(cx, |q, cx| {
                    q.extended = None;
                    cx.notify()
                });
            }
        }
        if let Some((field, multi)) = self.discussion.selection.take()
            && self.discussion.page == self.id()
            && field < self.fields.len()
        {
            self.format_field(field)
                .read(cx)
                .focus_handle(cx)
                .focus(w, cx);
            if let Some(range) = multi {
                self.set_selection(range, w, cx);
            } else {
                self.selection_changed(field, w, cx);
            }
        }
        self.paint_threads(cx);
    }
    pub(crate) fn discussion_key(
        &mut self,
        e: &KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let k = e.keystroke.key.as_str();
        let m = e.keystroke.modifiers;
        if matches!(self.popup, Some(Popup::Thread | Popup::ThreadList)) {
            if k == "escape" {
                self.close_thread(w, cx);
                return true;
            }
            return false;
        }
        if k == "m"
            && m.control
            && m.shift
            && !m.alt
            && self.popup.is_none()
            && self.presentation.is_none()
        {
            let cell = self.focused_cell(w, cx);
            if cell.is_some() {
                self.tables.rich = cell;
            }
            let field = cell
                .map(|at| at.block + 1)
                .or_else(|| self.focused_field(w, cx))
                .unwrap_or(0);
            self.start_thread(field, false, w, cx);
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Anchor, BTreeSet, Block, Coord, Discussion, Highlights, Kind, Page, Rc, TABLE_DUP,
        Workspace,
    };
    use crate::rich_text::{Format, Marks};
    #[test]
    fn overlapping_ranges_survive_splits_but_do_not_leak_to_copies() {
        let mut page = Page {
            blocks: vec![Block {
                text: "ab☀cd".into(),
                ..Default::default()
            }]
            .into(),
            ..Default::default()
        };
        Anchor {
            block: 0,
            range: 0..5,
            cell: None,
        }
        .attach(&mut page, 1);
        Anchor {
            block: 0,
            range: 1..6,
            cell: None,
        }
        .attach(&mut page, 2);
        let marks = &mut page.blocks[0].marks;
        marks.toggle(1..5, Format::Bold);
        assert!(marks.typing_style(0).threads.is_empty());
        assert_eq!(marks.typing_style(1).threads, [1]);
        assert_eq!(marks.typing_style(5).threads, [2]);
        assert!(marks.typing_style(6).threads.is_empty());
        let copy = marks.clone().without_threads();
        assert!(copy.active(1..5, Format::Bold) && copy.threads().next().is_none());
        marks.toggle(1..5, Format::Clear);
        let style = marks.style_at(2);
        assert!(!style.bold && style.threads == [1, 2]);
        let mut colors = Highlights {
            open: Rc::new(BTreeSet::from([1, 2])),
            active: Some(2),
        };
        assert_eq!(colors.tint(&style.threads), Some(3));
        colors.open = Rc::new(BTreeSet::from([1]));
        assert_eq!(colors.tint(&style.threads), Some(0));
        marks.toggle(0..7, Format::Bold);
        assert_eq!(marks.markdown("ab☀cd"), "**ab☀cd**");
        marks.toggle(0..7, Format::Bold);
        let original = marks.clone();
        assert_eq!(page.split(0, 2..2), 1);
        assert!(
            page.blocks
                .iter()
                .all(|b| b.marks.valid_for(&b.text) && b.thread_ids().count() > 0)
        );
        page.blocks[1].threads.push(3);
        assert_eq!(page.merge(2), Some((1, 2)));
        assert_eq!(page.blocks[0].marks, original);
        assert_eq!(page.blocks[0].threads, [3]);
        page.tree_action(0, 0, "duplicate");
        assert!(page.blocks[1].thread_ids().next().is_none());
        assert_eq!(page.blocks[1].text, "ab☀cd");
        page.blocks[0].marks.replace(0..6, 0, Marks::default());
        assert!(page.blocks[0].marks.is_empty());
    }

    #[test]
    fn legacy_files_and_comment_layout() {
        let mut model = Workspace::sample();
        let json = serde_json::to_string(&model).unwrap();
        assert!(!json.contains("\"threads\""));
        let old: Workspace = serde_json::from_str(&json).unwrap();
        assert!(old.threads.is_empty());
        let p = &mut model.pages[0];
        assert!(!Discussion::margin(p, 1149.));
        assert!(Discussion::margin(p, 1150.));
        p.minimal_comments = true;
        assert!(!Discussion::margin(p, 1800.));
        let mut grid = crate::table::Table::default();
        grid.rows[0][0].text = "題".into();
        p.blocks.push(Block {
            kind: Kind::Table,
            table: Some(Box::new(grid)),
            ..Default::default()
        });
        let block = p.blocks.len() - 1;
        let at = Coord {
            block,
            ..Default::default()
        };
        Anchor {
            block,
            cell: Some(at),
            range: 0..3,
        }
        .attach(p, 9);
        let table = p.blocks[block].table.as_mut().unwrap();
        table.apply(table.area(at, crate::table::Axis::Row), TABLE_DUP);
        assert_eq!(p.blocks[block].thread_ids().collect::<Vec<_>>(), [9]);
        let copy = model.duplicate_tree(0);
        assert!(
            model.pages[copy].blocks[block]
                .thread_ids()
                .next()
                .is_none()
        );
    }
}
