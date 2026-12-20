use super::*;
use crate::history::{Cursor, History};
use crate::reference::*;
use crate::rich_text::Format;
use std::{collections::HashMap, time::Duration};

#[derive(Default)]
pub(crate) struct SelectionBar {
    pub field: Option<usize>,
    pub visible: bool,
    pub layer: ui::PopupLayer<usize>,
    pub palette: ui::PopupLayer<usize>,
    pub strip: ScrollHandle,
    pub turn: ScrollHandle,
    pub link: ScrollHandle,
    pub bold: ScrollHandle,
    pub comment: ScrollHandle,
    pub react: ScrollHandle,
    pub equation: ScrollHandle,
    pub suggest: ScrollHandle,
    pub more: ScrollHandle,
    pub color_cursor: Option<usize>,
    pub colors: bool,
    pub color_button: ScrollHandle,
    pub color_menu: ScrollHandle,
    pub recent: Vec<crate::block::Color>,
    pub anchor: Option<Point<Pixels>>,
    pub request: Option<Task<()>>,
}
impl SelectionBar {
    pub fn hide(&mut self) {
        self.request = None;
        self.visible = false;
        self.colors = false;
        self.color_cursor = None;
    }
}

#[derive(Default)]
pub(crate) struct Editor {
    pub suggesting: bool,
    pub suggest_fade: Tween,
    pub callouts: HashMap<crate::block::BlockId, gpui::ScrollHandle>,
    pub gutter_hover: Option<usize>,
    // Visible last row -> closing frames with cumulative bottom insets, outermost first.
    pub frame_ends: HashMap<usize, Vec<(usize, f32)>>,
    pub drop_line: Option<(usize, crate::tree::Placement)>,
    pub gutter_fades: HashMap<usize, Tween>,
    pub code_hover: Option<usize>,
    pub code_fades: HashMap<usize, Tween>,
    pub toggles: HashMap<(usize, usize), Tween>,
    pub pointer: Option<(usize, usize)>,
    pub multi: Option<crate::selection::Selection>,
    pub history: HashMap<usize, History>,
    pub previous: Option<Cursor>,
    pub typed: bool,
    pub query: Option<crate::slash::QueryEdit>,
    pub replay: bool,
    pub bar: SelectionBar,
    pub link_field: Option<usize>,
    pub halo: Option<crate::block::BlockId>,
    pub clear_halo: Option<Task<()>>,
    pub find: crate::find::Find,
}

pub(crate) fn editor_command(key: &str, mods: Modifiers) -> Option<&'static str> {
    if !mods.control && !mods.alt && key != "tab" {
        return None;
    }
    let shortcut = format!(
        "{}{}{}{}",
        if mods.control { "ctrl+" } else { "" },
        if mods.alt { "alt+" } else { "" },
        if mods.shift { "shift+" } else { "" },
        key
    );
    if shortcut == BLOCK_LINK_KEY {
        return Some("copyLinkToBlock");
    }
    EDITOR_KEYS
        .iter()
        .find(|(s, _)| *s == shortcut)
        .map(|(_, command)| *command)
}

impl Nori {
    pub(crate) fn toggle_task(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.trash_preview().is_some() {
            return;
        }
        let selection = self.editor_state.multi;
        if self.page_mut().toggle_tasks(index, selection) {
            self.editor_state.typed = false;
            self.page_mut().mark_edited();
            self.save(cx);
        }
    }

    pub(crate) fn focused_field(&self, w: &Window, cx: &App) -> Option<usize> {
        self.fields
            .iter()
            .position(|field| field.read(cx).focus_handle(cx).is_focused(w))
    }

