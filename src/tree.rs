use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Placement {
    Above,
    Below,
    Inside,
}

// Blocks are stored in preorder. A subtree is one contiguous, half-open range.
impl Page {
    pub fn tree_end(&self, index: usize) -> usize {
        let level = self.blocks[index].level;
        (index + 1..self.blocks.len())
            .find(|&i| self.blocks[i].level <= level)
            .unwrap_or(self.blocks.len())
    }
    pub fn normalize_levels(&mut self) {
        self.normalize_with_defaults(None);
    }
    pub(crate) fn normalize_with_defaults(
        &mut self,
        defaults: Option<&crate::block::CalloutDefaults>,
    ) {
        let mut limit = 0;
        for b in &mut self.blocks {
            b.level = b.level.min(limit);
            if b.kind == Kind::Table {
                b.table.get_or_insert_default();
            } else {
                b.table = None;
            }
            if b.kind != Kind::Callout {
                b.clear_callout();
            } else if let Some(defaults) = defaults {
                defaults.initialize(b);
            }
            if b.kind == Kind::Code {
                b.code.get_or_insert_default();
            } else {
                b.code = None;
            }
            if !crate::reference::colorable(b.kind) {
                b.color = None;
            }
            if b.kind != Kind::Numbered {
                b.start_index = None
            }
            limit = b.level.saturating_add(u16::from(b.kind.editable()));
        }
    }
    // A quote or callout with children and no title uses the first child as its first line.
    // The parent still owns the frame, block link, menu and subtree drag target.
    pub fn hidden_title(&self, i: usize) -> bool {
        self.blocks.get(i).is_some_and(|b| {
            b.kind.is_frame()
                && b.text.is_empty()
                && self
                    .blocks
                    .get(i + 1)
                    .is_some_and(|child| child.level > b.level)
        })
    }
    pub fn content_index(&self, mut i: usize) -> usize {
        while self.hidden_title(i) {
            i += 1;
        }
        i
    }
    pub fn hidden_rows(&self) -> Vec<bool> {
        let mut closed = None;
        self.blocks
            .iter()
            .map(|b| {
                if closed.is_some_and(|n| b.level > n) {
                    return true;
                }
                closed = (b.toggle_open() == Some(false)).then_some(b.level);
                false
            })
            .collect()
    }
    pub fn hidden(&self, index: usize) -> bool {
        let Some(b) = self.blocks.get(index) else {
            return false;
        };
        let mut level = b.level;
        for prior in self.blocks[..index].iter().rev() {
            if level == 0 {
                break;
            }
            if prior.level < level {
                if prior.toggle_open() == Some(false) {
                    return true;
                }
                level = prior.level;
            }
        }
        false
    }
    pub(crate) fn previous_sibling(&self, index: usize) -> Option<usize> {
        let level = self.blocks[index].level;
        self.blocks[..index]
            .iter()
            .rposition(|b| b.level <= level)
            .filter(|&i| self.blocks[i].level == level)
    }
    pub fn sibling_moves(&self, index: usize) -> (bool, bool) {
        let Some(b) = self.blocks.get(index) else {
            return (false, false);
        };
        (
            self.previous_sibling(index).is_some(),
            self.blocks
                .get(self.tree_end(index))
                .is_some_and(|next| next.level == b.level),
        )
    }
    pub fn indent(&mut self, first: usize, last: usize, out: bool) -> bool {
        let end = self.tree_end(last);
        if out {
            if self.blocks[first..end].iter().any(|b| b.level == 0) {
                return false;
            }
            for b in &mut self.blocks[first..end] {
                b.level -= 1;
            }
        } else {
            let Some(parent) = self.previous_sibling(first) else {
                return false;
            };
            if !self.blocks[parent].kind.editable()
                || self.blocks[first..end]
                    .iter()
                    .any(|b| b.level == u16::MAX || b.level < self.blocks[first].level)
            {
                return false;
            }
            self.blocks[parent].set_toggle_open(true);
            for b in &mut self.blocks[first..end] {
                b.level += 1;
            }
        }
        true
    }
    pub fn tree_action(&mut self, first: usize, last: usize, command: &str) -> Option<usize> {
        let level = self.blocks[first].level;
        if self.blocks[first..=last].iter().any(|b| b.level < level) {
            return None;
        }
        let end = self.tree_end(last).max(self.tree_end(first));
        // Include any remaining descendants of the final selected sibling.
        let end = (end..self.blocks.len())
            .find(|&i| self.blocks[i].level <= level)
            .unwrap_or(self.blocks.len());
        Some(match command {
            "duplicate" => {
                let mut copy = self.blocks[first..end].to_vec();
                for b in &mut copy {
                    b.key = Default::default();
                    b.detach_threads();
                    if b.kind == Kind::Page {
                        b.kind = Kind::PageLink;
                    }
                }
                self.blocks.splice(end..end, copy);
                end
            }
            "moveUp" => {
                let before = self.previous_sibling(first)?;
                self.blocks[before..end].rotate_right(end - first);
                before
            }
            "moveDown" if self.blocks.get(end)?.level == level => {
                let after = self.tree_end(end);
                self.blocks[first..after].rotate_left(end - first);
                first + (after - end)
            }
            "delete" => {
                self.blocks.drain(first..end);
                if self.blocks.is_empty() {
                    self.blocks.push(Block::default())
                }
                let mut dest = first.min(self.blocks.len() - 1);
                while self.hidden(dest) {
                    dest -= 1
                }
                dest
            }
            _ => return None,
        })
    }
    pub(crate) fn relocate(
        &mut self,
        index: usize,
        target: usize,
        placement: Placement,
    ) -> Option<usize> {
        if index >= self.blocks.len() || target >= self.blocks.len() {
            return None;
        }
        let end = self.tree_end(index);
        if (index..end).contains(&target) {
            return None;
        }
        let level = self.blocks[target]
            .level
            .checked_add(u16::from(placement == Placement::Inside))?;
        let dest = match placement {
            Placement::Above => target,
            Placement::Below => self.tree_end(target),
            Placement::Inside => target + 1,
        };
        let from = self.blocks[index].level;
        let mut rows = self.blocks[index..end].to_vec();
        for b in &mut rows {
            b.level = level.checked_add(b.level - from)?
        }
        self.blocks.drain(index..end);
        let at = if dest >= end {
            dest - (end - index)
        } else {
            dest
        };
        self.blocks.splice(at..at, rows);
        Some(at)
    }
}

