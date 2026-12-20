// Adapted from Zed Industries' GPUI v0.3.0 examples/input.rs (Apache-2.0).
// Nori uses wrapped StyledText layouts, block events and Windows bindings.
use crate::rich_text::{Format, Inline, Marks};
use crate::theme::rgb;
use gpui::{prelude::*, *};
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;

pub enum Edit {
    Change,
    Selection,
    PointerStart(usize),
    Extend(isize),
    SelectBlocks,
    SpanReplace(String, Marks),
    SpanClipboard(bool),
    Collapse(bool),
    Split(Range<usize>),
    PasteImage(Vec<u8>, Range<usize>),
    PasteLines(String, usize, Marks),
    JoinNext,
    FollowLink(String),
    Equation(usize),
    Mention(crate::mention::Target, bool, usize),
    OpenThread(u64),
    Merge,
    Step(isize),
    Submit,
}
impl EventEmitter<Edit> for TextInput {}

pub fn bind(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("shift-up", SelectUp, Some("TextInput")),
        KeyBinding::new("shift-down", SelectDown, Some("TextInput")),
        KeyBinding::new("shift-enter", SoftBreak, Some("TextInput")),
        KeyBinding::new("backspace", Backspace, Some("TextInput")),
        KeyBinding::new("delete", Delete, Some("TextInput")),
        KeyBinding::new("left", Left, Some("TextInput")),
        KeyBinding::new("right", Right, Some("TextInput")),
        KeyBinding::new("shift-left", SelectLeft, Some("TextInput")),
        KeyBinding::new("shift-right", SelectRight, Some("TextInput")),
        KeyBinding::new("ctrl-a", SelectAll, Some("TextInput")),
        KeyBinding::new("ctrl-v", Paste, Some("TextInput")),
        #[cfg(target_os = "macos")]
        KeyBinding::new("cmd-v", Paste, Some("TextInput")),
        KeyBinding::new("ctrl-c", Copy, Some("TextInput")),
        KeyBinding::new("ctrl-x", Cut, Some("TextInput")),
        KeyBinding::new("home", Home, Some("TextInput")),
        KeyBinding::new("end", End, Some("TextInput")),
        KeyBinding::new("enter", Enter, Some("TextInput")),
        KeyBinding::new("up", Up, Some("TextInput")),
        KeyBinding::new("down", Down, Some("TextInput")),
    ]);
}
actions!(
    text_input,
    [
        Backspace,
        Delete,
        Left,
        Right,
        SelectLeft,
        SelectRight,
        SelectAll,
        SelectUp,
        SelectDown,
        SoftBreak,
        Home,
        End,
        ShowCharacterPalette,
        Paste,
        Cut,
        Copy,
        Enter,
        Up,
        Down,
    ]
);

pub struct TextInput {
    single: bool,
    pub masked: bool,
    horizontal: Option<ScrollHandle>,
    pub table_cell: bool,
    pub menu_filter: bool,
    pub composer: bool,
    pub newline_on_enter: bool,
    pub max_utf16_len: Option<usize>,
    pub code: Option<crate::code::Code>,
    painted: Option<(SharedString, String)>,
    tokens: crate::code::Paint,
    paint_task: Option<Task<()>>,
    focus_handle: FocusHandle,
    pub content: SharedString,
    placeholder: SharedString,
    pub marks: Marks,
    pub highlights: crate::discussion::Highlights,
    pub selected_range: Range<usize>,
    pub find: Vec<Range<usize>>,
    pub current_find: Option<Range<usize>>,
    pub extended: Option<Range<usize>>,
    pub converted: bool,
    pub previous_selection: Range<usize>,
    typing: Option<Inline>,
    selection_reversed: bool,
    marked_range: Option<Range<usize>>,
    pub command_hint: Option<&'static str>,
    last_layout: Option<TextLayout>,
    is_selecting: bool,
}

impl TextInput {
    fn left(&mut self, _: &Left, window: &mut Window, cx: &mut Context<Self>) {
        if self.menu_filter && self.content.is_empty() {
            cx.emit(Edit::Collapse(false));
            return;
        }
        if self.table_cell && self.selected_range.is_empty() && self.cursor_offset() == 0 {
            cx.emit(Edit::Collapse(false));
            return;
        }
        if self.extended.is_some() {
            cx.emit(Edit::Collapse(false));
            return;
        }
        if self.selected_range.is_empty() {
            self.move_to(self.previous_boundary(self.cursor_offset()), window, cx);
        } else {
            self.move_to(self.selected_range.start, window, cx)
        }
    }

    fn right(&mut self, _: &Right, window: &mut Window, cx: &mut Context<Self>) {
        if self.menu_filter && self.content.is_empty() {
            cx.emit(Edit::Collapse(true));
            return;
        }
        if self.table_cell
            && self.selected_range.is_empty()
            && self.cursor_offset() == self.content.len()
        {
            cx.emit(Edit::Collapse(true));
            return;
        }
        if self.extended.is_some() {
            cx.emit(Edit::Collapse(true));
            return;
        }
        if self.selected_range.is_empty() {
            self.move_to(self.next_boundary(self.selected_range.end), window, cx);
        } else {
            self.move_to(self.selected_range.end, window, cx)
        }
    }

