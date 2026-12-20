//! A slash query occupies only the range edited since the trigger. On dismissal
//! it stays ordinary text. Acceptance restores the pre-command rich text first.
use super::*;
use crate::mention::Mode;
use crate::{reference::*, rich_text::Marks};
use std::ops::Range;

#[derive(Default)]
pub(crate) struct Slash {
    field: usize,
    pub footer: ScrollHandle,
    original: String,
    marks: Marks,
    selection: Range<usize>,
    trigger: &'static str,
    pub query: String,
    last_match: usize,
    from_menu: bool,
}

fn inserted<'a>(before: &str, selection: &Range<usize>, value: &'a str) -> Option<&'a str> {
    value
        .strip_prefix(before.get(..selection.start)?)?
        .strip_suffix(before.get(selection.end..)?)
}

fn trigger(prefix: &str, input: &str) -> Option<&'static str> {
    let boundary = prefix
        .chars()
        .next_back()
        .is_none_or(|ch| ch.is_whitespace() || matches!(ch, '(' | ')' | '[' | ']'));
    match input {
        "@" if boundary => return Some("@"),
        "+" if boundary => return Some("+"),
        "[" if prefix.ends_with('[') => return Some("[["),
        _ => {}
    }
    if input == ":" {
        return prefix
            .chars()
            .next_back()
            .is_none_or(|c| c.is_whitespace() || matches!(c, '{' | '[' | '('))
            .then_some(":");
    }
    if prefix.ends_with(|c: char| c.is_ascii_digit())
        || SLASH_EXCLUDED.iter().any(|s| prefix.ends_with(s))
    {
        return None;
    }
    SLASH_TRIGGERS.iter().copied().find(|&s| s == input)
}

impl Slash {
    pub fn add(&self) -> bool {
        self.trigger.is_empty()
    }

    pub fn emoji_visible(&self) -> bool {
        self.from_menu || !self.query.is_empty()
    }
    fn end(&self) -> usize {
        self.selection.start + self.trigger.len() + self.query.len()
    }

    fn update(&mut self, value: &str, caret: &Range<usize>) -> bool {
        let Some(query) = inserted(&self.original, &self.selection, value)
            .and_then(|v| v.strip_prefix(self.trigger))
        else {
            return false;
        };
        if matches!(self.trigger, "@" | "+" | "[[") {
            self.query = query.to_owned();
            let invalid = query.chars().next().is_some_and(|ch| match self.trigger {
                "+" => !ch.is_alphabetic(),
                "@" => ch.is_whitespace(),
                _ => false,
            });
            return !invalid
                && !query.contains('\n')
                && caret.is_empty()
                && caret.start == self.end();
        }
        if self.trigger == ":" {
            self.query = query.to_owned();
            return query != ":"
                && !query.starts_with(' ')
                && !query.contains('\n')
                && caret.is_empty()
                && caret.start == self.end();
        }
        if query.contains('\n')
            || query.ends_with("  ")
            || (query.encode_utf16().count() == 1
                && query.trim().is_empty()
                && !(value.starts_with('/') && value.encode_utf16().count() == 2))
        {
            return false;
        }
        self.query = query.to_owned();
        caret.is_empty() && caret.start == self.end()
    }

    fn keep_open(&mut self, matches: bool, composing: bool) -> bool {
        let count = self.query.encode_utf16().count();
        if matches {
            self.last_match = count;
        }
        composing || count <= self.last_match + SLASH_MISSES
    }
}

impl Nori {
    pub(crate) fn start_add(&mut self, field: usize, cx: &mut Context<Self>) {
        self.slash = Slash {
            field,
            ..Default::default()
        };
        self.show_commands(field, cx);
    }

    fn show_commands(&mut self, field: usize, cx: &mut Context<Self>) {
        self.selected = 0;
        self.results_scroll = ScrollHandle::new();
        self.popup = Some(Popup::Slash(field));
        let hint = if !self.slash.query.is_empty() {
            ""
        } else if self.slash.add() {
            ADD_HINT
        } else {
            SLASH_HINT
        };
        self.fields[field].update(cx, |input, cx| {
            input.command_hint = Some(hint);
            cx.notify();
        });
    }

