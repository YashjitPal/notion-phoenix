//! Local data adapter for the Library route. The desktop bundle supplies the
//! header and action matrix. Collection rows come from the open workspace.
use super::*;
use crate::navigation::Section;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum LibraryView {
    Recent,
    Favorites,
    Private,
    Shared,
    Teamspaces,
    Meetings,
}
use LibraryView::*;

const VIEWS: [LibraryView; 6] = [Recent, Favorites, Private, Shared, Teamspaces, Meetings];
impl LibraryView {
    pub(super) fn label(self) -> &'static str {
        match self {
            Recent => LIB_RECENT,
            Favorites => LIB_FAVORITES,
            Private => LIB_PRIVATE,
            Shared => LIB_SHARED,
            Teamspaces => LIB_TEAM,
            Meetings => LIB_NOTES,
        }
    }
    fn section(self) -> Option<Section> {
        Some(match self {
            Recent => Section::Recents,
            Favorites => Section::Favorites,
            Private => Section::Private,
            Meetings => Section::Notes,
            Teamspaces | Shared => return None,
        })
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LibraryMenu {
    Views,
    Filter,
    Sort,
    Settings,
}
impl LibraryMenu {
    fn labels(self) -> Vec<&'static str> {
        match self {
            Self::Views => VIEWS.iter().map(|v| v.label()).collect(),
            Self::Filter => vec![LIB_FAVORITES, LIB_NOTES],
            Self::Sort => vec![SEC_MANUAL, SEC_EDITED],
            Self::Settings => vec![SEC_EDITED],
        }
    }
}

pub(crate) struct Library {
    pub query: Entity<TextInput>,
    pub searching: bool,
    animation: Tween,
    pending: Option<Task<()>>,
    filter_text: String,
    pub query_box: ScrollHandle,
    pub selected: Option<usize>,
    pub scroll: ScrollHandle,
    pub create: ScrollHandle,
    pub triggers: [ScrollHandle; 5],
    pub menu: ScrollHandle,
    choice: usize,
    favorites: bool,
    notes: bool,
    edited_first: bool,
    show_edited: bool,
}