    fn select_left(&mut self, _: &SelectLeft, window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.previous_boundary(self.cursor_offset()), window, cx);
    }

    fn select_right(&mut self, _: &SelectRight, window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.next_boundary(self.cursor_offset()), window, cx);
    }

    fn select_all(&mut self, _: &SelectAll, window: &mut Window, cx: &mut Context<Self>) {
        if !self.single
            && (self.extended.is_some() || self.selected_range == (0..self.content.len()))
        {
            cx.emit(Edit::SelectBlocks);
            return;
        }
        self.move_to(0, window, cx);
        self.select_to(self.content.len(), window, cx)
    }

    fn home(&mut self, _: &Home, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(0, window, cx);
    }

    fn end(&mut self, _: &End, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.content.len(), window, cx);
    }

    fn backspace(&mut self, _: &Backspace, window: &mut Window, cx: &mut Context<Self>) {
        if self.extended.is_some() {
            cx.emit(Edit::SpanReplace(String::new(), Marks::default()));
            return;
        }
        if self.selected_range.is_empty() {
            let prev = self.previous_boundary(self.cursor_offset());
            if self.cursor_offset() == prev {
                cx.emit(Edit::Merge);
                return;
            }
            self.select_to(prev, window, cx)
        }
        self.replace_text_in_range(None, "", window, cx)
    }

    fn delete(&mut self, _: &Delete, window: &mut Window, cx: &mut Context<Self>) {
        if self.extended.is_some() {
            cx.emit(Edit::SpanReplace(String::new(), Marks::default()));
            return;
        }
        if self.selected_range.is_empty() {
            let next = self.next_boundary(self.cursor_offset());
            if self.cursor_offset() == next {
                if !self.single {
                    cx.emit(Edit::JoinNext)
                }
                return;
            }
            self.select_to(next, window, cx)
        }
        self.replace_text_in_range(None, "", window, cx)
    }

    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.focus_handle.focus(window, cx);
        self.is_selecting = true;
        window.request_virtual_keyboard();

        let index = self.index_for_mouse_position(event.position);
        if !event.modifiers.shift
            && let Some(layout) = &self.last_layout
        {
            for (start, mention) in self
                .marks
                .equations()
                .map(|(at, _)| (at, None))
                .chain(self.marks.mentions().map(|(at, m)| (at, Some(m.target))))
            {
                let Some(at) = layout.position_for_index(start) else {
                    continue;
                };
                let Some(end) = layout.position_for_index(start + '\u{fffc}'.len_utf8()) else {
                    continue;
                };
                let right = if end.y == at.y {
                    end.x
                } else {
                    layout.bounds().right()
                };
                if Bounds::new(at, size(right - at.x, layout.line_height()))
                    .contains(&event.position)
                {
                    self.is_selecting = false;
                    if let Some(target) = mention {
                        cx.emit(Edit::Mention(target, event.modifiers.control, start));
                    } else {
                        cx.emit(Edit::Equation(start));
                    }
                    return;
                }
            }
        }
        if event.modifiers.control
            && let Some((_, url)) = self.marks.link_at(index)
        {
            self.is_selecting = false;
            cx.emit(Edit::FollowLink(url));
            return;
        }
        if event.click_count >= 3 {
            self.move_to(0, window, cx);
            self.select_to(self.content.len(), window, cx);
            self.is_selecting = false;
        } else if event.click_count == 2 {
            let range = self
                .content
                .split_word_bound_indices()
                .find(|(start, word)| index < start + word.len())
                .map(|(start, word)| start..start + word.len())
                .unwrap_or(index..index);
            self.move_to(range.start, window, cx);
            self.select_to(range.end, window, cx);
            self.is_selecting = false;
        } else if event.modifiers.shift {
            self.select_to(self.index_for_mouse_position(event.position), window, cx);
        } else {
            self.move_to(index, window, cx);
            if !self.single {
                cx.emit(Edit::PointerStart(index))
            }
        }
    }

    fn on_mouse_up(&mut self, event: &MouseUpEvent, _window: &mut Window, cx: &mut Context<Self>) {
        if self.is_selecting
            && self.selected_range.is_empty()
            && self.extended.is_none()
            && !event.modifiers.shift
            && !event.modifiers.control
            && self
                .text_bounds()
                .is_some_and(|r| r.contains(&event.position))
            && let Some(&id) = self
                .marks
                .style_at(self.selected_range.start)
                .threads
                .iter()
                .find(|id| self.highlights.open.contains(id))
        {
            cx.emit(Edit::OpenThread(id));
        }
        self.is_selecting = false;
    }

    fn on_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.extended.is_none()
            && self.is_selecting
            && event.pressed_button == Some(MouseButton::Left)
        {
            self.select_to(self.index_for_mouse_position(event.position), window, cx);
        }
    }

    fn show_character_palette(
        &mut self,
        _: &ShowCharacterPalette,
        window: &mut Window,
        _: &mut Context<Self>,
    ) {
        window.show_character_palette();
    }

    fn paste(&mut self, _: &Paste, window: &mut Window, cx: &mut Context<Self>) {
        let Some(item) = crate::clipboard::read(cx) else {
            return;
        };
        if !self.single
            && self.code.is_none()
            && !self.composer
            && !self.table_cell
            && self.extended.is_none()
            && let Some(image) = item.entries().iter().find_map(|entry| match entry {
                ClipboardEntry::Image(image) => Some(image),
                _ => None,
            })
        {
            cx.emit(Edit::PasteImage(
                image.bytes.clone(),
                self.selected_range.clone(),
            ));
            return;
        }
        if let Some(text) = item.text() {
            let text = text.replace("\r\n", "\n").replace('\r', "\n");
            let rich = !self.single
                && self.code.is_none()
                && !self.composer
                && !(self.table_cell && text.contains(['\n', '\t']));
            let (text, copied) = if rich
                && let Some((raw, marks)) = item
                    .metadata()
                    .and_then(|s| Marks::from_clipboard(&text, s))
            {
                (raw, Some(marks))
            } else {
                (text, None)
            };
            if self.extended.is_some() {
                cx.emit(Edit::SpanReplace(text, copied.unwrap_or_default()));
                return;
            }
            if self.table_cell && text.contains(['\n', '\t']) {
                cx.emit(Edit::PasteLines(text, 0, Marks::default()));
            } else if self.code.is_some() || self.composer {
                self.replace_text_in_range(None, &text, window, cx);
            } else if !self.single && text.contains('\n') {
                let mut merged = self.content.to_string();
                merged.replace_range(self.selected_range.clone(), &text);
                let offset = text.rsplit_once('\n').unwrap().1.len();
                let mut marks = self.marks.clone();
                marks.replace(
                    self.selected_range.clone(),
                    text.len(),
                    copied.unwrap_or_default(),
                );
                cx.emit(Edit::PasteLines(merged, offset, marks));
            } else if !self.single && copied.is_some() {
                self.replace_marks(&self.selected_range.clone(), &text, copied);
                let range = self.selected_range.clone();
                self.commit(range, &text, window, cx);
            } else {
                self.replace_text_in_range(None, &text.replace('\n', " "), window, cx);
            }
        }
    }

    fn copy(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<Self>) {
        if self.extended.is_some() {
            cx.emit(Edit::SpanClipboard(false));
            return;
        }
        if !self.selected_range.is_empty() {
            crate::clipboard::write(
                cx,
                self.marks
                    .slice(self.selected_range.clone())
                    .clipboard(self.content[self.selected_range.clone()].to_string()),
            );
        }
    }
    fn cut(&mut self, _: &Cut, window: &mut Window, cx: &mut Context<Self>) {
        if self.extended.is_some() {
            cx.emit(Edit::SpanClipboard(true));
            return;
        }
        if !self.selected_range.is_empty() {
            crate::clipboard::write(
                cx,
                self.marks
                    .slice(self.selected_range.clone())
                    .clipboard(self.content[self.selected_range.clone()].to_string()),
            );
            self.replace_text_in_range(None, "", window, cx)
        }
    }

    fn move_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        self.selected_range = offset..offset;
        self.selection_reversed = false;
        self.typing = None;
        if !self.single {
            cx.emit(Edit::Selection)
        }
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify()
    }

    pub fn cursor_offset(&self) -> usize {
        if self.selection_reversed {
            self.selected_range.start
        } else {
            self.selected_range.end
        }
    }

    pub fn text_bounds(&self) -> Option<Bounds<Pixels>> {
        self.last_layout.as_ref().map(|l| l.bounds())
    }
    pub fn selection_anchor(&self) -> usize {
        if self.selection_reversed {
            self.selected_range.end
        } else {
            self.selected_range.start
        }
    }
    pub fn index_for_mouse_position(&self, position: Point<Pixels>) -> usize {
        if self.content.is_empty() {
            return 0;
        }

        let Some(layout) = self.last_layout.as_ref() else {
            return 0;
        };
        if layout.text() != self.content.as_ref() {
            return self.content.len();
        }
        layout
            .index_for_position(position)
            .unwrap_or_else(|i| i)
            .min(self.content.len())
    }

    fn select_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        if self.selection_reversed {
            self.selected_range.start = offset
        } else {
            self.selected_range.end = offset
        };
        if self.selected_range.end < self.selected_range.start {
            self.selection_reversed = !self.selection_reversed;
            self.selected_range = self.selected_range.end..self.selected_range.start;
        }
        self.typing = None;
        if !self.single {
            cx.emit(Edit::Selection)
        }
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify()
    }

    fn offset_from_utf16(&self, offset: usize) -> usize {
        let mut utf8_offset = 0;
        let mut utf16_count = 0;

        for ch in self.content.chars() {
            if utf16_count >= offset {
                break;
            }
            utf16_count += ch.len_utf16();
            utf8_offset += ch.len_utf8();
        }

        utf8_offset
    }

    fn offset_to_utf16(&self, offset: usize) -> usize {
        let mut utf16_offset = 0;
        let mut utf8_count = 0;

        for ch in self.content.chars() {
            if utf8_count >= offset {
                break;
            }
            utf8_count += ch.len_utf8();
            utf16_offset += ch.len_utf16();
        }

        utf16_offset
    }

    fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_to_utf16(range.start)..self.offset_to_utf16(range.end)
    }

    fn range_from_utf16(&self, range_utf16: &Range<usize>) -> Range<usize> {
        self.offset_from_utf16(range_utf16.start)..self.offset_from_utf16(range_utf16.end)
    }

    fn previous_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .rev()
            .find_map(|(idx, _)| (idx < offset).then_some(idx))
            .unwrap_or(0)
    }

    fn next_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .find_map(|(idx, _)| (idx > offset).then_some(idx))
            .unwrap_or(self.content.len())
    }
}

