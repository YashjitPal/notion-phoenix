use super::*;
use std::cmp::Reverse;

use crate::{block::Color, list::BlockStyle};

fn has_children(action: &str) -> bool {
    matches!(action, BLOCK_TURN | LIST_FORMAT | QUOTE_SIZE | TABLE_COLOR)
}

fn block_actions(kind: Kind) -> Vec<&'static str> {
    let mut actions = match kind {
        Kind::Table => vec![TABLE_FIT, TABLE_HEADER_ROW, TABLE_HEADER_COL],
        Kind::Divider | Kind::Contents | Kind::Equation | Kind::Breadcrumb => vec![],
        Kind::Numbered | Kind::Bullet => vec![BLOCK_TURN, LIST_FORMAT],
        Kind::Quote => vec![BLOCK_TURN, QUOTE_SIZE],
        Kind::Code => vec![BLOCK_TURN, CODE_COPY, CODE_WRAP, CODE_LANGUAGE],
        Kind::Callout => vec![BLOCK_TURN, CALLOUT_EDIT],
        _ => vec![BLOCK_TURN],
    };
    if colorable(kind) {
        actions.insert(1.min(actions.len()), TABLE_COLOR);
    }
    actions.extend(BLOCK_MANAGE);
    actions.push(THREAD_COMMENT);
    actions
}

// Keyboard scrolling and painting must count the same non-selectable separators.
fn section_start(options: &[&str], i: usize) -> bool {
    i > 0
        && (options[i] == THREAD_COMMENT
            || (BLOCK_MANAGE.contains(&options[i]) && !BLOCK_MANAGE.contains(&options[i - 1])))
}

fn item_position(options: &[&str], i: usize) -> usize {
    1 + i + (0..=i).filter(|&j| section_start(options, j)).count()
}
fn palette_heading(index: usize) -> Option<&'static str> {
    if index == 0 {
        Some(COLOR_LAST)
    } else if index == 1 {
        Some(COLOR_TEXT)
    } else if index == 1 + COLOR_NAMES.len() / 2 {
        Some(COLOR_BACK)
    } else {
        None
    }
}
pub(super) fn swatch(color: Color, selected: bool) -> Div {
    let (ink, border, strong, _) = crate::theme::swatch(color.tint().unwrap_or(0));
    row()
        .size(px(COLOR_SIZE))
        .flex_shrink_0()
        .justify_center()
        .rounded(px(COLOR_RADIUS))
        .border(px(if selected {
            COLOR_ACTIVE_BORDER
        } else {
            COLOR_BORDER
        }))
        .when(selected, |el| el.border_color(gpui::rgb(strong)))
        .when(!selected, |el| {
            el.border_color(gpui::rgba(border))
                .hover(|h| h.border(px(COLOR_ACTIVE_BORDER)))
        })
        .when_some(color.fill(), |el, fill| el.bg(rgb(fill)))
        .when(!color.background(), |el| {
            el.text_color(if color.tint().is_some() {
                gpui::rgb(ink)
            } else {
                rgb(TEXT)
            })
            .font_weight(FontWeight::MEDIUM)
            .text_size(px(COLOR_FONT))
            .line_height(px(COLOR_FONT))
            .child("A")
        })
}

const INSERT_COUNT: usize =
    BASIC_BLOCKS.len() + ADVANCED_BLOCKS.len() + INSERT_HEADINGS + INLINE_ACTIONS.len();

fn insert_caption(count: usize, index: usize) -> Option<&'static str> {
    let offset = count.checked_sub(INSERT_COUNT)?;
    match index.checked_sub(offset)? {
        0 if offset > 0 => Some(SLASH_BASIC),
        n if n == BASIC_BLOCKS.len() - 1 => Some(MEDIA_SECTION),
        n if n == BASIC_BLOCKS.len() => Some(ADVANCED_SECTION),
        n if n == INSERT_COUNT - INLINE_ACTIONS.len() => Some(INLINE_SECTION),
        _ => None,
    }
}

const DATABASES: [(&str, &str, Kind, &str); 8] = [
    (
        "Map view",
        "viewTable",
        Kind::Table,
        "map location coordinates database",
    ),
    (
        "Board view",
        "viewTable",
        Kind::Table,
        "board kanban database",
    ),
    ("List view", "viewTable", Kind::Table, "database list view"),
    (
        "Calendar view",
        "viewTable",
        Kind::Table,
        "calendar database month",
    ),
    (
        "Timeline view",
        "viewTable",
        Kind::Table,
        "timeline database date",
    ),
    (
        "Chart view",
        "viewTable",
        Kind::Table,
        "chart database counts",
    ),
    (
        "Database",
        "viewTable",
        Kind::Table,
        "inline database table",
    ),
    (
        "Gallery",
        "viewTable",
        Kind::Table,
        "database gallery cards",
    ),
];

fn block_definition(
    label: &str,
) -> Option<&'static (&'static str, &'static str, Kind, &'static str)> {
    BASIC_BLOCKS
        .iter()
        .chain(ADVANCED_BLOCKS)
        .chain(TOGGLE_HEADINGS)
        .chain(&DATABASES)
        .find(|item| item.0 == label)
}
fn is_toggle_heading(label: &str) -> bool {
    TOGGLE_HEADINGS.iter().any(|item| item.0 == label)
}
fn selected_kind(block: &Block, label: &str) -> bool {
    block_definition(label).is_some_and(|item| {
        std::mem::discriminant(&item.2) == std::mem::discriminant(&block.kind)
            && (!block.kind.is_heading()
                || is_toggle_heading(label) == block.toggle_open().is_some())
    })
}

fn score(count: u64, seconds: u64) -> u64 {
    let weight = SLASH_WEIGHTS
        .iter()
        .find(|(hours, _)| seconds <= hours * 3600)
        .map_or(SLASH_FALLBACK, |x| x.1);
    count.saturating_mul(weight)
}
fn example(name: &str) -> Option<&'static str> {
    SLASH_SHORTCUTS
        .iter()
        .find(|item| item.0 == name)
        .map(|item| item.1)
}

