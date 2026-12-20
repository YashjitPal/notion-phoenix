use super::*;
use crate::rich_text::{Format, Marks};
use std::ops::Range;

type Position = (usize, usize); // Field (1-based in the body), byte within field.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Selection {
    pub anchor: Position,
    pub head: Position,
}
impl Selection {
    pub fn ordered(self) -> (Position, Position) {
        (self.anchor.min(self.head), self.anchor.max(self.head))
    }
    pub(crate) fn spans(self, page: &Page) -> Vec<(usize, Range<usize>)> {
        let ((first, start), (last, end)) = self.ordered();
        (first..=last)
            .map(|i| {
                let from = if i == first { start } else { 0 };
                let to = if i == last {
                    end
                } else {
                    page.blocks[i - 1].text.len()
                };
                (i, from..to)
            })
            .collect()
    }
    pub fn full(self, page: &Page) -> Self {
        let ((a, _), (b, _)) = self.ordered();
        let expanded = Self {
            anchor: (a, 0),
            head: (b, page.blocks[b - 1].text.len()),
        };
        if expanded.ordered() != self.ordered() {
            return expanded;
        }
        let first = page.blocks.iter().position(|b| b.has_field()).unwrap_or(0) + 1;
        let last = page.blocks.iter().rposition(|b| b.has_field()).unwrap_or(0) + 1;
        Self {
            anchor: (first, 0),
            head: (last, page.blocks[last - 1].text.len()),
        }
    }
    fn copy(self, page: &Page) -> (String, Marks) {
        let mut text = String::new();
        let mut marks = Marks::default();
        for (index, (i, r)) in self
            .spans(page)
            .into_iter()
            .filter(|(field, _)| !page.hidden_title(*field - 1))
            .enumerate()
        {
            if index > 0 {
                text.push('\n')
            }
            let block = &page.blocks[i - 1];
            if let Some(table) = &block.table {
                text.push_str(&table.tsv(table.all(0)));
                continue;
            }
            marks.append(text.len(), block.marks.slice(r.clone()));
            text.push_str(&block.text[r]);
        }
        (text, marks.without_threads())
    }
    fn replace(self, page: &mut Page, text: &str, inserted: Marks) -> Position {
        let ((first, start), (last, end)) = self.ordered();
        let right = &page.blocks[last - 1];
        let suffix = right.text[end..].to_owned();
        let tail = right.marks.slice(end..right.text.len());
        let left = &page.blocks[first - 1];
        let mut value = left.text[..start].to_owned();
        let mut marks = left.marks.slice(0..start);
        marks.append(start, inserted);
        value.push_str(text);
        let offset = value.rsplit('\n').next().unwrap_or_default().len();
        marks.append(value.len(), tail);
        value.push_str(&suffix);
        page.blocks.drain(first..last);
        let i = page.paste_lines(first - 1, &value, &marks);
        (i + 1, offset)
    }
    pub fn active(self, page: &Page, format: Format) -> bool {
        self.spans(page)
            .into_iter()
            .all(|(i, r)| r.is_empty() || page.blocks[i - 1].marks.active(r, format))
    }
}