// HTML input maxlength counts UTF-16 code units. Preserve the remaining
// suffix when pasting or composing in the middle of a limited field.
fn limited_insertion<'a>(
    text: &str,
    range: &Range<usize>,
    insert: &'a str,
    max: Option<usize>,
) -> &'a str {
    let Some(max) = max else { return insert };
    let mut left = max.saturating_sub(
        text[..range.start].encode_utf16().count() + text[range.end..].encode_utf16().count(),
    );
    for (i, ch) in insert.char_indices() {
        if ch.len_utf16() > left {
            return &insert[..i];
        }
        left -= ch.len_utf16();
    }
    insert
}
impl EntityInputHandler for TextInput {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        actual_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.range_from_utf16(&range_utf16);
        actual_range.replace(self.range_to_utf16(&range));
        Some(self.content[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.range_to_utf16(&self.selected_range),
            reversed: self.selection_reversed,
        })
    }

    fn set_selected_text_range(
        &mut self,
        range_utf16: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selected_range = self.range_from_utf16(&range_utf16);
        self.selection_reversed = false;
        self.typing = None;
        if !self.single {
            cx.emit(Edit::Selection)
        }
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn text_length_utf16(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        Some(self.content.encode_utf16().count())
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.marked_range
            .as_ref()
            .map(|range| self.range_to_utf16(range))
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.marked_range = None;
        window.notify_text_input_changed(&self.focus_handle);
        cx.emit(Edit::Change);
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(extended) = &self.extended {
            let style = self.marks.style_at(extended.start);
            cx.emit(Edit::SpanReplace(
                new_text.to_string(),
                Marks::uniform(new_text.len(), style.for_typing()),
            ));
            return;
        }
        let range = range_utf16
            .as_ref()
            .map(|range_utf16| self.range_from_utf16(range_utf16))
            .or(self.marked_range.clone())
            .unwrap_or(self.selected_range.clone());

        let new_text = limited_insertion(&self.content, &range, new_text, self.max_utf16_len);
        self.replace_marks(&range, new_text, None);
        self.commit(range, new_text, window, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.converted = false;
        if self.extended.is_some() {
            self.replace_text_in_range(range_utf16, new_text, window, cx);
            return;
        }
        let range = range_utf16
            .as_ref()
            .map(|range_utf16| self.range_from_utf16(range_utf16))
            .or(self.marked_range.clone())
            .unwrap_or(self.selected_range.clone());

        let new_text = limited_insertion(&self.content, &range, new_text, self.max_utf16_len);
        self.replace_marks(&range, new_text, None);
        self.content =
            (self.content[0..range.start].to_owned() + new_text + &self.content[range.end..])
                .into();
        if !new_text.is_empty() {
            self.marked_range = Some(range.start..range.start + new_text.len());
        } else {
            self.marked_range = None;
        }
        let insertion_start_utf16 = self.offset_to_utf16(range.start);
        let inserted_length_utf16 = new_text.encode_utf16().count();
        self.selected_range = new_selected_range_utf16
            .map(|selected| {
                self.range_from_utf16(
                    &(insertion_start_utf16 + selected.start.min(inserted_length_utf16)
                        ..insertion_start_utf16 + selected.end.min(inserted_length_utf16)),
                )
            })
            .unwrap_or_else(|| range.start + new_text.len()..range.start + new_text.len());
        self.selection_reversed = false;

        window.notify_text_input_changed(&self.focus_handle);
        cx.emit(Edit::Change);
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let last_layout = self.last_layout.as_ref()?;
        if last_layout.text() != self.content.as_ref() {
            return None;
        }
        let range = self.range_from_utf16(&range_utf16);
        let start = last_layout.position_for_index(range.start)?;
        let end = last_layout.position_for_index(range.end)?;
        let width = if start.y == end.y {
            end.x - start.x
        } else {
            bounds.right() - start.x
        };
        Some(Bounds::new(start, size(width, last_layout.line_height())))
    }

    fn selection_bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<Bounds<Pixels>> {
        self.bounds_for_range(range_utf16, bounds, window, cx)
            .into_iter()
            .collect()
    }

    fn character_index_for_point(
        &mut self,
        point: gpui::Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        Some(self.offset_to_utf16(self.index_for_mouse_position(point)))
    }
}

impl TextInput {
    pub(crate) fn keep_deletion(
        &mut self,
        start: usize,
        removed: &str,
        marks: Marks,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let len = removed.len();
        self.marks.replace(start..start, len, marks);
        self.content = (self.content[..start].to_owned() + removed + &self.content[start..]).into();
        if self.selected_range.end > start || self.marked_range.is_some() {
            self.selected_range.start += len;
            self.selected_range.end += len;
        }
        if let Some(marked) = &mut self.marked_range {
            marked.start += len;
            marked.end += len;
        }
        self.last_layout = None;
        w.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }
    fn replace_marks(&mut self, range: &Range<usize>, new_text: &str, copied: Option<Marks>) {
        self.previous_selection = range.clone();
        self.find.clear();
        self.current_find = None;
        if self.single {
            return;
        }
        let inserted = copied.unwrap_or_else(|| {
            let style = self.typing.clone().unwrap_or_else(|| {
                if range.is_empty() {
                    self.marks.typing_style(range.start)
                } else {
                    self.marks.style_at(range.start)
                }
            });
            Marks::uniform(new_text.len(), style.for_typing())
        });
        self.marks.replace(range.clone(), new_text.len(), inserted);
    }
    fn commit(
        &mut self,
        range: Range<usize>,
        new_text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut value =
            self.content[..range.start].to_owned() + new_text + &self.content[range.end..];
        let mut end = range.start + new_text.len();
        self.converted = false;
        if !self.single
            && self.code.is_none()
            && range.is_empty()
            && new_text.len() == 1
            && self.marked_range.is_none()
            && let Some(cursor) = self.marks.close_delimiter(&mut value, end)
        {
            self.typing = Some(Inline::default());
            self.converted = true;
            end = cursor;
        }
        self.content = value.into();
        self.selected_range = end..end;
        self.selection_reversed = false;
        self.marked_range.take();
        window.notify_text_input_changed(&self.focus_handle);
        cx.emit(Edit::Change);
        cx.notify();
    }

    pub fn active(&self, format: Format) -> bool {
        if let Some(r) = &self.extended {
            return self.marks.active(r.clone(), format);
        }
        if let Some(style) = &self.typing {
            return style.enabled(format);
        }
        self.marks.active(self.selected_range.clone(), format)
    }
    pub fn format(&mut self, format: Format, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            let mut style = self
                .typing
                .take()
                .unwrap_or_else(|| self.marks.typing_style(self.cursor_offset()));
            style.set(format, !style.enabled(format));
            self.typing = Some(style);
        } else {
            self.marks.toggle(self.selected_range.clone(), format)
        }
        cx.notify()
    }
    pub fn select(&mut self, range: Range<usize>, w: &mut Window, cx: &mut Context<Self>) {
        let len = self.content.len();
        let start = self.content.floor_char_boundary(range.start.min(len));
        let end = self.content.floor_char_boundary(range.end.min(len));
        self.focus_at(start, w, cx);
        if end != start {
            self.select_to(end, w, cx)
        }
    }
    // Keep the document selection on the link while its title field owns focus.
    pub(crate) fn rename_link(&mut self, text: &str, w: &mut Window, cx: &mut Context<Self>) {
        self.replace_object(text, None, w, cx);
    }
    pub(crate) fn replace_object(
        &mut self,
        text: &str,
        formula: Option<String>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = self.selected_range.clone();
        let mut style = self.marks.style_at(range.start);
        style.mention = None;
        style.equation = formula;
        if style.equation.is_some() {
            style.link = None;
            style.code = false;
        }
        self.replace_marks(&range, text, Some(Marks::uniform(text.len(), style)));
        self.content =
            (self.content[..range.start].to_owned() + text + &self.content[range.end..]).into();
        self.selected_range = range.start..range.start + text.len();
        self.selection_reversed = false;
        self.converted = false;
        self.marked_range = None;
        self.typing = None;
        self.last_layout = None;
        w.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }
    pub fn comment_origin(&self) -> Option<Point<Pixels>> {
        let layout = self.last_layout.as_ref()?;
        let range = self.extended.as_ref().unwrap_or(&self.selected_range);
        let start = self.selection_origin()?;
        let end = layout.position_for_index(range.end)?;
        let x = if start.y == end.y {
            (start.x + end.x) / 2.
        } else {
            layout.bounds().center().x
        };
        Some(point(x, end.y + layout.line_height()))
    }
    pub fn composing(&self) -> bool {
        self.marked_range.is_some()
    }

    pub fn command_bounds(&self, index: usize) -> Option<Bounds<Pixels>> {
        let layout = self.last_layout.as_ref()?;
        let origin = layout.position_for_index(index)?;
        Some(Bounds::new(origin, size(px(0.), layout.line_height())))
    }
    pub fn selection_origin(&self) -> Option<Point<Pixels>> {
        let layout = self.last_layout.as_ref()?;
        if layout.text() != self.content.as_ref() {
            return None;
        }
        layout.position_for_index(self.extended.as_ref().unwrap_or(&self.selected_range).start)
    }
    pub fn placeholder(&mut self, label: impl Into<SharedString>) {
        self.placeholder = label.into()
    }
    pub fn menu_input(placeholder: impl Into<SharedString>, cx: &mut Context<Self>) -> Self {
        let mut field = Self::new(String::new(), placeholder, true, cx);
        field.horizontal = Some(ScrollHandle::new());
        field
    }
    pub fn new(
        content: String,
        placeholder: impl Into<SharedString>,
        single: bool,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            focus_handle: cx.focus_handle(),
            horizontal: None,
            masked: false,
            code: None,
            table_cell: false,
            menu_filter: false,
            composer: false,
            newline_on_enter: false,
            max_utf16_len: None,
            painted: None,
            tokens: Vec::new(),
            paint_task: None,
            content: content.into(),
            placeholder: placeholder.into(),
            marks: Marks::default(),
            highlights: Default::default(),
            find: Vec::new(),
            current_find: None,
            extended: None,
            converted: false,
            previous_selection: 0..0,
            typing: None,
            selected_range: 0..0,
            selection_reversed: false,
            marked_range: None,
            command_hint: None,
            last_layout: None,
            is_selecting: false,
            single,
        }
    }

    pub fn focus_at(&mut self, offset: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.focus_handle.focus(window, cx);
        self.move_to(offset.min(self.content.len()), window, cx);
    }

    pub fn set(&mut self, text: String, window: &mut Window, cx: &mut Context<Self>) {
        self.content = text.into();
        self.marks = Default::default();
        self.find.clear();
        self.marked_range = None;
        self.last_layout = None;
        self.move_to(self.content.len(), window, cx);
        window.notify_text_input_changed(&self.focus_handle);
    }

    pub fn code_tab(&mut self, out: bool, w: &mut Window, cx: &mut Context<Self>) {
        let sel = self.selected_range.clone();
        let start = self.content[..sel.start].rfind('\n').map_or(0, |p| p + 1);
        let indent = " ".repeat(crate::reference::CODE_TAB as usize);
        if !out && sel.is_empty() {
            self.replace_text_in_range(None, &indent, w, cx);
            return;
        }
        let mut changed = String::new();
        for line in self.content[start..sel.end].split_inclusive('\n') {
            if out {
                let spaces = line.len() - line.trim_start_matches(' ').len();
                changed.push_str(
                    line.strip_prefix('\t')
                        .unwrap_or(&line[spaces.min(indent.len())..]),
                );
            } else {
                changed.push_str(&indent);
                changed.push_str(line)
            }
        }
        let end = start + changed.len();
        let range = self.range_to_utf16(&(start..sel.end));
        self.replace_text_in_range(Some(range), &changed, w, cx);
        if !sel.is_empty() {
            self.select(start..end, w, cx)
        }
    }
    fn enter(&mut self, _: &Enter, _window: &mut Window, cx: &mut Context<Self>) {
        if self.extended.is_some() {
            cx.emit(Edit::SpanReplace("\n".into(), Marks::default()));
            return;
        }
        if self.composer && self.newline_on_enter {
            self.replace_text_in_range(None, "\n", _window, cx);
            return;
        }
        if self.single {
            cx.emit(Edit::Submit);
            return;
        }
        if self.code.is_some() {
            let value = crate::code::indentation(&self.content, self.selected_range.start);
            self.replace_text_in_range(None, &value, _window, cx);
            return;
        }
        cx.emit(Edit::Split(self.selected_range.clone()));
    }

    fn extend_line(&mut self, dir: isize, window: &Window, cx: &mut Context<Self>) {
        if self.single {
            self.select_to(if dir < 0 { 0 } else { self.content.len() }, window, cx);
            return;
        }
        if self.extended.is_none()
            && let Some(layout) = self.last_layout.as_ref()
            && !self.content.is_empty()
            && let Some(mut p) = layout.position_for_index(self.cursor_offset())
        {
            p.y += layout.line_height() * (dir as f32 + 0.5);
            if p.y >= layout.bounds().top() && p.y < layout.bounds().bottom() {
                self.select_to(self.index_for_mouse_position(p), window, cx);
                return;
            }
        }
        cx.emit(Edit::Extend(dir));
    }
    fn vertical(&mut self, dir: isize, window: &Window, cx: &mut Context<Self>) {
        if self.command_hint.is_none()
            && let Some(layout) = &self.last_layout
            && !self.content.is_empty()
            && let Some(mut p) = layout.position_for_index(self.cursor_offset())
        {
            p.y += layout.line_height() * (dir as f32 + 0.5);
            if p.y >= layout.bounds().top() && p.y < layout.bounds().bottom() {
                self.move_to(self.index_for_mouse_position(p), window, cx);
                return;
            }
        }
        cx.emit(Edit::Step(dir));
    }
}

