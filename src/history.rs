//! Reversible edits to the title and block sequence. Page metadata, other
//! windows' edits, pins, and navigation never get restored by a text undo.
use crate::workspace::{Block, Page};
use std::{
    ops::Range,
    time::{Duration, Instant},
};

pub type Cursor = (usize, Range<usize>);

#[derive(Clone)]
struct Change {
    id: u64,
    edited: Option<u64>,
    title: Option<String>,
    index: usize,
    remove: usize,
    insert: Vec<Block>,
    cell: Option<crate::table::Coord>,
    before: Cursor,
    after: Cursor,
}

impl Change {
    fn between(
        old: &Page,
        new: &Page,
        cursor: Option<Cursor>,
        after: Option<Cursor>,
    ) -> Option<Self> {
        let title = (old.title != new.title).then(|| old.title.clone());
        let a = &old.blocks;
        let b = &new.blocks;
        let index = a.iter().zip(b).take_while(|(x, y)| x == y).count();
        if title.is_none() && index == a.len() && index == b.len() {
            return None;
        }
        let suffix = a[index..]
            .iter()
            .rev()
            .zip(b[index..].iter().rev())
            .take_while(|(x, y)| x == y)
            .count();
        let field = if title.is_some() { 0 } else { index + 1 };
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        Some(Self {
            id: NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            edited: old.edited,
            title,
            index,
            remove: b.len() - index - suffix,
            insert: a[index..a.len() - suffix].to_vec(),
            cell: None,
            before: cursor.unwrap_or((field, 0..0)),
            after: after.unwrap_or((field, 0..0)),
        })
    }
    fn reverse(&mut self, page: &mut Page) -> Cursor {
        if let Some(title) = &mut self.title {
            std::mem::swap(title, &mut page.title)
        }
        let old_count = self.insert.len();
        self.insert = page
            .blocks
            .splice(
                self.index..self.index + self.remove,
                std::mem::take(&mut self.insert),
            )
            .collect();
        self.remove = old_count;
        std::mem::swap(&mut self.before, &mut self.after);
        self.after.clone()
    }
}

#[derive(Default)]
pub struct History {
    pub continue_title: bool,
    pub next_cell: Option<crate::table::Coord>,
    undo: Vec<Change>,
    redo: Vec<Change>,
    typed: Option<Instant>,
    pending_query: bool,
}