    pub(crate) fn record_change(&mut self, cx: &App) {
        let id = self.id();
        let before = self.editor_state.previous.take();
        let typing = std::mem::take(&mut self.editor_state.typed);
        let query = self.editor_state.query.take();
        if std::mem::take(&mut self.editor_state.replay) {
            return;
        }
        let Some(old) = self.shared.read(cx).pages.get(id) else {
            return;
        };
        let new = &self.workspace.pages[id];
        if !old.children().eq(new.children()) {
            self.editor_state.history.remove(&id);
            return;
        }
        if old.title == new.title && old.blocks == new.blocks {
            return;
        }
        let cell = self.editor_state.history.get(&id).and_then(|h| h.next_cell);
        let after = before.as_ref().and_then(|(i, _)| {
            cell.and_then(|at| self.tables.field(at))
                .or_else(|| self.fields.get(*i))
                .map(|f| (*i, f.read(cx).selected_range.clone()))
        });
        let history = self.editor_state.history.entry(id).or_default();
        if let Some(query) = query {
            history.record_query(query, old, new, before, after);
        } else {
            history.record(old, new, before, after, typing);
        }
    }

    pub(crate) fn history_step(&mut self, redo: bool, w: &mut Window, cx: &mut Context<Self>) {
        if self.page().locked {
            return;
        }
        let id = self.id();
        let Some(history) = self.editor_state.history.get_mut(&id) else {
            return;
        };
        let cell = history.target_cell(redo);
        if let Some((index, range)) = history.step(&mut self.workspace.pages[id], redo) {
            self.popup = None;
            self.rebuild(w, cx);
            let i = index.min(self.fields.len() - 1);
            self.scroll.scroll_to_item(i + 1);
            if let Some(at) = cell
                && let Some(input) = self.tables.field(at)
            {
                input.update(cx, |f, cx| f.select(range, w, cx));
            } else if i > 0
                && (!self.page().blocks[i - 1].has_field() || self.page().hidden_title(i - 1))
            {
                self.focus_field(i, 0, w, cx);
            } else {
                self.fields[i].update(cx, |input, cx| input.select(range, w, cx));
            }
            self.page_mut().mark_edited();
            self.editor_state.replay = true;
            self.save(cx);
        }
    }

    pub(crate) fn format_field(&self, i: usize) -> &Entity<TextInput> {
        self.tables
            .rich
            .filter(|at| at.block + 1 == i)
            .and_then(|at| self.tables.field(at))
            .unwrap_or(&self.fields[i])
    }
    pub(crate) fn selection_changed(&mut self, i: usize, w: &mut Window, cx: &mut Context<Self>) {
        if i == 0 || !self.format_field(i).read(cx).focus_handle(cx).is_focused(w) {
            return;
        }
        self.editor_state.bar.hide();
        if self.popup.is_none()
            && !self.page().locked
            && (self.editor_state.multi.is_some()
                || !self.format_field(i).read(cx).selected_range.is_empty())
        {
            let timer = cx
                .background_executor()
                .timer(Duration::from_millis(FORMAT_DELAY as u64));
            self.editor_state.bar.request = Some(cx.spawn_in(w, async move |weak, cx| {
                timer.await;
                let _ = cx.update(|w, cx| {
                    weak.update(cx, |s, cx| {
                        if s.popup.is_none()
                            && i < s.fields.len()
                            && s.format_field(i).read(cx).focus_handle(cx).is_focused(w)
                            && (s.editor_state.multi.is_some()
                                || !s.format_field(i).read(cx).selected_range.is_empty())
                        {
                            s.editor_state.bar.field = Some(i);
                            s.editor_state.bar.anchor =
                                s.format_field(i).read(cx).selection_origin();
                            s.editor_state.bar.visible = true;
                            cx.notify()
                        }
                    })
                });
            }));
        }
        cx.notify()
    }

    pub(crate) fn format_text(&mut self, i: usize, f: Format, cx: &mut Context<Self>) {
        if i == 0 || self.page().locked || i >= self.fields.len() {
            return;
        }
        if let Some(color) = crate::block::Color::from_format(f) {
            self.workspace.remember_color(color);
        }
        if let Some(selection) = self.editor_state.multi {
            self.format_selection(selection, f, cx);
            return;
        }
        self.format_field(i)
            .update(cx, |field, cx| field.format(f, cx));
        self.commit_marks(i, cx)
    }