    pub(crate) fn edit_command(
        &mut self,
        field: usize,
        value: &str,
        continuing: bool,
        cx: &mut Context<Self>,
    ) {
        let block = &self.page().blocks[field - 1];
        if block.kind == Kind::Code {
            return;
        }
        let input = self.fields[field].read(cx);
        if !continuing {
            let mut selection = input.previous_selection.clone();
            let Some(typed) = inserted(&block.text, &selection, value) else {
                return;
            };
            let Some(trigger) = trigger(&block.text[..selection.start], typed) else {
                return;
            };
            let mut original = block.text.clone();
            let mut marks = block.marks.clone();
            if trigger == "[[" {
                let start = selection.start - 1;
                original.remove(start);
                marks.replace(start..selection.start, 0, Marks::default());
                selection = start..selection.end - 1;
            }
            self.slash = Slash {
                field,
                selection,
                trigger,
                original,
                marks,
                ..Default::default()
            };
        }
        if !self.slash.update(value, &input.selected_range) {
            return;
        }
        if matches!(self.slash.trigger, "@" | "+" | "[[") {
            self.editor_state.query = Some(if continuing {
                QueryEdit::Continue
            } else {
                QueryEdit::Start
            });
            let mode = match self.slash.trigger {
                "+" => Mode::Plus,
                "[[" => Mode::Brackets,
                _ => Mode::All,
            };
            self.show_mentions(field, (!continuing).then_some(mode), cx);
            return;
        }
        if self.slash.trigger == ":" {
            self.editor_state.query = Some(if continuing {
                QueryEdit::Continue
            } else {
                QueryEdit::Start
            });
            self.inline_picker(field, cx);
            return;
        }
        let composing = input.composing();
        self.popup = Some(Popup::Slash(field));
        let matches = !self.block_options(field, cx).is_empty();
        if !self.slash.keep_open(matches, composing) {
            self.popup = None;
            return;
        }
        self.editor_state.query = Some(if continuing {
            QueryEdit::Continue
        } else {
            QueryEdit::Start
        });
        self.show_commands(field, cx);
    }

    // The inline menu keeps keyboard input in the block. Its trigger is
    // visible document text until an emoji replaces the colon and filter.
    pub(crate) fn start_inline_command(
        &mut self,
        field: usize,
        mode: Option<Mode>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let pos = self.fields[field].read(cx).selected_range.end;
        let space = self.page().blocks[field - 1].text[..pos]
            .chars()
            .next_back()
            .is_some_and(|ch| !ch.is_whitespace());
        let (text, marks) = self.fields[field].update(cx, |q, cx| {
            q.select(pos..pos, w, cx);
            if space {
                q.replace_object(" ", None, w, cx);
                q.select(pos + 1..pos + 1, w, cx);
            }
            (q.content.to_string(), q.marks.clone())
        });
        let start = pos + usize::from(space);
        let trigger = if mode.is_some() { "@" } else { ":" };
        self.slash = Slash {
            field,
            trigger,
            original: text,
            marks,
            selection: start..start,
            from_menu: true,
            ..Default::default()
        };
        self.replace_inline(field, trigger, w, cx);
        self.editor_state.query = Some(QueryEdit::Continue);
        if let Some(mode) = mode {
            self.show_mentions(field, Some(mode), cx);
        } else {
            self.inline_picker(field, cx);
        }
        self.save(cx);
    }

    pub(crate) fn replace_inline(
        &mut self,
        field: usize,
        text: &str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (value, marks) = self.fields[field].update(cx, |q, cx| {
            q.replace_object(text, None, w, cx);
            let caret = q.selected_range.end;
            q.select(caret..caret, w, cx);
            (q.content.to_string(), q.marks.clone())
        });
        let row = &mut self.page_mut().blocks[field - 1];
        row.text = value;
        row.marks = marks;
        self.page_mut().mark_edited();
        if self.editor_state.find.open {
            self.find_matches(cx);
        }
        cx.notify();
    }

    pub(crate) fn command_selection(&mut self, field: usize, cx: &mut Context<Self>) {
        if let Some(Popup::Slash(i) | Popup::InlineEmoji(i) | Popup::Mention(i)) = self.popup {
            let selection = &self.fields[field].read(cx).selected_range;
            if i != field || !selection.is_empty() || selection.start != self.slash.end() {
                self.popup = None;
                cx.notify();
            }
        }
    }

    pub(crate) fn release_command(&mut self, cx: &mut Context<Self>) {
        if self.slash.field != 0
            && self.popup != Some(Popup::Slash(self.slash.field))
            && self.popup != Some(Popup::InlineEmoji(self.slash.field))
            && self.popup != Some(Popup::Mention(self.slash.field))
        {
            let old = std::mem::take(&mut self.slash);
            if let Some(input) = self.fields.get(old.field) {
                input.update(cx, |f, cx| {
                    if f.command_hint.take().is_some() {
                        cx.notify()
                    }
                });
            }
        }
    }