impl Nori {
    pub(crate) fn fold(
        &mut self,
        index: usize,
        all: bool,
        nested: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let page = self.page();
        let open = if all {
            !page.blocks.iter().any(|b| b.toggle_open() == Some(true))
        } else if let Some(open) = page.blocks[index].toggle_open() {
            !open
        } else {
            return;
        };
        let range = if all {
            0..page.blocks.len()
        } else if nested {
            index..page.tree_end(index)
        } else {
            index..index + 1
        };
        let focus = self.focused_field(w, cx);
        self.clear_selection(cx);
        self.editor_state.bar.hide();
        for b in &mut self.page_mut().blocks[range] {
            b.set_toggle_open(open);
        }
        if let Some(i) = focus.filter(|&i| i > 0 && self.page().hidden(i - 1)) {
            let mut dest = i - 1;
            while self.page().hidden(dest) {
                dest -= 1
            }
            self.focus_field(dest + 1, usize::MAX, w, cx)
        }
        self.save(cx)
    }
    pub(crate) fn change_indent(
        &mut self,
        i: usize,
        out: bool,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.page().locked {
            return;
        }
        let selection = self.editor_state.multi;
        let (first, last) = selection
            .map(|m| {
                let (a, b) = m.ordered();
                (a.0, b.0)
            })
            .unwrap_or((i, i));
        let range = self.fields[i].read(cx).selected_range.clone();
        if self.page_mut().indent(first - 1, last - 1, out) {
            self.editor_state.previous = Some((i, range));
            self.page_mut().mark_edited();
            self.save(cx)
        }
        self.scroll.scroll_to_item(i + 1);
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::{Block, Kind, Page, Placement::*};
    fn tree() -> Page {
        Page {
            blocks: [
                (0, Kind::Toggle(false)),
                (1, Kind::Toggle(true)),
                (2, Kind::Text),
                (1, Kind::Bullet),
                (0, Kind::Text),
            ]
            .into_iter()
            .enumerate()
            .map(|(i, (level, kind))| Block {
                level,
                kind,
                text: i.to_string(),
                ..Default::default()
            })
            .collect(),
            ..Default::default()
        }
    }
    #[test]
    fn menu_moves_follow_siblings() {
        let source = tree();
        for i in 0..source.blocks.len() {
            let (up, down) = source.sibling_moves(i);
            assert_eq!(source.clone().tree_action(i, i, "moveUp").is_some(), up);
            assert_eq!(source.clone().tree_action(i, i, "moveDown").is_some(), down);
        }
    }
    #[test]
    fn closed_hierarchy() {
        let mut p = tree();
        let mut expected = p.clone();
        assert_eq!(p.hidden_rows(), [false, true, true, true, false]);
        assert_eq!(p.tree_action(0, 0, "moveDown"), Some(1));
        assert_eq!(p.tree_action(1, 1, "duplicate"), Some(5));
        assert_eq!(p.tree_action(1, 1, "delete"), Some(1));
        assert_eq!(p.tree_action(1, 1, "moveUp"), Some(0));
        // The surviving subtree is the duplicate and must have fresh keys.
        for (original, copy) in expected.blocks[..4].iter_mut().zip(&p.blocks) {
            assert_ne!(original.key, copy.key);
            original.key = copy.key;
        }
        assert!(p == expected);
        assert_eq!(p.split(0, 1..1), 4);
        assert_eq!(p.blocks[4].level, 0);
        assert!(p.indent(4, 4, false));
        assert_eq!(p.blocks[0].kind, Kind::Toggle(true));
        assert!(p.indent(4, 4, true));
        let saved = serde_json::to_vec(&p).unwrap();
        assert!(serde_json::from_slice::<Page>(&saved).unwrap() == p);
    }
    #[test]
    fn insertion_before_first_and_ancestor() {
        let mut p = tree();
        assert_eq!(p.relocate(0, 3, Above), None);
        assert_eq!(p.relocate(1, 0, Above), Some(0));
        assert_eq!(
            p.blocks
                .iter()
                .map(|b| (b.text.as_str(), b.level))
                .collect::<Vec<_>>(),
            [("1", 0), ("2", 1), ("0", 0), ("3", 1), ("4", 0)]
        );
        assert_eq!(p.relocate(4, 0, Above), Some(0));
        assert_eq!(p.blocks[0].text, "4");
    }
    #[test]
    fn reparent_subtree() {
        let mut p = tree();
        assert_eq!(p.relocate(0, 2, Inside), None);
        assert_eq!(p.relocate(1, 4, Inside), Some(3));
        assert_eq!(
            p.blocks.iter().map(|b| b.level).collect::<Vec<_>>(),
            [0, 1, 0, 1, 2]
        );
        assert_eq!(p.relocate(3, 0, Below), Some(2));
        assert_eq!(p.blocks[3].level, 1);
    }
}