    pub(crate) fn commit_marks(&mut self, i: usize, cx: &mut Context<Self>) {
        if let Some(at) = self.tables.rich.filter(|at| at.block + 1 == i) {
            self.sync_cell(at, false, cx);
            return;
        }
        let field = self.format_field(i).read(cx);
        self.editor_state.previous = Some((i, field.selected_range.clone()));
        let marks = field.marks.clone();
        if marks != self.page().blocks[i - 1].marks {
            self.page_mut().blocks[i - 1].marks = marks;
            self.page_mut().mark_edited();
            self.save(cx);
        } else {
            self.editor_state.previous = None;
            cx.notify()
        }
    }
    pub(crate) fn follow_link(&mut self, url: &str, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(key) = crate::block::BlockId::parse(url) {
            self.visit_block(key, false, w, cx)
        } else if let Some(i) = url
            .strip_prefix("nori://local/page/")
            .and_then(|id| id.parse::<usize>().ok())
        {
            if self.workspace.pages.get(i).is_some_and(|p| !p.trashed) {
                self.open(i, false, w, cx)
            }
        } else if let Some(remote) = url.strip_prefix("https://www.notion.so/")
            && let Some(id) = self.workspace.local_target(remote)
        {
            self.open(id, false, w, cx)
        } else if valid_link(url) {
            cx.open_url(url)
        }
    }
    pub(crate) fn editor_keys(
        &mut self,
        key: &str,
        mods: Modifiers,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if key == "escape" && self.editor_state.bar.colors {
            self.editor_state.bar.colors = false;
            cx.notify();
            return true;
        }
        let command = editor_command(key, mods);
        if self.editor_state.find.open && key == "escape" {
            self.escape_find(w, cx);
            return true;
        }
        if matches!(command, Some("search" | "toggleInPageFindReplace")) {
            self.open_find(command == Some("toggleInPageFindReplace"), w, cx);
            return true;
        }
        if self.editor_state.find.open && mods.control && key == "g" {
            self.next_match(if mods.shift { -1 } else { 1 }, cx);
            return true;
        }
        if self.editor_state.find.open && key == "tab" {
            self.flush_find(cx);
            let target = if self.find_query.read(cx).focus_handle(cx).is_focused(w)
                && self.editor_state.find.replace
            {
                &self.replace_query
            } else {
                &self.find_query
            };
            target.read(cx).focus_handle(cx).focus(w, cx);
            return true;
        }
        let field = self.focused_field(w, cx);
        if command == Some("copyLinkToBlock")
            && self.popup.is_none()
            && let Some(i) = self
                .focused_cell(w, cx)
                .map(|c| c.block)
                .or_else(|| field?.checked_sub(1))
        {
            self.copy_block_link(i, w, cx);
            return true;
        }
        if command == Some("commandSlash") && !self.page().locked && !self.editor_state.find.open {
            let position = if let Some(cell) = self.focused_cell(w, cx) {
                self.tables
                    .field(cell)
                    .unwrap()
                    .read(cx)
                    .text_bounds()
                    .map(|b| (cell.block, b.bottom_left()))
            } else {
                field.filter(|i| *i > 0).and_then(|i| {
                    self.fields[i]
                        .read(cx)
                        .text_bounds()
                        .map(|b| (i - 1, b.bottom_left()))
                })
            };
            if let Some((index, origin)) = position {
                self.open_block_menu(index, origin, w, cx);
                return true;
            }
        }
        if matches!(command, Some("undo" | "redo")) && !self.editor_state.find.open {
            self.history_step(command == Some("redo"), w, cx);
            return true;
        }
        if command == Some("toggleAllToggles") {
            self.fold(0, true, false, w, cx);
            return true;
        }
        let Some(i) = field.filter(|&i| i > 0) else {
            return false;
        };
        if key == "escape" && self.editor_state.multi.is_some() {
            self.clear_selection(cx);
            return true;
        }
        if key == "escape" && self.editor_state.bar.visible {
            self.editor_state.bar.hide();
            return true;
        }
        let Some(command) = command else { return false };
        let format = match command {
            "commandEnter" => {
                match self.page().blocks[i - 1].kind {
                    _ if self.page().blocks[i - 1].toggle_open().is_some() => {
                        self.fold(i - 1, false, false, w, cx)
                    }
                    Kind::Todo(_) if !self.page().locked => self.toggle_task(i - 1, cx),
                    _ => return false,
                }
                return true;
            }
            "tab" | "untab" => {
                if self.page().blocks[i - 1].kind == Kind::Code && !self.page().locked {
                    self.fields[i].update(cx, |f, cx| f.code_tab(command == "untab", w, cx));
                } else {
                    self.change_indent(i, command == "untab", w, cx);
                }
                return true;
            }
            "toggleBold" => Format::Bold,
            "toggleItalics" => Format::Italic,
            "toggleUnderline" => Format::Underline,
            "toggleStrike" => Format::Strike,
            "toggleCode" => Format::Code,
            "clearTextFormat" => Format::Clear,
            "toggleHighlight" => {
                let color = self.workspace.last_color();
                if self.editor_state.multi.is_none()
                    && self.fields[i].read(cx).selected_range.is_empty()
                    && colorable(self.page().blocks[i - 1].kind)
                {
                    self.set_block_color(i, color, true, w, cx);
                    return true;
                }
                color.format()
            }
            "duplicate" | "moveUp" | "moveDown" => {
                let action = match command {
                    "duplicate" => "Duplicate",
                    "moveUp" => "Move up",
                    _ => "Move down",
                };
                if let Some(selection) = self.editor_state.multi {
                    self.group_action(selection, command, w, cx)
                } else {
                    self.apply_block_action(i, action, w, cx)
                }
                return true;
            }
            "openEquationMenu" => {
                if self.editor_state.multi.is_some() {
                    return false;
                }
                self.open_equation(i, None, w, cx);
                return true;
            }
            "openLinkMenuOrOpenSearch" => {
                if self.editor_state.multi.is_some() {
                    return false;
                }
                let field = self.fields[i].read(cx);
                if field.selected_range.is_empty()
                    && field.marks.link_at(field.cursor_offset()).is_none()
                {
                    return false;
                }
                self.edit_link(i, w, cx);
                return true;
            }
            _ => return false,
        };
        self.format_text(i, format, cx);
        true
    }
}