impl Nori {
    pub(crate) fn clear_selection(&mut self, cx: &mut Context<Self>) {
        if let Some(old) = self.editor_state.multi.take() {
            let ((lo, _), (hi, _)) = old.ordered();
            for field in self.fields.iter().take(hi + 1).skip(lo) {
                field.update(cx, |field, cx| {
                    field.extended = None;
                    cx.notify()
                });
            }
            self.editor_state.bar.hide()
        }
    }
    pub(crate) fn set_selection(
        &mut self,
        range: Selection,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.editor_state.multi == Some(range) {
            return;
        }
        self.clear_selection(cx);
        if range.anchor.0 == range.head.0 {
            self.fields[range.anchor.0]
                .update(cx, |f, cx| f.select(range.anchor.1..range.head.1, w, cx));
            return;
        }
        self.editor_state.multi = Some(range);
        for (i, r) in range.spans(self.page()) {
            self.fields[i].update(cx, |field, cx| {
                field.extended = Some(r);
                cx.notify()
            });
        }
        let i = self.focused_field(w, cx).unwrap_or(range.anchor.0);
        self.selection_changed(i, w, cx);
        cx.notify();
    }
    pub(crate) fn drag_selection(
        &mut self,
        event: &MouseMoveEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(anchor) = self.editor_state.pointer else {
            return;
        };
        if event.pressed_button != Some(MouseButton::Left) {
            self.editor_state.pointer = None;
            return;
        }
        let pos = event.position;
        let hidden = self.page().hidden_rows();
        let Some((i, bounds)) = self
            .fields
            .iter()
            .enumerate()
            .skip(1)
            .filter_map(|(i, f)| {
                if hidden[i - 1] || self.page().hidden_title(i - 1) {
                    return None;
                }
                let b = f.read(cx).text_bounds()?;
                Some((i, b))
            })
            .min_by_key(|(_, b)| (pos.y - pos.y.clamp(b.top(), b.bottom())).abs())
        else {
            return;
        };
        if i == anchor.0 && self.editor_state.multi.is_none() {
            return;
        }
        let f = self.fields[i].read(cx);
        let offset = if pos.y < bounds.top() {
            0
        } else if pos.y > bounds.bottom() {
            f.content.len()
        } else {
            f.index_for_mouse_position(pos)
        };
        self.set_selection(
            Selection {
                anchor,
                head: (i, offset),
            },
            w,
            cx,
        );
        let viewport = self.scroll.bounds();
        if pos.y < viewport.top() || pos.y > viewport.bottom() {
            self.scroll.scroll_to_item(i + 1)
        }
    }
    pub(crate) fn select_blocks(&mut self, i: usize, w: &mut Window, cx: &mut Context<Self>) {
        let range = self.fields[i].read(cx).selected_range.clone();
        let selected = self.editor_state.multi.unwrap_or(Selection {
            anchor: (i, range.start),
            head: (i, range.end),
        });
        self.set_selection(selected.full(self.page()), w, cx)
    }
    pub(crate) fn extend_selection(
        &mut self,
        i: usize,
        delta: isize,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let field = self.fields[i].read(cx);
        let mut range = self.editor_state.multi.unwrap_or(Selection {
            anchor: (i, field.selection_anchor()),
            head: (i, field.cursor_offset()),
        });
        let mut next = range.head.0.saturating_add_signed(delta);
        let hidden = self.page().hidden_rows();
        while next > 0
            && self.page().blocks.get(next - 1).is_some_and(|b| {
                !b.has_field() || hidden[next - 1] || self.page().hidden_title(next - 1)
            })
        {
            next = next.saturating_add_signed(delta);
        }
        if next == 0 || next >= self.fields.len() {
            range.head.1 = if delta < 0 {
                0
            } else {
                self.fields[range.head.0].read(cx).content.len()
            };
        } else {
            let end = self.fields[next].read(cx).content.len();
            range.head = (next, if delta < 0 { 0 } else { end });
        }
        self.scroll.scroll_to_item(range.head.0 + 1);
        self.set_selection(range, w, cx)
    }
    pub(crate) fn format_selection(
        &mut self,
        selection: Selection,
        format: Format,
        cx: &mut Context<Self>,
    ) {
        let enabled = !selection.active(self.page(), format);
        for (i, r) in selection.spans(self.page()) {
            if r.is_empty() {
                continue;
            }
            let b = &mut self.page_mut().blocks[i - 1];
            b.marks.apply(r, |s| s.set(format, enabled));
            let marks = b.marks.clone();
            self.fields[i].update(cx, |field, cx| {
                field.marks = marks;
                cx.notify()
            })
        }
        self.page_mut().mark_edited();
        self.save(cx)
    }
    pub(crate) fn selection_clipboard(
        &mut self,
        cut: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(selection) = self.editor_state.multi {
            let (text, marks) = selection.copy(self.page());
            crate::clipboard::write(cx, marks.clipboard(text));
            if cut {
                self.replace_selection("", Marks::default(), w, cx)
            }
        }
    }
    pub(crate) fn replace_selection(
        &mut self,
        text: &str,
        marks: Marks,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(selection) = self.editor_state.multi
            && !self.page().locked
        {
            let (i, offset) = selection.replace(self.page_mut(), text, marks);
            self.page_mut().mark_edited();
            self.rebuild(w, cx);
            self.focus_field(i, offset, w, cx);
            self.save(cx)
        }
    }
    pub(crate) fn group_action(
        &mut self,
        selection: Selection,
        command: &str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.page().locked {
            return;
        }
        let ((first, _), (last, _)) = selection.ordered();
        let Some(index) = self.page_mut().tree_action(first - 1, last - 1, command) else {
            return;
        };
        let focus = index + 1;
        self.page_mut().mark_edited();
        self.rebuild(w, cx);
        self.focus_field(focus, 0, w, cx);
        self.save(cx)
    }
}

#[cfg(test)]
mod tests {
    use super::{Block, Format, Marks, Page, Selection};
    #[test]
    fn copied_frames_skip_hidden_titles_but_keep_intentional_blank_lines() {
        use crate::Kind;
        let page = Page {
            blocks: [
                (Kind::Callout, 0, ""),
                (Kind::Quote, 1, ""),
                (Kind::Text, 2, "First"),
                (Kind::Text, 2, ""),
                (Kind::Text, 0, "Last"),
            ]
            .into_iter()
            .map(|(kind, level, text)| Block {
                kind,
                level,
                text: text.into(),
                ..Default::default()
            })
            .collect(),
            ..Default::default()
        };
        let range = Selection {
            anchor: (5, 4),
            head: (1, 0),
        };
        assert_eq!(range.copy(&page).0, "First\n\nLast");
    }

    #[test]
    fn reverse_selection_preserves_outside_marks() {
        let mut page = Page {
            blocks: ["é abc", "def", "hi 🔵"]
                .into_iter()
                .map(|s| Block {
                    text: s.into(),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        };
        page.blocks[0].marks.toggle(0..6, Format::Bold);
        page.blocks[2].marks.toggle(0..7, Format::Italic);
        let selection = Selection {
            anchor: (3, 2),
            head: (1, 3),
        };
        let (text, marks) = selection.copy(&page);
        assert_eq!(text, "abc\ndef\nhi");
        assert!(marks.active(0..3, Format::Bold));
        assert!(marks.active(8..10, Format::Italic));
        assert_eq!(
            selection.replace(&mut page, "☀\nx", Marks::default()),
            (2, 1)
        );
        assert_eq!(page.blocks[0].text, "é ☀");
        assert_eq!(page.blocks[1].text, "x 🔵");
        assert!(page.blocks[1].marks.active(1..6, Format::Italic));
    }
}