impl Render for TextInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(code) = &self.code
            && self
                .painted
                .as_ref()
                .is_none_or(|(s, l)| *s != self.content || *l != code.language)
        {
            let text = self.content.clone();
            let lang = code.language.clone();
            self.painted = Some((text.clone(), lang.clone()));
            self.tokens.clear();
            let parse = cx
                .background_executor()
                .spawn(async move { crate::code::highlights(&lang, &text) });
            self.paint_task = Some(cx.spawn(async move |weak, cx| {
                let tokens = parse.await;
                let _ = weak.update(cx, |field, cx| {
                    field.tokens = tokens;
                    cx.notify()
                });
            }));
        }
        let focused = self.focus_handle.is_focused(window);
        let empty = self.content.is_empty();
        let display = if empty && !focused && !self.single {
            " ".into()
        } else if empty {
            self.command_hint
                .map(SharedString::from)
                .unwrap_or_else(|| self.placeholder.clone())
        } else if self.masked {
            // OAuth client secrets use printable ASCII. Keeping one visible
            // mask glyph per byte preserves the input offsets and caret math.
            "*".repeat(self.content.len()).into()
        } else {
            self.content.clone()
        };
        let text = if empty {
            let len = display.len();
            StyledText::new(display).with_highlights([(
                0..len,
                HighlightStyle {
                    color: Some(rgb(0x666461).into()),
                    ..Default::default()
                },
            )])
        } else {
            let owner = window.root::<crate::Nori>().flatten();
            let link = owner
                .as_ref()
                .and_then(|root| root.read(cx).hover.link_ink(&cx.entity()));
            self.marks.styled_tokens(
                display,
                self.extended
                    .clone()
                    .or_else(|| self.current_find.clone())
                    .or_else(|| {
                        (focused && !self.selected_range.is_empty())
                            .then(|| self.selected_range.clone())
                    }),
                self.marked_range.clone(),
                &self.find,
                crate::rich_text::Decorations {
                    tokens: &self.tokens,
                    threads: &self.highlights,
                    link,
                },
            )
        };
        let objects = crate::ui::equations::objects(&self.marks, &self.content, window);
        let mentions = crate::ui::mentions::objects(&self.marks, window, cx);
        let text = inline_widths(text, &objects, &mentions);
        let layout = text.layout().clone();
        let field = cx.entity();
        let caret = (focused && self.extended.is_none() && self.selected_range.is_empty())
            .then_some(self.cursor_offset());
        let completion = self
            .command_hint
            .filter(|s| !empty && !s.is_empty() && caret == Some(self.content.len()))
            .map(|hint| {
                let style = window.text_style();
                let mut run = style.to_run(hint.len());
                run.color = rgb(0x666461).into();
                window.text_system().shape_line(
                    hint.into(),
                    style.font_size.to_pixels(window.rem_size()),
                    &[run],
                    None,
                )
            });
        let horizontal = self.horizontal.clone();
        let hover_layout = layout.clone();
        let token_layout = layout.clone();
        let overlay = canvas(
            move |_, w, cx| crate::ui::mentions::place(mentions, &token_layout, w, cx),
            move |bounds, mut mentions, window, cx| {
                for mention in &mut mentions {
                    mention.paint(window, cx);
                }
                let handle = field.read(cx).focus_handle.clone();
                window.handle_input(&handle, ElementInputHandler::new(bounds, field.clone()), cx);
                for item in &objects {
                    item.paint(&layout, window);
                }
                if let Some(index) = caret {
                    let mut pos = layout.position_for_index(index).unwrap_or(bounds.origin);
                    // Use the actual glyph positions, including ligatures and IME text.
                    if let Some(view) = &horizontal {
                        let viewport = view.bounds();
                        let right = (viewport.right() - px(2.)).max(viewport.left());
                        let dx = pos.x.clamp(viewport.left(), right) - pos.x;
                        let offset = view.offset();
                        let x = (offset.x + dx).clamp(-view.max_offset().x.max(px(0.)), px(0.));
                        if (offset.x - x).abs() > px(0.5 / window.scale_factor()) {
                            view.set_offset(point(x, px(0.)));
                            window.request_animation_frame();
                        }
                    }
                    if let Some(line) = completion {
                        let _ = line.paint(
                            pos,
                            layout.line_height(),
                            TextAlign::Left,
                            None,
                            window,
                            cx,
                        );
                    }
                    pos.y += px(2.);
                    window.paint_quad(fill(
                        Bounds::new(pos, size(px(1.4), layout.line_height() - px(4.))),
                        rgb(0xf0efed),
                    ));
                }
                field.update(cx, |input, _| input.last_layout = Some(layout));
            },
        )
        .absolute()
        .inset_0();
        let body = div()
            .relative()
            .when(self.code.as_ref().is_some_and(|code| !code.wrap), |el| {
                el.whitespace_nowrap()
            })
            .w_full()
            .min_w_0()
            .on_action(cx.listener(Self::enter))
            .on_action(cx.listener(|this, _: &Up, w, cx| this.vertical(-1, w, cx)))
            .on_action(cx.listener(|this, _: &Down, w, cx| this.vertical(1, w, cx)))
            .key_context("TextInput")
            .track_focus(&self.focus_handle(cx))
            .cursor(CursorStyle::IBeam)
            .on_action(cx.listener(Self::backspace))
            .on_action(cx.listener(Self::delete))
            .on_action(cx.listener(Self::left))
            .on_action(cx.listener(Self::right))
            .on_action(cx.listener(Self::select_left))
            .on_action(cx.listener(Self::select_right))
            .on_action(cx.listener(Self::select_all))
            .on_action(cx.listener(|s, _: &SelectUp, w, cx| s.extend_line(-1, w, cx)))
            .on_action(cx.listener(|s, _: &SelectDown, w, cx| s.extend_line(1, w, cx)))
            .on_action(cx.listener(|s, _: &SoftBreak, w, cx| {
                if s.table_cell {
                    cx.emit(Edit::Submit)
                } else if s.single && !s.composer {
                    cx.emit(Edit::Step(-1))
                } else {
                    s.replace_text_in_range(None, "\n", w, cx)
                }
            }))
            .on_action(cx.listener(Self::home))
            .on_action(cx.listener(Self::end))
            .on_action(cx.listener(Self::show_character_palette))
            .on_action(cx.listener(Self::paste))
            .on_action(cx.listener(Self::cut))
            .on_action(cx.listener(Self::copy))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .child(text)
            .child(overlay);
        let body = crate::ui::hover::watch(body, hover_layout, &self.marks, Some(cx.entity()));
        if let Some(view) = &self.horizontal {
            return div()
                .id("menu-input-scroll")
                .w_full()
                .min_w_0()
                .flex()
                .whitespace_nowrap()
                .overflow_x_scroll()
                .track_scroll(view)
                .child(body.w_auto().min_w_full().flex_shrink_0().pr(px(2.)))
                .into_any_element();
        }
        body.into_any_element()
    }
}