    pub(crate) fn command_anchor(&self, field: usize, cx: &App) -> Option<Bounds<Pixels>> {
        let mut bounds = self.fields[field]
            .read(cx)
            .command_bounds(self.slash.selection.start)?;
        if self.popup == Some(Popup::Mention(field)) {
            bounds.origin.x -= px(MENTION_SHIFT);
        } else if !self.slash.add() && self.slash.trigger != ":" {
            bounds.origin.x -= px(SLASH_SHIFT);
        }
        Some(bounds)
    }

    pub(crate) fn accept_command(
        &mut self,
        field: usize,
        insert: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> usize {
        let state = std::mem::take(&mut self.slash);
        self.popup = None;
        let i = field - 1;
        let block = &mut self.page_mut().blocks[i];
        block.text = state.original;
        block.marks = state.marks;
        self.editor_state.previous = Some((field, state.selection.clone()));
        self.editor_state.query = Some(QueryEdit::Accept);
        if insert {
            return self.page_mut().command_slot(i) + 1;
        }
        self.rebuild(w, cx);
        self.fields[field].update(cx, |input, cx| input.select(state.selection, w, cx));
        field
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum QueryEdit {
    Start,
    Continue,
    Accept,
}

impl Page {
    // Only remove a leaf text block whose title was already empty.
    pub(crate) fn command_slot(&mut self, i: usize) -> usize {
        let next = self.tree_end(i);
        let block = &self.blocks[i];
        if block.kind == Kind::Text && block.text.is_empty() && next == i + 1 {
            return i;
        }
        let level = block.level;
        self.blocks.insert(
            next,
            Block {
                level,
                ..Default::default()
            },
        );
        next
    }
}

#[cfg(test)]
mod tests {
    use super::{Block, Kind, Page, Slash, inserted, trigger};
    #[test]
    fn command_trigger_respects_context_and_character_boundaries() {
        for s in ["3", "date 12", "http:", "http:/", "https:", "https:/"] {
            assert!(trigger(s, "/").is_none());
        }
        assert_eq!(trigger("こんにちは", "／"), Some("／"));
        assert_eq!(trigger("a", "/"), Some("/"));
        assert_eq!(trigger("contact", "@"), None);
        assert_eq!(trigger("hello ", "@"), Some("@"));
        assert_eq!(trigger("2", "+"), None);
        assert_eq!(trigger("(", "+"), Some("+"));
        assert_eq!(trigger("漢字[", "["), Some("[["));
        assert_eq!(trigger("", "["), None);
        assert_eq!(trigger("", "/pasted"), None);
        for prefix in ["", "Hello ", "(", "[", "{"] {
            assert_eq!(trigger(prefix, ":"), Some(":"));
        }
        for prefix in ["12", "https", "time", ":"] {
            assert_eq!(trigger(prefix, ":"), None);
        }
        assert_eq!(inserted("é😀x", &(2..6), "é/x"), Some("/"));
        assert_eq!(inserted("é😀x", &(1..6), "é/x"), None);
    }
    #[test]
    fn temporary_query_obeys_spacing_selection_and_ime() {
        let mut state = Slash {
            trigger: "/",
            ..Default::default()
        };
        assert!(state.update("/ ", &(2..2)));
        assert!(!state.update("/  ", &(3..3)));
        assert!(!state.update("/todo", &(1..5)));
        assert!(!state.update("/todo", &(2..2)));
        assert!(state.update("/todo", &(5..5)));
        assert!(state.keep_open(true, false));
        assert!(state.update("/todo😀😀", &(13..13)));
        assert!(state.keep_open(false, true));
        assert!(!state.keep_open(false, false));
        state.original = "hi".to_string();
        state.selection = 2..2;
        assert!(!state.update("hi/ ", &(4..4)));
        assert!(!state.update("he/h", &(4..4)));
    }
    #[test]
    fn replacement_requires_a_childless_empty_text_block() {
        let mut page = Page {
            blocks: vec![Block::default()].into(),
            ..Default::default()
        };
        assert_eq!(page.command_slot(0), 0);
        page.blocks[0].kind = Kind::Todo(false);
        assert_eq!(page.command_slot(0), 1);
        assert_eq!(page.blocks[0].kind, Kind::Todo(false));
        page.blocks[0].kind = Kind::Text;
        page.blocks[1].level = 1;
        assert_eq!(page.command_slot(0), 2);
        assert_eq!(page.blocks[2].level, 0);
        page.blocks[1].text = "nested".into();
        assert_eq!(page.command_slot(1), 2);
        assert_eq!(page.blocks[2].level, 1);
    }
}