fn command_score(q: &str, label: &str, keywords: &str, section: &str) -> Option<i64> {
    let shortcut = example(label).unwrap_or_default();
    let name = format!("{label} {keywords} {shortcut}");
    let search = format!("{name} {section} {name}").to_lowercase();
    crate::page_menu::score(q, &search).filter(|&rank| rank >= MATCH_MIN)
}

impl Nori {
    fn command_caption(&self, options: &[&str], index: usize) -> Option<&'static str> {
        if !self.slash.query.is_empty() {
            return (index == 0).then_some(SLASH_FILTERED);
        }
        let count = options.len()
            - if options.last() == COLOR_NAMES.last() {
                COLOR_NAMES.len()
            } else {
                0
            };
        if index >= count {
            return palette_heading(1 + index - count);
        }
        let extra = if options[..count].contains(&"Database") {
            DATABASES.len()
        } else {
            0
        };
        let start = count.saturating_sub(INLINE_ACTIONS.len() + extra);
        if extra > 0 && index == start {
            return Some("Databases");
        }
        if extra > 0 && index > start && index < start + extra {
            return None;
        }
        let index = if index >= start + extra {
            index - extra
        } else {
            index
        };
        let count = count - extra;
        if index == 0 {
            return Some(if count > INSERT_COUNT {
                SLASH_SUGGESTED
            } else {
                SLASH_BASIC
            });
        }
        insert_caption(count, index)
    }
    pub(crate) fn block_options(&self, field: usize, cx: &App) -> Vec<&'static str> {
        if matches!(self.popup, Some(Popup::Block(_) | Popup::BlockSub(..))) {
            let q = self.action_query.read(cx).content.trim();
            let block = &self.page().blocks[field - 1];
            let mut options = if block.media_kind().is_some() {
                let link = self.workspace.notion.get(&self.id());
                attachments::options(block, link.is_some())
            } else {
                block_actions(block.kind)
            };
            if block.kind == Kind::Callout
                && block.callout_symbol().is_empty()
                && let Some(entry) = options.iter_mut().find(|name| **name == CALLOUT_EDIT)
            {
                *entry = CALLOUT_ADD;
            }
            if !q.is_empty() {
                if options.contains(&BLOCK_MOVE) {
                    let (up, down) = self.page().sibling_moves(field - 1);
                    if up {
                        options.push("Move up");
                    }
                    if down {
                        options.push("Move down");
                    }
                }
                let q = q.strip_prefix('/').unwrap_or(q).to_lowercase();
                if !q.is_empty() {
                    let mut ranked = Vec::new();
                    for item in options {
                        let nested = has_children(item);
                        let choices = if nested {
                            self.sub_options(field, item)
                        } else {
                            vec![item]
                        };
                        for label in choices {
                            let section = if nested { item } else { "" };
                            let keywords = if label == COLOR_REPEAT {
                                COLOR_LAST
                            } else {
                                label
                            };
                            let title = format!("{keywords} {section} {label}").to_lowercase();
                            if let Some(rank) =
                                crate::page_menu::score(&q, &title).filter(|&n| n >= MATCH_MIN)
                            {
                                ranked.push((rank, label));
                            }
                        }
                    }
                    ranked.sort_by_key(|(rank, _)| Reverse(*rank));
                    options = ranked.into_iter().map(|(_, label)| label).collect();
                }
            }
            return options;
        }
        if self.popup == Some(Popup::Turn(field)) {
            return TURN_CHOICES.to_vec();
        }
        let Some(block) = self.page().blocks.get(field - 1) else {
            return vec![];
        };
        let q = self.slash.query.to_lowercase();
        let colors = !self.slash.add() && colorable(block.kind) && block.media_kind().is_none();
        let definitions = BASIC_BLOCKS
            .iter()
            .chain(ADVANCED_BLOCKS)
            .chain(&TOGGLE_HEADINGS[..INSERT_HEADINGS])
            .chain(
                DATABASES
                    .iter()
                    .filter(|_| !self.workspace.notion.contains_key(&self.id())),
            );
        if !q.is_empty() {
            let mut ranked = Vec::new();
            for &(name, _, kind, keywords) in definitions {
                let section = if is_toggle_heading(name)
                    || matches!(kind, Kind::Contents | Kind::Equation | Kind::Breadcrumb)
                {
                    ADVANCED_SECTION
                } else if kind == Kind::Code {
                    MEDIA_SECTION
                } else {
                    SLASH_BASIC
                };
                if let Some(rank) = command_score(&q, name, keywords, section) {
                    ranked.push((rank, name));
                }
            }
            for &(name, _, keywords) in INLINE_ACTIONS {
                if let Some(rank) = command_score(&q, name, keywords, INLINE_SECTION) {
                    ranked.push((rank, name));
                }
            }
            if colors {
                for (i, name) in COLOR_NAMES.into_iter().enumerate() {
                    let section = if i < COLOR_NAMES.len() / 2 {
                        COLOR_TEXT
                    } else {
                        COLOR_BACK
                    };
                    if let Some(rank) = command_score(&q, name, "", section) {
                        ranked.push((rank, name));
                    }
                }
            }
            ranked.sort_by_key(|(rank, _)| Reverse(*rank));
            return ranked.into_iter().map(|(_, name)| name).collect();
        }
        let mut options: Vec<_> = definitions.map(|item| item.0).collect();
        options.extend(INLINE_ACTIONS.iter().map(|item| item.0));
        if colors {
            options.extend(COLOR_NAMES);
        }
        if self.popup == Some(Popup::Slash(field)) {
            let now = workspace::now();
            let mut ranked: Vec<_> = self
                .workspace
                .commands
                .iter()
                .filter(|entry| options.contains(&entry.name.as_str()))
                .collect();
            ranked.sort_by_key(|item| Reverse(score(item.frequency, now.saturating_sub(item.at))));
            if ranked.len() >= SUGGESTIONS {
                let mut suggested: Vec<_> = ranked
                    .iter()
                    .take(SUGGESTIONS)
                    .filter_map(|entry| options.iter().copied().find(|&name| entry.name == name))
                    .collect();
                suggested.append(&mut options);
                options = suggested;
            }
        }
        options
    }

    pub(crate) fn block_item_bounds(&self, field: usize, name: &str, cx: &App) -> Bounds<Pixels> {
        let options = self.block_options(field, cx);
        let item = options
            .iter()
            .position(|&label| label == name)
            .and_then(|index| {
                self.results_scroll
                    .bounds_for_item(item_position(&options, index))
            });
        if let Some(mut bounds) = item {
            bounds.origin += self.results_scroll.offset();
            bounds
        } else {
            Bounds::new(self.menu_anchor, Size::default())
        }
    }

    fn sub_options(&self, field: usize, action: &str) -> Vec<&'static str> {
        if action == BLOCK_TURN {
            TURN_CHOICES.to_vec()
        } else if action == TABLE_COLOR {
            std::iter::once(COLOR_REPEAT).chain(COLOR_NAMES).collect()
        } else {
            BlockStyle::choices(self.page().blocks[field - 1].kind)
                .0
                .to_vec()
        }
    }

    fn hover_block(
        &mut self,
        field: usize,
        index: usize,
        name: &'static str,
        point: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        let state = &mut self.page_actions;
        let previous = state.last.replace(point);
        let open = matches!(self.popup, Some(Popup::BlockSub(..)));
        let opening = has_children(name);
        if self.popup == Some(Popup::BlockSub(field, name)) {
            state.cancel_hover();
            if self.selected != index {
                self.selected = index;
                cx.notify();
            }
            return;
        }
        if state.pending == Some((field, index)) {
            return;
        }
        let aiming = open
            && previous
                .is_some_and(|p| super::actions::on_path(p, point, self.action_scroll.bounds()));
        state.cancel_hover();
        if !aiming && !open && self.selected != index {
            self.selected = index;
            cx.notify();
        }
        if !open && !opening {
            return;
        }
        let delay = if aiming {
            EXTENSION_AIM_MS
        } else if opening {
            EXTENSION_OPEN_MS
        } else {
            EXTENSION_CLOSE_MS
        };
        let timer = cx
            .background_executor()
            .timer(std::time::Duration::from_millis(delay as u64));
        state.pending = Some((field, index));
        state.hover = Some(cx.spawn(async move |weak, cx| {
            timer.await;
            let _ = weak.update(cx, |s, cx| {
                if !matches!(s.popup,Some(Popup::Block(f)|Popup::BlockSub(f,_)) if f==field)
                    || s.page_actions.pending.take() != Some((field, index))
                    || s.block_options(field, cx).get(index) != Some(&name)
                {
                    return;
                }
                s.selected = index;
                if opening {
                    s.expand_block_menu(field, name, false, cx);
                } else {
                    s.popup = Some(Popup::Block(field));
                    s.action_index = None;
                    cx.notify();
                }
            });
        }));
    }

    fn expand_block_menu(
        &mut self,
        field: usize,
        action: &'static str,
        keyboard: bool,
        cx: &mut Context<Self>,
    ) {
        self.page_actions.cancel_hover();
        self.popup = Some(Popup::BlockSub(field, action));
        self.action_index = keyboard.then_some(0);
        self.action_scroll = ScrollHandle::new();
        cx.notify();
    }

    pub(crate) fn block_menu_key(
        &mut self,
        key: &str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if matches!(self.popup, Some(Popup::Block(_) | Popup::BlockSub(..))) {
            self.page_actions.cancel_hover();
        }
        match self.popup {
            Some(Popup::BlockSub(field, _)) if matches!(key, "escape" | "left") => {
                self.popup = Some(Popup::Block(field));
                self.action_index = None;
                self.action_query
                    .update(cx, |q, cx| q.focus_handle(cx).focus(w, cx));
                cx.notify();
                true
            }
            Some(Popup::Block(field) | Popup::BlockSub(field, _))
                if key == "right" && self.action_query.read(cx).content.is_empty() =>
            {
                if let Some(&action) = self.block_options(field, cx).get(self.selected)
                    && has_children(action)
                {
                    self.expand_block_menu(field, action, true, cx);
                    return true;
                }
                false
            }
            _ => false,
        }
    }

    pub(crate) fn block_input(
        &mut self,
        field: usize,
        event: &Edit,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if matches!(event, Edit::Change) && self.popup == Some(Popup::Slash(field)) {
            return false;
        }
        self.page_actions.cancel_hover();
        if let Some(Popup::BlockSub(_, action)) = self.popup {
            let options = self.sub_options(field, action);
            match event {
                Edit::Change => {
                    self.popup = Some(Popup::Block(field));
                    self.action_index = None;
                }
                Edit::Step(delta) if !options.is_empty() => {
                    let at = self
                        .action_index
                        .map_or(if *delta < 0 { options.len() - 1 } else { 0 }, |i| {
                            (i as isize + delta).rem_euclid(options.len() as isize) as usize
                        });
                    self.action_index = Some(at);
                    let headers = match action {
                        BLOCK_TURN => 0,
                        TABLE_COLOR => (0..=at).filter(|&i| palette_heading(i).is_some()).count(),
                        _ => 1,
                    };
                    self.action_scroll.scroll_to_item(at + headers);
                    cx.notify();
                    return true;
                }
                Edit::Submit | Edit::Split(_) if self.action_index.is_some() => {
                    if let Some(&name) = options.get(self.action_index.unwrap()) {
                        self.apply_block_action(field, name, w, cx);
                    }
                    return true;
                }
                _ => {}
            }
        }
        let options = self.block_options(field, cx);
        let slash = self.popup == Some(Popup::Slash(field));
        let count = options.len() + usize::from(slash);
        match event {
            Edit::Step(delta) if count > 0 => {
                self.selected =
                    (self.selected as isize + delta).rem_euclid(count as isize) as usize;
                if self.selected < options.len() {
                    let item = if self.popup == Some(Popup::Block(field)) {
                        item_position(&options, self.selected)
                    } else if slash {
                        let sections = (0..=self.selected)
                            .filter(|&i| self.command_caption(&options, i).is_some())
                            .count();
                        if self.selected == 0 {
                            0
                        } else {
                            self.selected + sections
                        }
                    } else {
                        self.selected + 1
                    };
                    self.results_scroll.scroll_to_item(item);
                }
            }
            Edit::Submit | Edit::Split(_) => {
                if let Some(&name) = options.get(self.selected) {
                    self.apply_block_action(field, name, w, cx);
                } else if slash {
                    self.popup = None;
                } else {
                    return false;
                }
            }
            Edit::Change if self.popup == Some(Popup::Block(field)) => self.selected = 0,
            _ => return false,
        }
        cx.notify();
        true
    }

    pub(crate) fn apply_block_action(
        &mut self,
        field: usize,
        name: &'static str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.page().locked || field == 0 || field > self.page().blocks.len() {
            return;
        }
        if DATABASES.iter().any(|item| item.0 == name)
            && self.workspace.notion.contains_key(&self.id())
        {
            return;
        }
        let slash = self.popup == Some(Popup::Slash(field));
        let math_origin = if slash && name == INSERT_MATH {
            self.command_anchor(field, cx).map(|mut origin| {
                if !self.slash.add() {
                    origin.origin.x += px(SLASH_SHIFT);
                }
                origin
            })
        } else {
            None
        };
        let field = if slash {
            let insert = block_definition(name).is_some_and(|item| item.2 != Kind::PageLink);
            self.accept_command(field, insert, w, cx)
        } else {
            field
        };
        let i = field - 1;
        self.page_actions.cancel_hover();
        if slash && INLINE_ACTIONS.iter().any(|entry| entry.0 == name) {
            self.workspace.record_command(name);
            if name != INSERT_MATH {
                self.start_inline_command(field, crate::mention::Mode::from_command(name), w, cx);
            } else {
                self.save(cx);
                // Restoring the pre-query field discards its measured layout.
                // Keep the original slash caret for the first popup frame.
                self.open_inline_at(field, None, math_origin, w, cx);
            }
            return;
        }
        if matches!(name, CALLOUT_EDIT | CALLOUT_ADD) {
            let key = self.page().blocks[i].key;
            let bounds = self.block_item_bounds(field, name, cx);
            self.pick_callout_icon(key, bounds, true, w, cx);
            return;
        }
        if !slash
            && self.page().blocks[i].media_kind().is_some()
            && self.attachment_action(i, name, w, cx)
        {
            return;
        }
        if name == BLOCK_LINK {
            self.copy_block_link(i, w, cx);
            return;
        }
        if name == COLOR_REPEAT || Color::named(name).is_some() {
            let color = Color::named(name).unwrap_or_else(|| self.workspace.last_color());
            self.set_block_color(field, color, name == COLOR_REPEAT, w, cx);
            return;
        }
        if name == THREAD_COMMENT {
            self.start_thread(field, true, w, cx);
            return;
        }
        let mut focus = field;
        let current = &self.page().blocks[i];
        if current.kind == Kind::Page
            && let Some(target) = current.target
        {
            self.open_row(target, false, self.menu_anchor, w, cx);
            return;
        }
        if current.kind == Kind::Table
            && matches!(name, TABLE_HEADER_ROW | TABLE_HEADER_COL | TABLE_FIT)
        {
            let area = crate::table::Area::single(crate::table::Coord {
                block: i,
                ..Default::default()
            });
            self.table_action(area, name, w, cx);
            return;
        }
        if has_children(name) {
            self.expand_block_menu(field, name, true, cx);
            return;
        }
        if matches!(
            self.popup,
            Some(Popup::BlockSub(_, LIST_FORMAT | QUOTE_SIZE))
        ) || (self.popup == Some(Popup::Block(field))
            && matches!(current.kind, Kind::Quote | Kind::Bullet | Kind::Numbered)
            && BlockStyle::choices(current.kind).0.contains(&name))
        {
            let (labels, styles) = BlockStyle::choices(current.kind);
            if let Some(index) = labels.iter().position(|&label| label == name) {
                if current.kind == Kind::Quote {
                    self.workspace.large_quotes = styles[index] == BlockStyle::Large;
                }
                self.page_mut().blocks[i].style = styles[index];
                self.page_mut().mark_edited();
                self.popup = None;
                self.focus_field(field, usize::MAX, w, cx);
                self.save(cx);
            }
            return;
        }
        if current.kind == Kind::Code {
            match name {
                CODE_COPY => {
                    crate::clipboard::write(cx, ClipboardItem::new_string(current.text.clone()));
                    self.popup = None;
                    self.toasts.post("Copied to clipboard");
                    self.focus_field(field, usize::MAX, w, cx);
                    cx.notify();
                    return;
                }
                CODE_LANGUAGE => return self.open_page_input(Popup::Language(i), w, cx),
                CODE_WRAP => return self.set_code_option(i, None, w, cx),
                _ => {}
            }
        }
        if name == BLOCK_MOVE {
            self.open_page_input(
                Popup::Destination(crate::pages::Destination::Blocks(i, i)),
                w,
                cx,
            );
            return;
        }
        if let Some(&(_, _, kind, _)) = block_definition(name) {
            if slash {
                self.workspace.record_command(name);
            }
            if kind == Kind::Page {
                self.new_child(self.id(), Some(i), w, cx);
                return;
            }
            if kind == Kind::PageLink {
                // Only allocate a new sibling once a destination is confirmed.
                self.save(cx);
                let origin = self.fields[field]
                    .read(cx)
                    .text_bounds()
                    .map(|b| b.bottom_left())
                    .unwrap_or(self.menu_anchor);
                self.menu_anchor = origin;
                self.open_page_input(
                    Popup::Destination(crate::pages::Destination::Link(i)),
                    w,
                    cx,
                );
                return;
            }
            let large_quotes = self.workspace.large_quotes;
            let prefs = self.workspace.code_preferences.clone();
            let blocks = &mut self.page_mut().blocks;
            let row = &mut blocks[i];
            let level = row.level;
            if matches!(
                kind,
                Kind::Divider | Kind::Contents | Kind::Breadcrumb | Kind::Equation
            ) && !row.text.is_empty()
            {
                blocks.insert(
                    i,
                    Block {
                        kind,
                        level,
                        text: String::new(),
                        ..Default::default()
                    },
                );
            } else {
                let toggle_heading = is_toggle_heading(name);
                let previous_open = row.toggle_open();
                if row.kind != kind || kind.is_heading() {
                    row.style = if kind == Kind::Quote && large_quotes {
                        BlockStyle::Large
                    } else if toggle_heading {
                        BlockStyle::ToggleHeading(previous_open.unwrap_or(true))
                    } else {
                        BlockStyle::default()
                    };
                    row.start_index = None;
                }
                if !matches!((row.kind, kind), (Kind::Todo(_), Kind::Todo(_))) {
                    row.kind = kind;
                }
                if let Some(open) = previous_open {
                    row.set_toggle_open(open);
                }
                if kind == Kind::Table {
                    let mut table = crate::table::Table::default();
                    table.rows[0][0].text = std::mem::take(&mut row.text);
                    table.rows[0][0].marks = std::mem::take(&mut row.marks);
                    if DATABASES.iter().any(|item| item.0 == name) {
                        table.header_row = true;
                        table.rows.truncate(2);
                        table.rows[1][0] = std::mem::take(&mut table.rows[0][0]);
                        for (cell, text) in table.rows[0].iter_mut().zip(["Name", "URL", "Tags"]) {
                            cell.text = text.into();
                        }
                        table.widths = vec![255., 220., 170.];
                        row.presentation = Some(if let Some(view) = name.strip_suffix(" view") {
                            table.rows[0][1].text =
                                if view == "Map" { "Place" } else { "Date" }.into();
                            table.rows[0][2].text = "Status".into();
                            crate::notion::Presentation::LocalView(view.to_lowercase())
                        } else {
                            crate::notion::Presentation::LocalDatabase {
                                gallery: name == "Gallery",
                            }
                        });
                    }
                    row.table = Some(Box::new(table));
                }
                row.code = (kind == Kind::Code).then_some(prefs);
                row.target = None;
            }
            if matches!(
                kind,
                Kind::Divider | Kind::Contents | Kind::Breadcrumb | Kind::Equation
            ) {
                if blocks.len() == field || !blocks[field].kind.editable() {
                    blocks.insert(
                        field,
                        Block {
                            level,
                            ..Default::default()
                        },
                    )
                }
                focus = field + 1;
            }
        } else {
            let command = match name {
                "Duplicate" => "duplicate",
                "Move up" => "moveUp",
                "Move down" => "moveDown",
                "Delete" => "delete",
                _ => return,
            };
            let Some(index) = self.page_mut().tree_action(i, i, command) else {
                return;
            };
            focus = index + 1;
        }
        self.popup = None;
        self.page_mut().mark_edited();
        self.rebuild(w, cx);
        self.focus_field(focus, usize::MAX, w, cx);
        self.save(cx);
        if block_definition(name).is_some_and(|item| item.2 == Kind::Equation) {
            self.scroll.scroll_to_item(i + 2);
            self.open_block_equation(i + 1, w, cx);
        }
    }

    fn color_item(
        &self,
        row: Stateful<Div>,
        field: usize,
        label: &'static str,
        color: Color,
        selected: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        row.child(swatch(color, selected))
            .child(color.label())
            .when(selected, |e| {
                e.child(div().flex_1())
                    .child(icon("sec-check", 16.).text_color(rgb(MENU_SELECTED_ICON)))
            })
            .when(label == COLOR_REPEAT, |e| {
                e.child(div().flex_1()).child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(MUTED))
                        .child(HIGHLIGHT_HINT),
                )
            })
            .on_click(cx.listener(move |s, _, w, cx| {
                cx.stop_propagation();
                s.apply_block_action(field, label, w, cx)
            }))
    }

    fn sub_panel(
        &mut self,
        field: usize,
        action: &'static str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let frame = MenuFrame::OPAQUE;
        let block = &self.page().blocks[field - 1];
        let mut panel = frame
            .panel()
            .id("block-submenu")
            .occlude()
            .max_h(px(f32::from(w.viewport_size().height) * POPUP_VH / 100.))
            .overflow_y_scroll()
            .track_scroll(&self.action_scroll)
            .on_mouse_move(cx.listener(|s, _, _, _| s.page_actions.cancel_hover()))
            .on_click(|_, _, cx| cx.stop_propagation());
        if action != BLOCK_TURN && action != TABLE_COLOR {
            panel = panel.child(caption(action));
        }
        for (index, label) in self.sub_options(field, action).into_iter().enumerate() {
            if action == TABLE_COLOR {
                if let Some(header) = palette_heading(index) {
                    panel = panel.child(caption(header));
                }
                let color = Color::named(label).unwrap_or_else(|| self.workspace.last_color());
                let selected = label != COLOR_REPEAT && block.color == Some(color);
                panel = panel.child(
                    self.color_item(
                        frame.item(("color", index)),
                        field,
                        label,
                        color,
                        selected,
                        cx,
                    )
                    .when(self.action_index == Some(index), |e| e.bg(rgb(HOVER)))
                    .on_mouse_move(cx.listener(move |s, _, _, cx| {
                        if s.action_index != Some(index) {
                            s.action_index = Some(index);
                            cx.notify()
                        }
                    })),
                );
                continue;
            }
            let glyph = block_definition(label);
            let checked = if action == BLOCK_TURN {
                selected_kind(block, label)
            } else {
                BlockStyle::choices(block.kind).1.get(index) == Some(&block.style)
            };
            panel = panel.child(
                frame
                    .item(("sub-command", index))
                    .when(self.action_index == Some(index), |el| el.bg(rgb(HOVER)))
                    .when_some(glyph, |el, item| el.child(icon(item.1, 20.)))
                    .child(label)
                    .when(checked, |el| {
                        el.child(div().flex_1()).child(icon("check", 16.))
                    })
                    .on_mouse_move(cx.listener(move |s, _: &MouseMoveEvent, _, cx| {
                        if s.action_index != Some(index) {
                            s.action_index = Some(index);
                            cx.notify();
                        }
                    }))
                    .on_click(cx.listener(move |s, _, w, cx| {
                        cx.stop_propagation();
                        s.apply_block_action(field, label, w, cx)
                    })),
            );
        }
        panel
    }

    pub(super) fn block_menu(
        &mut self,
        field: usize,
        frame: MenuFrame,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let actions = matches!(self.popup, Some(Popup::Block(_) | Popup::BlockSub(..)));
        let turn = matches!(self.popup, Some(Popup::Turn(_)));
        let width = (if actions { BLOCK_WIDTH } else { SLASH_WIDTH })
            .min((f32::from(w.viewport_size().width) - POPUP_GUTTER).max(1.));
        let options = self.block_options(field, cx);
        let viewport = w.viewport_size();
        let slash = !actions && !turn;
        let add = slash && self.slash.add();
        let gap = if add { ADD_MENU_GAP } else { SLASH_GAP };
        let max_height = if slash {
            SLASH_MAX_HEIGHT.min(f32::from(viewport.height) * SLASH_HEIGHT_PERCENT / 100.)
        } else {
            f32::from(viewport.height) * POPUP_VH / 100.
        };
        let footer = SLASH_ROW
            + 2. * MENU_PAD
            + if options.is_empty() {
                0.
            } else {
                SLASH_RULE + 2. * MENU_GAP
            };
        let height = if actions {
            max_height
        } else {
            let captions = if slash {
                (0..options.len())
                    .filter(|&i| self.command_caption(&options, i).is_some())
                    .count()
            } else {
                1
            };
            let caption_height = CAPTION_TOP + CAPTION_BOTTOM + CAPTION_FONT * MENU_LINE_PCT / 100.;
            let body = captions as f32 * caption_height
                + options.len() as f32 * if slash { SLASH_ROW } else { MENU_ROW }
                + (captions + options.len()).saturating_sub(1) as f32 * MENU_GAP;
            (body + if slash { footer } else { 2. * MENU_PAD }).min(max_height)
        };
        let bounds = self.scroll.bounds_for_item(field + 1).unwrap_or_default();
        let mut target = bounds;
        target.origin += self.scroll.offset();
        target.origin.x += px(gutter::GUTTER);
        let anchor = if actions || turn {
            self.menu_anchor
        } else {
            if let Some(caret) = self.command_anchor(field, cx) {
                target = caret;
            }
            target.bottom_left() + point(px(0.), px(gap))
        };
        let x = f32::from(anchor.x).clamp(8., (f32::from(viewport.width) - width - 8.).max(8.));
        let y = f32::from(anchor.y);
        let y = if y + height + 8. > f32::from(viewport.height) {
            y - height - f32::from(target.size.height) - if slash { 2. * gap } else { 0. }
        } else {
            y
        };
        let y = y.max(8.);
        let outer = || {
            MenuFrame::OPAQUE
                .panel()
                .id("block-menu")
                .occlude()
                .w(px(width))
                .max_h(px(height))
        };
        let mut panel = if slash {
            column()
                .id("command-list")
                .gap(px(MENU_GAP))
                .w_full()
                .h(px((height - footer).max(0.)))
        } else {
            outer()
        }
        .overflow_y_scroll()
        .track_scroll(&self.results_scroll);
        if actions {
            panel = panel.child(self.action_filter(Popup::Block(field), cx));
        } else if turn {
            panel = panel.child(caption(BLOCK_TURN));
        }
        if !slash && options.is_empty() {
            panel = panel.child(caption("No results"))
        }
        for (i, &name) in options.iter().enumerate() {
            if slash && let Some(title) = self.command_caption(&options, i) {
                panel = panel.child(caption(title));
            }
            let item = frame
                .item(("command", i))
                .when(slash, |el| el.h(px(SLASH_ROW)));
            if actions && section_start(&options, i) {
                panel = panel.child(
                    div()
                        .my(px(4.))
                        .h(px(1.))
                        .flex_shrink_0()
                        .bg(crate::theme::border()),
                );
            }
            if name == COLOR_REPEAT || Color::named(name).is_some() {
                let color = Color::named(name).unwrap_or_else(|| self.workspace.last_color());
                let checked =
                    name != COLOR_REPEAT && self.page().blocks[field - 1].color == Some(color);
                panel = panel.child(
                    self.color_item(item, field, name, color, checked, cx)
                        .when(self.selected == i, |e| e.bg(rgb(HOVER)))
                        .on_mouse_move(cx.listener(move |s, e: &MouseMoveEvent, _, cx| {
                            if actions {
                                s.hover_block(field, i, name, e.position, cx)
                            } else if s.selected != i {
                                s.selected = i;
                                cx.notify();
                            }
                        })),
                );
                continue;
            }
            let glyph = block_definition(name)
                .map(|k| k.1)
                .or_else(|| INLINE_ACTIONS.iter().find(|e| e.0 == name).map(|e| e.1))
                .or(match name {
                    TABLE_HEADER_ROW => Some("table-row"),
                    TABLE_HEADER_COL => Some("table-column"),
                    TABLE_FIT => Some("page-wide"),
                    "Duplicate" => Some("duplicate"),
                    THREAD_COMMENT => Some("page-discussions"),
                    "Delete" => Some("trash"),
                    BLOCK_MOVE => Some("sec-move"),
                    "Move up" => Some("sec-up"),
                    "Move down" => Some("sec-down"),
                    BLOCK_TURN => Some("turn-block"),
                    CALLOUT_EDIT | CALLOUT_ADD => Some("pick-people"),
                    TABLE_COLOR => Some("block-color"),
                    BLOCK_LINK => Some("link"),
                    LIST_FORMAT => Some("list-format"),
                    QUOTE_SIZE => Some("quote-size"),
                    CODE_WRAP => Some("code-wrap"),
                    CODE_COPY => Some("duplicate"),
                    CODE_LANGUAGE => Some("code-mode"),
                    _ => None,
                });
            panel = panel.child(
                item.when(i == self.selected, |el| el.bg(rgb(HOVER)))
                    .when_some(glyph, |el, glyph| el.child(icon(glyph, 20.)))
                    .when(glyph.is_none() && attachments::has_glyph(name), |el| {
                        el.child(
                            div()
                                .flex()
                                .w(px(20.))
                                .justify_center()
                                .child(pictures::glyph(name)),
                        )
                    })
                    .child(name)
                    .when(slash, |el| {
                        el.when_some(COMMAND_TIPS.iter().find(|tip| tip.0 == name), |el, tip| {
                            el.tip(tip.1, None, TipPlacement::Command, SLASH_TIP_MS)
                        })
                        .when_some(example(name), |el, shortcut| {
                            el.child(div().flex_1()).child(
                                div()
                                    .pr(px(SLASH_KEY_PAD))
                                    .text_size(px(SLASH_KEY_FONT))
                                    .text_color(rgb(MUTED))
                                    .child(shortcut),
                            )
                        })
                    })
                    .when(
                        self.page().blocks[field - 1]
                            .table
                            .as_deref()
                            .is_some_and(|t| {
                                name == TABLE_HEADER_ROW && t.header_row
                                    || name == TABLE_HEADER_COL && t.header_column
                            }),
                        |el| el.child(div().flex_1()).child(icon("check", 16.)),
                    )
                    .when(
                        name == CODE_WRAP
                            && self.page().blocks[field - 1]
                                .code
                                .as_ref()
                                .is_some_and(|c| c.wrap),
                        |el| el.child(div().flex_1()).child(icon("check", 16.)),
                    )
                    .when_some(
                        match name {
                            THREAD_COMMENT => Some(THREAD_SHORTCUT),
                            TABLE_DUP => Some("Ctrl+D"),
                            BLOCK_LINK => Some(BLOCK_LINK_HINT),
                            BLOCK_MOVE => Some("Ctrl+Shift+P"),
                            TABLE_DELETE => Some("Del"),
                            _ => None,
                        },
                        |el, key| {
                            el.child(div().flex_1())
                                .child(div().text_size(px(12.)).text_color(rgb(MUTED)).child(key))
                        },
                    )
                    .when(name == TABLE_DELETE, |el| el.text_color(rgb(0xff7369)))
                    .when(has_children(name) || name == CODE_LANGUAGE, |el| {
                        el.child(div().flex_1()).child(icon("right", 15.))
                    })
                    // Relayout while filtering can move a row under a stationary pointer.
                    .on_mouse_move(cx.listener(move |s, e: &MouseMoveEvent, _, cx| {
                        if actions {
                            s.hover_block(field, i, name, e.position, cx);
                        } else if s.selected != i {
                            s.selected = i;
                            cx.notify();
                        }
                    }))
                    .on_click(cx.listener(move |s, _, w, cx| {
                        cx.stop_propagation();
                        s.apply_block_action(field, name, w, cx)
                    })),
            );
        }
        if slash {
            let end = options.len();
            let footer = frame
                .item("close-slash")
                .track_scroll(&self.slash.footer)
                .h(px(SLASH_ROW))
                .when(self.selected == end, |e| e.bg(rgb(HOVER)))
                .child(SLASH_CLOSE)
                .child(div().flex_1())
                .child(
                    div()
                        .text_size(px(SLASH_KEY_FONT))
                        .text_color(rgb(MUTED))
                        .child("esc"),
                )
                .on_mouse_move(cx.listener(move |s, _, _, cx| {
                    if s.selected != end {
                        s.selected = end;
                        cx.notify()
                    }
                }))
                .on_click(cx.listener(move |s, _, w, cx| {
                    cx.stop_propagation();
                    s.popup = None;
                    s.fields[field].read(cx).focus_handle(cx).focus(w, cx);
                    cx.notify();
                }));
            let mut container = outer();
            if !options.is_empty() {
                container = container.child(panel).child(
                    div()
                        .h(px(SLASH_RULE))
                        .flex_shrink_0()
                        .bg(crate::theme::border()),
                );
            }
            panel = container.child(footer);
        }
        let panel = panel.on_mouse_down_out(cx.listener(|s, e: &MouseDownEvent, _, cx| {
            if matches!(s.popup, Some(Popup::BlockSub(..)))
                && s.action_scroll.bounds().contains(&e.position)
            {
                return;
            }
            s.page_actions.cancel_hover();
            s.popup = None;
            cx.notify()
        }));
        let pair = row().id("block-menu-pair").absolute().items_start();
        if turn {
            let target = self.editor_state.bar.turn.bounds();
            return pair.inset_0().child(
                anchored()
                    .attach(target, Anchor::BottomCenter)
                    .anchor(Anchor::TopCenter)
                    .offset(point(px(0.), px(FORMAT_TURN_GAP)))
                    .snap_to_window_with_margin(px(MENU_PAD))
                    .child(self.popup_layers[0].wrap(
                        panel,
                        Origin::Vertical(target.center().y),
                        frame,
                    )),
            );
        }
        if !actions {
            let origin = if px(y) < anchor.y {
                Origin::BottomLeft
            } else {
                Origin::TopLeft
            };
            return pair
                .left(px(x))
                .top(px(y))
                .child(self.popup_layers[0].wrap(panel, origin, frame));
        }
        let anchor = if let Some(grip) = self.page_actions.grip {
            anchored()
                .attach(grip, Anchor::LeftCenter)
                .anchor(Anchor::RightCenter)
                .offset(point(px(-GRIP_MENU_GAP), px(0.)))
        } else {
            let height = bounds.size.height.min(anchor.y.max(px(0.)));
            let target = Bounds::new(point(anchor.x, anchor.y - height), size(px(0.), height));
            anchored()
                .attach(target, Anchor::BottomLeft)
                .anchor(Anchor::TopLeft)
        };
        let origin = self
            .page_actions
            .grip
            .map_or(Origin::Fade, |grip| Origin::Beside(grip.center()));
        let mut pair = pair
            .inset_0()
            .child(anchor.child(self.popup_layers[0].wrap(panel, origin, frame)));
        if let Some(Popup::BlockSub(_, action)) = self.popup
            && let Some(index) = options.iter().position(|&name| name == action)
            && let Some(mut origin) = self
                .results_scroll
                .bounds_for_item(item_position(&options, index))
        {
            // Attach to the live row. GPUI switches sides on overflow and
            // clamps vertically without moving the parent menu.
            origin.origin += self.results_scroll.offset();
            let parent = self.results_scroll.bounds();
            origin.origin.x = parent.left();
            origin.size.width = parent.size.width;
            let available = f32::from(parent.left().max(viewport.width - parent.right()));
            let branch = self.popup_layers[1].frame(Popup::BlockSub(field, action), w, cx);
            let sub = self
                .sub_panel(field, action, w, cx)
                .w(px(BLOCK_EXTENSION_WIDTH.min(available)));
            pair = pair.child(
                anchored()
                    .attach(origin, Anchor::RightCenter)
                    .anchor(Anchor::LeftCenter)
                    .child(self.popup_layers[1].wrap(sub, Origin::Fade, branch)),
            );
        }
        pair
    }
}