impl Library {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Nori>) -> Self {
        let query = cx.new(|cx| TextInput::new(String::new(), LIB_HINT, true, cx));
        cx.on_blur(&query.focus_handle(cx), window, |s, _, cx| {
            if s.library.searching && s.library.query.read(cx).content.is_empty() {
                s.library.searching = false;
                s.library.cancel_search();
                cx.notify()
            }
        })
        .detach();
        cx.subscribe_in(&query, window, |s, _, event, w, cx| {
            if s.library_view().is_none() || !s.library.searching || s.popup.is_some() {
                return;
            }
            match event {
                Edit::Change => {
                    let delay = cx
                        .background_executor()
                        .timer(std::time::Duration::from_millis(LIB_DEBOUNCE_MS as u64));
                    s.library.pending = Some(cx.spawn(async move |weak, cx| {
                        delay.await;
                        let _ = weak.update(cx, |s, cx| {
                            s.library.apply_query(cx);
                            cx.notify()
                        });
                    }));
                }
                Edit::Step(d) => s.step_library(*d, cx),
                Edit::Submit => s.open_library_result(false, w, cx),
                _ => return,
            }
            cx.notify()
        })
        .detach();
        Self {
            query,
            searching: false,
            animation: Default::default(),
            pending: None,
            filter_text: String::new(),
            query_box: Default::default(),
            selected: None,
            scroll: Default::default(),
            create: Default::default(),
            triggers: Default::default(),
            menu: Default::default(),
            choice: 0,
            favorites: false,
            notes: false,
            edited_first: false,
            show_edited: true,
        }
    }
    fn apply_query(&mut self, cx: &App) {
        if self.pending.take().is_some() {
            self.filter_text = self.query.read(cx).content.trim().to_lowercase();
            self.reset_list();
        }
    }
    fn cancel_search(&mut self) {
        self.pending = None;
        self.filter_text.clear();
        self.reset_list()
    }
    fn reset_list(&mut self) {
        self.selected = None;
        self.scroll.set_offset(Point::default());
    }
    pub(crate) fn reset(&mut self, w: &mut Window, cx: &mut Context<Nori>) {
        self.searching = false;
        self.favorites = false;
        self.notes = false;
        self.edited_first = false;
        self.animation = Default::default();
        self.cancel_search();
        if !self.query.read(cx).content.is_empty() {
            self.query.update(cx, |q, cx| q.set(String::new(), w, cx))
        }
    }
    fn checked(&self, view: LibraryView, menu: LibraryMenu, i: usize) -> bool {
        match menu {
            LibraryMenu::Views => VIEWS[i] == view,
            LibraryMenu::Filter => {
                if i == 0 {
                    self.favorites
                } else {
                    self.notes
                }
            }
            LibraryMenu::Sort => usize::from(self.edited_first) == i,
            LibraryMenu::Settings => self.show_edited,
        }
    }
}
impl Nori {
    pub(crate) fn library_view(&self) -> Option<LibraryView> {
        self.tabs.get(self.active).and_then(|tab| tab.library)
    }
    pub(super) fn open_library(
        &mut self,
        view: LibraryView,
        new_tab: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if new_tab || self.tabs[self.active].pinned && self.library_view().is_none() {
            self.tabs.push(Tab {
                id: self.id(),
                library: Some(view),
                ..Default::default()
            });
            self.active = self.tabs.len() - 1;
        } else {
            self.tabs[self.active].visit_location(Location::Library(view))
        }
        self.activate(w, cx)
    }
    pub(crate) fn library_rows(&self) -> Vec<usize> {
        let Some(section) = self.library_view().and_then(LibraryView::section) else {
            return vec![];
        };
        let q = self.library.filter_text.as_str();
        let mut ids = self.workspace.section_ids(section);
        ids.retain(|&id| {
            if !self.workspace.live(id) {
                return false;
            }
            let p = &self.workspace.pages[id];
            (!self.library.favorites || p.favorite)
                && (!self.library.notes || p.meeting_note)
                && (q.is_empty() || p.name().to_lowercase().contains(q))
        });
        if self.library.edited_first {
            ids.sort_by_key(|&id| std::cmp::Reverse(self.workspace.pages[id].edited))
        }
        ids
    }
    fn step_library(&mut self, delta: isize, cx: &App) {
        self.library.apply_query(cx);
        let n = self.library_rows().len();
        if n == 0 {
            self.library.selected = None;
            return;
        }
        let i = self
            .library
            .selected
            .map_or(if delta < 0 { n - 1 } else { 0 }, |i| {
                i.saturating_add_signed(delta).min(n - 1)
            });
        self.library.selected = Some(i);
        self.library.scroll.scroll_to_item(i);
    }
    fn open_library_result(&mut self, new_tab: bool, w: &mut Window, cx: &mut Context<Self>) {
        self.library.apply_query(cx);
        if let Some(&id) = self
            .library_rows()
            .get(self.library.selected.unwrap_or_default())
        {
            self.open(id, new_tab, w, cx)
        }
    }
    fn search_library(&mut self, open: bool, w: &mut Window, cx: &mut Context<Self>) {
        self.library.searching = open;
        if open {
            self.library
                .query
                .update(cx, |q, cx| q.focus_at(q.content.len(), w, cx));
        } else {
            self.library
                .query
                .update(cx, |q, cx| q.set(String::new(), w, cx));
            self.library.cancel_search();
            self.focus.focus(w, cx)
        }
        cx.notify()
    }
    pub(crate) fn library_keys(
        &mut self,
        e: &KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = e.keystroke.key.as_str();
        let mods = e.keystroke.modifiers;
        match key {
            "left" | "right" if mods.alt => return false,
            "n" | "w" | "r" | "t" | "p" | "k" | "tab" | "1" | "2" | "3" | "4" | "5" | "6" | "7"
            | "8" | "9" | "\\"
                if mods.control && !mods.alt =>
            {
                return false;
            }
            "f" if mods.control => self.search_library(true, w, cx),
            "escape" if self.library.searching => self.search_library(false, w, cx),
            "escape" => self.library.selected = None,
            "up" | "down" => self.step_library(if key == "up" { -1 } else { 1 }, cx),
            "enter" => self.open_library_result(mods.control, w, cx),
            _ => return true,
        }
        w.prevent_default();
        cx.stop_propagation();
        cx.notify();
        true
    }
    fn toggle_library_menu(&mut self, menu: LibraryMenu, w: &mut Window, cx: &mut Context<Self>) {
        let view = self.library_view().unwrap_or(Recent);
        self.library.choice = (0..menu.labels().len())
            .find(|&i| self.library.checked(view, menu, i))
            .unwrap_or(0);
        self.show(Popup::LibraryMenu(menu), w, cx)
    }
    fn dismiss_library_menu(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.popup = None;
        if self.library.searching {
            self.search_library(true, w, cx)
        } else {
            self.focus.focus(w, cx)
        }
        cx.notify()
    }
    fn choose_library_menu(
        &mut self,
        menu: LibraryMenu,
        i: usize,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.dismiss_library_menu(w, cx);
        match menu {
            LibraryMenu::Views => self.open_library(VIEWS[i], false, w, cx),
            LibraryMenu::Sort => self.library.edited_first = i == 1,
            LibraryMenu::Filter if i == 0 => self.library.favorites ^= true,
            LibraryMenu::Filter => self.library.notes ^= true,
            LibraryMenu::Settings => self.library.show_edited ^= true,
        }
        self.library.reset_list();
        cx.notify()
    }
    pub(super) fn library_menu_key(
        &mut self,
        menu: LibraryMenu,
        key: &str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let n = menu.labels().len();
        let i = self.library.choice;
        match key {
            "escape" => self.dismiss_library_menu(w, cx),
            "up" => self.library.choice = (i + n - 1) % n,
            "down" | "tab" => self.library.choice = (i + 1) % n,
            "enter" | "space" => self.choose_library_menu(menu, i, w, cx),
            _ => {}
        }
        cx.notify();
        true
    }
    pub(super) fn library_popup(
        &mut self,
        menu: LibraryMenu,
        frame: MenuFrame,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let view = self.library_view().unwrap_or(Recent);
        let panel = MenuFrame::OPAQUE
            .panel()
            .id("library-menu")
            .occlude()
            .track_scroll(&self.library.menu)
            .w(px(FOOTER_WIDTH))
            .children(menu.labels().into_iter().enumerate().map(|(i, label)| {
                MenuFrame::OPAQUE
                    .item(("library-item", i))
                    .when(self.library.choice == i, |el| el.bg(rgb(HOVER)))
                    .child(label)
                    .child(spacer())
                    .when(self.library.checked(view, menu, i), |el| {
                        el.child(icon("notify-check", SIDE_GLYPH))
                    })
                    .on_mouse_move(cx.listener(move |s, _, _, cx| {
                        if s.library.choice != i {
                            s.library.choice = i;
                            cx.notify()
                        }
                    }))
                    .on_click(cx.listener(move |s, _, w, cx| {
                        cx.stop_propagation();
                        s.choose_library_menu(menu, i, w, cx)
                    }))
            }));
        div()
            .id("library-overlay")
            .absolute()
            .inset_0()
            .child(
                div()
                    .id("library-dismiss")
                    .absolute()
                    .inset_0()
                    .occlude()
                    .on_click(cx.listener(|s, _, w, cx| s.dismiss_library_menu(w, cx))),
            )
            .child(
                anchored()
                    .attach(
                        self.library.triggers[menu as usize].bounds(),
                        Anchor::BottomRight,
                    )
                    .anchor(Anchor::TopRight)
                    .offset(point(px(0.), px(SPACE_GAP)))
                    .snap_to_window_with_margin(px(MENU_PAD))
                    .child(self.popup_layers[0].wrap(panel, Origin::TopRight, frame)),
            )
    }

