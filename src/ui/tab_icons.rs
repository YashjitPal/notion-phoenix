//! The identity menu restricts the picker to the gray icon catalog.
use super::*;
use crate::navigation::SidebarMenu::*;
use serde::Deserialize;
use std::{collections::BTreeMap, sync::LazyLock};

#[derive(Deserialize)]
struct Icon {
    label: String,
    tags: Vec<String>,
    svg: String,
}
#[derive(Deserialize)]
struct Catalog {
    icons: BTreeMap<String, Icon>,
    categories: Vec<(String, Vec<String>)>,
}
static CATALOG: LazyLock<Catalog> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../tab_icons.json")).expect("generated icon catalog")
});

pub(super) fn categories() -> impl Iterator<Item = &'static str> {
    std::iter::once(PICK_RECENT).chain(CATALOG.categories.iter().map(|(label, _)| label.as_str()))
}
pub(super) fn random_key() -> &'static str {
    let i = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_nanos() as usize
        % CATALOG.icons.len();
    CATALOG.icons.keys().nth(i).unwrap()
}
pub(super) fn tint(index: usize) -> gpui::Rgba {
    if index == 0 && !crate::theme::is_light() {
        return gpui::rgb(PICK_GRAY);
    }
    let (_, _, dark, light) = MEDIA_PALETTE.get(index).unwrap_or(&MEDIA_PALETTE[0]);
    gpui::rgb(if crate::theme::is_light() {
        *light
    } else {
        *dark
    })
}
pub(crate) fn glyph(key: &str, size: f32) -> Svg {
    let (key, color) = key.split_once(':').map_or((key, 0), |(key, color)| {
        (
            key,
            MEDIA_PALETTE.iter().position(|x| x.0 == color).unwrap_or(0),
        )
    });
    if let Some(entry) = CATALOG.icons.get(key) {
        svg()
            .data(entry.svg.as_bytes())
            .text_color(tint(color))
            .size(px(size))
            .flex_shrink_0()
    } else {
        icon("file", size)
    }
}