pub(crate) fn valid_link(value: &str) -> bool {
    if value.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return false;
    }
    if crate::block::BlockId::parse(value).is_some() {
        return true;
    }
    if let Some(id) = value.strip_prefix("nori://local/page/") {
        return id.parse::<usize>().is_ok();
    }
    (value.starts_with("https://") || value.starts_with("http://"))
        && !value.contains('\\')
        && !value.starts_with("https:///")
        && !value.starts_with("http:///")
        && url::Url::parse(value).is_ok_and(|u| u.host().is_some())
}

#[cfg(test)]
mod tests {
    use super::{Modifiers, editor_command, valid_link};
    #[test]
    fn desktop_shortcuts() {
        let mut m = Modifiers {
            control: true,
            ..Default::default()
        };
        assert_eq!(editor_command("b", m), Some("toggleBold"));
        m.shift = true;
        assert_eq!(editor_command("z", m), Some("redo"));
        assert_eq!(editor_command("x", m), Some("toggleStrike"));
        m = Modifiers {
            alt: true,
            ..Default::default()
        };
        assert_eq!(editor_command("backspace", m), Some("undo"));
    }
    #[test]
    fn supported_links() {
        assert!(valid_link("https://example.org"));
        assert!(valid_link("nori://local/page/123"));
        assert!(!valid_link("nori://local/page/abc"));
        assert!(!valid_link("file://example"));
        for value in [
            "https://?",
            "https://#id",
            "https://:9",
            "https://example.com:wrong",
            "https:///a",
        ] {
            assert!(!valid_link(value), "{value}");
        }
        assert!(valid_link("https://example.com/?path=file:///example"));
    }
}