impl History {
    // A command and its filter keystrokes share one undo entry, even if the
    // user pauses to read the menu. Never merge into preceding ordinary text.
    pub fn record_query(
        &mut self,
        edit: crate::slash::QueryEdit,
        old: &Page,
        new: &Page,
        before: Option<Cursor>,
        after: Option<Cursor>,
    ) {
        use crate::slash::QueryEdit;
        // Continuing a query only edits one row. Retain the original inverse
        // without cloning the document for each filter keystroke.
        if edit == QueryEdit::Continue
            && self.pending_query
            && let Some(last) = self.undo.last_mut()
            && let Some(cursor) = after.as_ref()
            && cursor.0 == last.index + 1
            && last.remove == 1
            && last.insert.len() == 1
        {
            if new.blocks.get(last.index) == last.insert.first() {
                self.undo.pop();
                self.pending_query = false;
            } else {
                last.after = cursor.clone();
            }
            return;
        }
        if edit != QueryEdit::Start
            && self.pending_query
            && let Some(mut change) = self.undo.pop()
        {
            let mut original = old.clone();
            let start = change.reverse(&mut original);
            self.record(&original, new, Some(start), after, false);
            self.pending_query = edit != QueryEdit::Accept && original.blocks != new.blocks;
        } else {
            self.record(old, new, before, after, false);
            self.pending_query = edit != QueryEdit::Accept;
        }
    }
    pub fn record(
        &mut self,
        old: &Page,
        new: &Page,
        before: Option<Cursor>,
        after: Option<Cursor>,
        typing: bool,
    ) {
        self.pending_query = false;
        let cell = self.next_cell.take();
        let title = std::mem::take(&mut self.continue_title);
        let Some(mut change) = Change::between(old, new, before, after) else {
            return;
        };
        change.cell = cell;
        let now = Instant::now();
        // Local coalescing policy. Only adjacent edits to the same text field
        // can join a typing burst. Structural edits are always separate.
        let join = (title
            || (typing
                && change.before.1.is_empty()
                && change.after.1.is_empty()
                && self
                    .typed
                    .is_some_and(|t| now.duration_since(t) < Duration::from_millis(750))))
            && self.undo.last().is_some_and(|prev| {
                prev.cell == cell
                    && prev.after == change.before
                    && prev.index == change.index
                    && prev.remove == change.remove
                    && prev.insert.len() == change.insert.len()
                    && prev.title.is_some() == change.title.is_some()
            });
        if join {
            let last = self.undo.last_mut().unwrap();
            if title && new.blocks.get(last.index) == last.insert.first() {
                self.undo.pop();
            } else {
                last.after = change.after;
            }
        } else {
            self.undo.push(change);
        }
        self.typed = typing.then_some(now);
        self.redo.clear();
    }
    pub fn len(&self) -> usize {
        self.undo.len()
    }
    pub fn snapshot(&self, current: &Page, steps: usize) -> Option<Page> {
        if steps > self.undo.len() {
            return None;
        }
        let mut snapshot = current.clone();
        for change in self.undo.iter().rev().take(steps) {
            change.clone().reverse(&mut snapshot);
            snapshot.edited = change.edited;
        }
        Some(snapshot)
    }
    pub fn latest_id(&self) -> Option<u64> {
        self.undo.last().map(|change| change.id)
    }
    pub fn target_cell(&self, redo: bool) -> Option<crate::table::Coord> {
        (if redo { &self.redo } else { &self.undo }).last()?.cell
    }
    pub fn step(&mut self, page: &mut Page, redo: bool) -> Option<Cursor> {
        self.pending_query = false;
        let (from, to) = if redo {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        let mut change = from.pop()?;
        let cursor = change.reverse(page);
        to.push(change);
        self.typed = None;
        Some(cursor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn page(s: &str) -> Page {
        Page {
            blocks: vec![Block {
                text: s.into(),
                ..Default::default()
            }]
            .into(),
            ..Default::default()
        }
    }
    #[test]
    fn undo_typing_and_branch_after_redo() {
        let mut history = History::default();
        let mut p = page("a");
        for (i, value) in ["ab", "abc"].into_iter().enumerate() {
            let next = page(value);
            history.record(
                &p,
                &next,
                Some((1, i + 1..i + 1)),
                Some((1, i + 2..i + 2)),
                true,
            );
            p = next;
        }
        p.favorite = true;
        assert_eq!(history.step(&mut p, false), Some((1, 1..1)));
        assert_eq!(p.blocks[0].text, "a");
        assert!(p.favorite);
        assert_eq!(history.step(&mut p, true), Some((1, 3..3)));
        assert_eq!(p.blocks[0].text, "abc");
        history.step(&mut p, false);
        history.record(&p, &page("b"), None, None, false);
        assert_eq!(history.step(&mut p, true), None)
    }
    #[test]
    fn undo_split_restores_rich_text_and_selection() {
        let mut p = page("one 🦀 two");
        p.blocks[0]
            .marks
            .toggle(0..8, crate::rich_text::Format::Bold);
        let original = p.clone();
        p.split(0, 3..4);
        let mut h = History::default();
        h.record(&original, &p, Some((1, 3..4)), Some((2, 0..0)), false);
        assert_eq!(h.step(&mut p, false), Some((1, 3..4)));
        assert!(p.blocks == original.blocks);
        h.step(&mut p, true);
        assert_eq!(p.blocks[1].text, "🦀 two");
        assert!(
            p.blocks[1]
                .marks
                .active(0..4, crate::rich_text::Format::Bold)
        );
    }
}