fn inline_widths(
    text: StyledText,
    equations: &[crate::ui::equations::Object],
    mentions: &[crate::ui::mentions::Object],
) -> StyledText {
    if equations.is_empty() && mentions.is_empty() {
        return text;
    }
    let mut widths = equations
        .iter()
        .map(|item| (item.start, item.width))
        .chain(mentions.iter().map(|item| (item.start, item.width)))
        .collect::<Vec<_>>();
    widths.sort_unstable_by_key(|&(start, _)| start);
    text.with_inline_widths(widths)
}

/// Locked pages and trash previews still need the same object advances as
/// editable text. This path never attaches an input handler.
#[derive(IntoElement)]
pub(crate) struct ReadOnly {
    text: SharedString,
    marks: Marks,
    styled: StyledText,
}
impl ReadOnly {
    pub fn new(text: &str, marks: &Marks, highlights: &crate::discussion::Highlights) -> Self {
        let text: SharedString = text.to_string().into();
        Self {
            styled: marks.styled(text.clone(), None, None, &[], highlights),
            text,
            marks: marks.clone(),
        }
    }
}
impl RenderOnce for ReadOnly {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let equations = crate::ui::equations::objects(&self.marks, &self.text, w);
        let mentions = crate::ui::mentions::objects(&self.marks, w, cx);
        if equations.is_empty() && mentions.is_empty() && !self.marks.has_destinations() {
            return self.styled.into_any_element();
        }
        let text = inline_widths(self.styled, &equations, &mentions);
        let layout = text.layout().clone();
        let hover_layout = layout.clone();
        let measure = layout.clone();
        let overlay = canvas(
            move |_, w, cx| crate::ui::mentions::place(mentions, &measure, w, cx),
            move |_, mut tokens, w, cx| {
                for token in &mut tokens {
                    token.paint(w, cx);
                }
                for formula in &equations {
                    formula.paint(&layout, w);
                }
            },
        )
        .absolute()
        .inset_0();
        let body = div().w_full().relative().child(text).child(overlay);
        crate::ui::hover::watch(body, hover_layout, &self.marks, None).into_any_element()
    }
}

impl Focusable for TextInput {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

#[cfg(test)]
mod input_length_tests {
    use super::limited_insertion;
    #[test]
    fn name_limit_preserves_multibyte_characters_and_selection() {
        let text = "a🦀q";
        assert_eq!(limited_insertion(text, &(1..5), "🦜z", Some(4)), "🦜");
        assert_eq!(limited_insertion(text, &(1..1), "🦜", Some(5)), "");
        assert_eq!(limited_insertion(text, &(1..1), "ñ🦜", Some(5)), "ñ");
        assert_eq!(limited_insertion(text, &(1..1), "🦜", None), "🦜");
    }
}