pub(super) fn caption(s: &'static str) -> Div {
    div()
        .flex_shrink_0()
        .pl(px(MENU_INSET))
        .mt(px(CAPTION_TOP))
        .mb(px(CAPTION_BOTTOM))
        .text_size(px(CAPTION_FONT))
        .line_height(px(CAPTION_FONT * MENU_LINE_PCT / 100.))
        .font_weight(FontWeight(CAPTION_WEIGHT))
        .text_color(rgb(MUTED))
        .child(s)
}

#[cfg(test)]
mod tests {
    use super::{block_actions, command_score, item_position, score};
    use crate::{reference::*, workspace::Kind};
    #[test]
    fn registry_sections_and_type_filters() {
        let rows = block_actions(Kind::Bullet);
        assert_eq!(
            rows,
            [
                BLOCK_TURN,
                TABLE_COLOR,
                LIST_FORMAT,
                BLOCK_LINK,
                TABLE_DUP,
                BLOCK_MOVE,
                TABLE_DELETE,
                THREAD_COMMENT
            ]
        );
        assert_eq!(item_position(&rows, 3), 5);
        assert_eq!(item_position(&rows, 7), 10);
        for kind in [Kind::Code, Kind::Table, Kind::Divider, Kind::PageLink] {
            assert!(!block_actions(kind).contains(&TABLE_COLOR));
        }
        assert!(block_actions(Kind::Heading4).contains(&TABLE_COLOR));
    }
    #[test]
    fn insertion_and_conversion_use_independent_registries() {
        use super::*;
        assert_eq!(
            TURN_CHOICES[5..11],
            [
                "Page",
                "Bulleted list",
                "Numbered list",
                "To-do list",
                "Toggle list",
                "Code"
            ]
        );
        assert!(
            TURN_CHOICES
                .iter()
                .all(|label| block_definition(label).is_some())
        );
        let mut b = Block {
            kind: Kind::Heading4,
            style: BlockStyle::ToggleHeading(false),
            ..Default::default()
        };
        assert!(selected_kind(&b, "Toggle heading 4"));
        assert!(!selected_kind(&b, "Heading 4"));
        b.set_toggle_open(true);
        assert!(selected_kind(&b, "Toggle heading 4"));
        assert_eq!(INSERT_HEADINGS, 3);
        assert_eq!(
            ADVANCED_BLOCKS
                .iter()
                .map(|entry| entry.2)
                .collect::<Vec<_>>(),
            [Kind::Contents, Kind::Equation, Kind::Breadcrumb]
        );
        for &(label, _, kind, _) in ADVANCED_BLOCKS {
            assert!(!TURN_CHOICES.contains(&label));
            assert!(!block_actions(kind).contains(&BLOCK_TURN));
            assert!(!kind.editable());
        }
        for (extra, expected) in [
            (0, vec![MEDIA_SECTION, ADVANCED_SECTION, INLINE_SECTION]),
            (
                SUGGESTIONS,
                vec![SLASH_BASIC, MEDIA_SECTION, ADVANCED_SECTION, INLINE_SECTION],
            ),
        ] {
            let count = INSERT_COUNT + extra;
            assert_eq!(
                (0..count)
                    .filter_map(|i| insert_caption(count, i))
                    .collect::<Vec<_>>(),
                expected
            );
        }
    }
    #[test]
    fn slash_ranking_boundary() {
        assert_eq!(score(2, 4 * 3600), 200);
        assert_eq!(score(2, 4 * 3600 + 1), 160);
        assert_eq!(score(2, 673 * 3600), 40);
        assert!(command_score("h3", "Heading 3", "h3", SLASH_BASIC).is_some());
        assert!(command_score("todo", "To-do list", "todo", SLASH_BASIC).is_some());
    }
}