pub(super) fn label(key: &'static str) -> &'static str {
    CATALOG.icons.get(key).map_or(key, |e| e.label.as_str())
}

fn score(item: &Icon, query: &str) -> Option<u8> {
    if item.label == query {
        Some(100)
    } else if item.tags.iter().any(|t| t == query) {
        Some(50)
    } else if item.label.starts_with(query) {
        Some(80)
    } else if item.label.contains(query) {
        Some(40)
    } else if item.tags.iter().any(|t| t.starts_with(query)) {
        Some(30)
    } else {
        None
    }
}

pub(super) enum Line {
    Title(&'static str),
    Cells(std::ops::Range<usize>),
}

#[derive(Default)]
pub(super) struct Grid {
    pub(super) keys: Vec<&'static str>,
    pub(super) lines: Vec<Line>,
}

impl Grid {
    pub(super) fn build(query: &str, recents: &[String]) -> Self {
        let mut grid = Self::default();
        if query.is_empty() {
            grid.section(
                PICK_RECENT,
                recents.iter().filter_map(|key| {
                    CATALOG
                        .icons
                        .get_key_value(key)
                        .map(|(key, _)| key.as_str())
                }),
            );
            for (title, keys) in &CATALOG.categories {
                grid.section(title, keys.iter().map(String::as_str));
            }
        } else {
            let q = query.to_lowercase();
            let mut matches: Vec<_> = CATALOG
                .icons
                .iter()
                .filter_map(|(key, item)| Some((score(item, &q)?, key.as_str())))
                .collect();
            matches.sort_by_key(|&(weight, _)| std::cmp::Reverse(weight));
            grid.section("", matches.into_iter().map(|(_, key)| key));
        }
        grid
    }
    pub(super) fn section(
        &mut self,
        label: &'static str,
        keys: impl Iterator<Item = &'static str>,
    ) {
        let first = self.keys.len();
        self.keys.extend(keys);
        if first == self.keys.len() {
            return;
        }
        if !label.is_empty() {
            self.lines.push(Line::Title(label));
        }
        let cols = PICK_COLS as usize;
        for start in (first..self.keys.len()).step_by(cols) {
            self.lines
                .push(Line::Cells(start..(start + cols).min(self.keys.len())));
        }
    }
    pub(super) fn get(&self, index: usize) -> Option<&'static str> {
        self.keys.get(index).copied()
    }
    pub(super) fn step(&self, index: usize, delta: isize) -> Option<(usize, usize)> {
        let rows: Vec<_> = self
            .lines
            .iter()
            .enumerate()
            .filter_map(|(row, line)| match line {
                Line::Cells(range) => Some((row, range)),
                _ => None,
            })
            .collect();
        let i = rows.iter().position(|(_, r)| r.contains(&index))?;
        let col = index - rows[i].1.start;
        let (row, range) = rows[(i as isize + delta).rem_euclid(rows.len() as isize) as usize];
        Some(((range.start + col).min(range.end - 1), row))
    }
}

impl Nori {
    pub(super) fn icon_grid(&self, cx: &App) -> Grid {
        Grid::build(
            &self.page_ui.input.read(cx).content,
            &self.workspace.navigation.recent_icons,
        )
    }

    pub(super) fn choose_tab_icon(
        &mut self,
        i: usize,
        key: &str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.workspace.navigation.choose_icon(i, key);
        self.save(cx);
        self.sidebar_menu(Rename(i), w, cx);
    }

    pub(super) fn tab_icon_picker(
        &self,
        i: usize,
        frame: MenuFrame,
        w: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let grid = self.icon_grid(cx);
        let view = w.viewport_size();
        let width = PICK_W.min(f32::from(view.width) - 2. * MENU_PAD);
        let height = PICK_H.min(f32::from(view.height) - 2. * MENU_PAD);
        let x = f32::from(self.menu_anchor.x).clamp(
            MENU_PAD,
            (f32::from(view.width) - width - MENU_PAD).max(MENU_PAD),
        );
        let top = f32::from(self.menu_anchor.y).max(MENU_PAD);
        let y = (top + SIDE_NAME_PAD + SIDE_NAME_H + PICK_GAP)
            .min(f32::from(view.height) - height - MENU_PAD)
            .max(MENU_PAD);
        let tab = &self.workspace.navigation.tabs[i];
        let parent = menu()
            .absolute()
            .left(px(x))
            .top(px(top))
            .w(px(SIDE_NAME_WIDTH))
            .p(px(SIDE_NAME_PAD))
            .child(
                row()
                    .h(px(SIDE_NAME_H))
                    .gap(px(SIDE_NAME_GAP))
                    .child(
                        row()
                            .justify_center()
                            .size(px(SIDE_NAME_H))
                            .border_1()
                            .border_color(rgba(SIDE_DIVIDER_COLOR))
                            .child(glyph(tab.icon_name(), SIDE_GLYPH)),
                    )
                    .child(div().truncate().child(tab.name.clone())),
            );
        let mut list = column()
            .id("icon-rows")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.results_scroll)
            .px(px(PICK_INSETS / 2.));
        if grid.keys.is_empty() {
            list = list
                .items_center()
                .justify_center()
                .text_color(rgb(MUTED))
                .child(PICK_EMPTY);
        }
        for (line, content) in grid.lines.iter().enumerate() {
            match content {
                Line::Title(title) => {
                    list = list.child(
                        div()
                            .h(px(PICK_TITLE))
                            .mb(px(PICK_BOTTOM))
                            .ml(px(PICK_START))
                            .flex_shrink_0()
                            .font_weight(FontWeight::MEDIUM)
                            .text_size(px(CAPTION_FONT))
                            .text_color(rgb(MUTED))
                            .child(*title),
                    )
                }
                Line::Cells(range) => {
                    let mut cells = row().h(px(PICK_CELL)).flex_shrink_0();
                    for index in range.clone() {
                        let key = grid.keys[index];
                        let label = &CATALOG.icons[key].label;
                        cells = cells.child(
                            row()
                                .id(("tab-icon", index))
                                .cursor_pointer()
                                .size(px(PICK_CELL))
                                .rounded(px(MENU_RADIUS))
                                .justify_center()
                                .when(self.selected == index, |el| el.bg(rgb(HOVER)))
                                .on_mouse_move(cx.listener(move |s, _: &MouseMoveEvent, _, cx| {
                                    if s.selected != index {
                                        s.selected = index;
                                        cx.notify();
                                    }
                                }))
                                .tip(label, None, TipPlacement::Above, TIP_DELAY)
                                .on_click(cx.listener(move |s, _, w, cx| {
                                    cx.stop_propagation();
                                    s.choose_tab_icon(i, key, w, cx);
                                }))
                                .child(glyph(key, PICK_ICON)),
                        );
                    }
                    list = list.child(cells.id(("icon-row", line)));
                }
            }
        }
        let picker = MenuFrame::OPAQUE
            .panel()
            .id("tab-icon-picker")
            .absolute()
            .left(px(x))
            .top(px(y))
            .occlude()
            .w(px(width))
            .h(px(height))
            .px_0()
            .gap(px(MENU_PAD))
            .on_mouse_down_out(cx.listener(move |s, _, w, cx| s.sidebar_menu(Rename(i), w, cx)))
            .child(
                row()
                    .mx(px(PICK_INSETS / 2.))
                    .h(px(SIDE_NAME_H))
                    .flex_shrink_0()
                    .font_weight(FontWeight::MEDIUM)
                    .child(PICK_LABEL),
            )
            .child(
                row()
                    .mx(px(PICK_INSETS / 2.))
                    .h(px(SIDE_NAME_H))
                    .flex_shrink_0()
                    .border_1()
                    .border_color(rgb(BLUE))
                    .rounded(px(MENU_RADIUS))
                    .px(px(MENU_INSET))
                    .gap(px(MENU_GAP))
                    .child(icon("search", 16.))
                    .child(div().min_w_0().flex_1().child(self.page_ui.input.clone())),
            )
            .child(list);
        div()
            .id("icon-layer")
            .absolute()
            .inset_0()
            .occlude()
            .child(parent)
            .child(self.popup_layers[0].wrap(picker, Origin::TopLeft, frame))
    }
}

#[cfg(test)]
mod tests {
    use super::Grid;
    #[test]
    fn icon_categories_ranking_and_recent_order() {
        let grid = Grid::build("", &[]);
        assert_eq!(grid.keys.len(), 885);
        assert_eq!(grid.step(0, 1), Some((12, 2)));
        assert_eq!(Grid::build("Star", &[]).get(0), Some("star"));
        assert_eq!(Grid::build("house", &[]).get(0), Some("home"));
        let mut nav = crate::navigation::Navigation::default();
        for key in ["home", "star", "home"] {
            nav.choose_icon(0, key);
        }
        assert_eq!(nav.recent_icons, ["home", "star"]);
        assert_eq!(Grid::build("", &nav.recent_icons).step(1, 1), Some((3, 3)));
        assert_eq!(nav.current().icon_name(), "home");
    }
}