    fn library_action(&self, menu: Option<LibraryMenu>, cx: &mut Context<Self>) -> Stateful<Div> {
        let (name, label, on) = match menu {
            Some(LibraryMenu::Views) => ("sec-more", LIBRARY, false),
            Some(LibraryMenu::Sort) => ("sec-sort", LIB_SORT, self.library.edited_first),
            Some(LibraryMenu::Filter) => (
                "lib-filter",
                LIB_FILTER,
                self.library.notes || self.library.favorites,
            ),
            Some(LibraryMenu::Settings) => ("lib-settings", LIB_SETTINGS, false),
            None => ("lib-search", LIB_SEARCH, self.library.searching),
        };
        let i = menu.map_or(4, |x| x as usize);
        let anchor = self.library.triggers[i].clone();
        button(("library-action", i))
            .size(px(LIB_ACTION))
            .rounded(px(LIB_ACTION_R))
            .px_0()
            .flex_shrink_0()
            .justify_center()
            .text_color(rgb(if on { BLUE } else { MUTED }))
            .child(icon(name, LIB_ACTION - 2. * LIB_ACTION_PAD))
            .when(self.popup.is_none(), |el| {
                el.tracked_tip(anchor.clone(), label, None, TipPlacement::Above, TIP_DELAY)
            })
            .when(self.popup.is_some(), |el| el.track_scroll(&anchor))
            .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
            .on_click(cx.listener(move |s, _, w, cx| {
                if let Some(m) = menu {
                    s.toggle_library_menu(m, w, cx)
                } else {
                    s.search_library(!s.library.searching, w, cx)
                }
            }))
    }
    fn library_actions(
        &mut self,
        view: LibraryView,
        width: f32,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let sort = matches!(view, Favorites | Shared | Private);
        let filter = view != Teamspaces;
        let space = width - LIB_ACTION * (2. + f32::from(filter) + f32::from(sort));
        let progress =
            self.library
                .animation
                .animate(f32::from(self.library.searching), FADE_MS, w, cx);
        let search_width = (space - LIB_ACTION).clamp(0., LIB_QUERY_W) * progress;
        let mut available = space - search_width;
        let measure = |v: LibraryView| {
            let mut run = w.text_style().to_run(v.label().len());
            run.font = font("Segoe UI Variable Display");
            run.font.weight = FontWeight::MEDIUM;
            f32::from(
                w.text_system()
                    .shape_line(v.label().into(), px(TREE_FONT), &[run], None)
                    .width(),
            )
            .ceil()
                + 2. * LIB_ACTION_PAD
        };
        let overflow = available < VIEWS.iter().map(|&v| measure(v)).sum::<f32>();
        if overflow {
            available -= LIB_ACTION
        }
        available -= measure(view);
        let mut bar = row()
            .flex_shrink_0()
            .py(px(LIB_GAP))
            .border_b_1()
            .border_color(rgba(SIDE_DIVIDER_COLOR));
        for (i, v) in VIEWS.into_iter().enumerate() {
            if v != view {
                if measure(v) > available {
                    continue;
                }
                available -= measure(v)
            }
            bar = bar.child(
                button(("library-view", i))
                    .min_w_0()
                    .font_weight(FontWeight::MEDIUM)
                    .when(v == view, |el| el.bg(rgb(HOVER)))
                    .when(v != view, |el| el.text_color(rgb(MUTED)))
                    .child(div().truncate().child(v.label()))
                    .on_click(cx.listener(move |s, e: &ClickEvent, w, cx| {
                        s.open_library(v, e.modifiers().control, w, cx)
                    })),
            );
        }
        bar.when(overflow, |el| {
            el.child(self.library_action(Some(LibraryMenu::Views), cx))
        })
        .child(spacer())
        .when(filter, |el| {
            el.child(self.library_action(Some(LibraryMenu::Filter), cx))
        })
        .when(sort, |el| {
            el.child(self.library_action(Some(LibraryMenu::Sort), cx))
        })
        .child(self.library_action(None, cx))
        .when(self.library.searching || progress > 0., |el| {
            el.child(
                row()
                    .id("library-query")
                    .track_scroll(&self.library.query_box)
                    .opacity(progress)
                    .w(px(search_width))
                    .flex_shrink_0()
                    .overflow_hidden()
                    .text_size(px(LIB_QUERY_FONT))
                    .line_height(px(LIB_QUERY_FONT))
                    .pr(px(LIB_QUERY_END))
                    .mb(px(LIB_QUERY_BOTTOM))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .child(self.library.query.clone()),
                    )
                    .when(!self.library.query.read(cx).content.is_empty(), |el| {
                        el.child(
                            button("library-clear")
                                .size(px(SIDE_GLYPH))
                                .px_0()
                                .justify_center()
                                .child(icon("tab-close", LIB_QUERY_FONT))
                                .on_click(
                                    cx.listener(|s, _, w, cx| s.search_library(false, w, cx)),
                                ),
                        )
                    }),
            )
        })
        .child(self.library_action(Some(LibraryMenu::Settings), cx))
    }
    pub(super) fn library_page(
        &mut self,
        view: LibraryView,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let room = self.document_width(w);
        let (left, right) = if room < 640. {
            (LIB_NARROW, LIB_NARROW)
        } else {
            (LIB_LEFT, LIB_RIGHT)
        };
        let rows = self.library_rows();
        let titlebar = row().h(px(TOPBAR_HEIGHT)).flex_shrink_0().pl(px(7.)).child(
            row()
                .gap(px(LIB_AFTER_TITLE))
                .px(px(6.))
                .child(icon("library", SIDE_GLYPH))
                .child(LIBRARY),
        );
        let header = row()
            .mt(px(LIB_TOP))
            .mb(px(LIB_BOTTOM))
            .gap(px(LIB_GAP))
            .flex_shrink_0()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(px(LIB_TITLE))
                    .line_height(px(LIB_LINE * LIB_TITLE))
                    .font_weight(FontWeight::BOLD)
                    .pt(px(LIB_TITLE_TOP))
                    .px(px(LIB_TITLE_X))
                    .child(LIBRARY),
            )
            .child(
                row()
                    .id("library-create")
                    .cursor_pointer()
                    .rounded(px(LIB_ROW_R))
                    .track_scroll(&self.library.create)
                    .h(px(32.))
                    .px(px(12.))
                    .flex_shrink_0()
                    .bg(rgb(SETUP_BLUE))
                    .hover(|el| el.bg(rgb(BLUE)))
                    .text_color(rgb(0xffffff))
                    .font_weight(FontWeight::MEDIUM)
                    .child(if view == Meetings {
                        LIB_MEETING_CREATE
                    } else {
                        LIB_CREATE
                    })
                    .on_click(cx.listener(move |s, _, w, cx| {
                        s.create(false, w, cx);
                        if view == Meetings {
                            s.page_mut().meeting_note = true;
                            s.save(cx)
                        }
                    })),
            );
        let actions = self.library_actions(view, room - left - right, w, cx);
        let list = column()
            .id("library-list")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.library.scroll)
            .pt(px(LIB_GAP))
            .when(rows.is_empty(), |el| {
                el.child(
                    div()
                        .py(px(LIB_ROW))
                        .text_center()
                        .text_color(rgb(MUTED))
                        .child(PICK_EMPTY),
                )
            })
            .children(rows.into_iter().enumerate().map(|(i, id)| {
                let page = &self.workspace.pages[id];
                row()
                    .id(("library-page", id))
                    .cursor_pointer()
                    .h(px(LIB_ROW))
                    .flex_shrink_0()
                    .px(px(LIB_ROW_X))
                    .rounded(px(LIB_ROW_R))
                    .gap(px(LIB_AFTER_TITLE))
                    .hover(|el| el.bg(rgb(HOVER)))
                    .when(self.library.selected == Some(i), |el| el.bg(rgb(HOVER)))
                    .child(page_icon(page.display_icon()))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .font_weight(FontWeight::MEDIUM)
                            .child(page.name().to_owned()),
                    )
                    .when(self.library.show_edited && room >= 440., |el| {
                        el.child(div().text_color(rgb(MUTED)).child(page.edited_label()))
                    })
                    .on_mouse_move(cx.listener(move |s, _, _, cx| {
                        if s.library.selected.is_some() {
                            s.library.selected = None;
                            cx.notify()
                        }
                    }))
                    .on_click(cx.listener(move |s, e: &ClickEvent, w, cx| {
                        s.open(id, e.modifiers().control, w, cx)
                    }))
            }));
        column()
            .min_w_0()
            .flex_1()
            .text_size(px(TREE_FONT))
            .child(titlebar)
            .child(
                column()
                    .min_h_0()
                    .flex_1()
                    .pl(px(left))
                    .pr(px(right))
                    .child(header)
                    .child(actions)
                    .child(list),
            )
    }
}
