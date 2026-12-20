use super::*;
use crate::search::{Menu, Pill};

impl Nori {
    pub(super) fn search_pill(&self, kind: Menu, cx: &mut Context<Self>) -> Stateful<Div> {
        let filters = &self.search.filters;
        let (label, glyph, value) = match kind {
            Menu::Title => (PILL_TITLE, "pill-textFormat", String::new()),
            Menu::Person => (
                if self.popup == Some(Popup::Trash) {
                    TRASH_AUTHOR
                } else {
                    PILL_PERSON
                },
                "pill-person",
                if filters.me {
                    "You".into()
                } else {
                    String::new()
                },
            ),
            Menu::Team => (TRASH_TEAMS, "pill-teamspace", String::new()),
            Menu::Page => (
                PILL_PAGE,
                "pill-pageEmpty",
                filters
                    .parents
                    .iter()
                    .filter_map(|&i| self.workspace.pages.get(i))
                    .map(Page::name)
                    .collect::<Vec<_>>()
                    .join(", "),
            ),
            Menu::Date => (
                PILL_DATE,
                "pill-viewCalendar",
                filters.range.map_or_else(String::new, |r| r.label()),
            ),
            Menu::Add => (PILL_ADD, "pill-plusSmall", String::new()),
            _ => unreachable!(),
        };
        let enabled = !value.is_empty() || kind == Menu::Title && filters.title;
        let tint = if enabled {
            FONT_SELECTED
        } else if kind == Menu::Add {
            MUTED
        } else {
            LABEL
        };
        let text = if value.is_empty() || self.popup == Some(Popup::Trash) {
            label.to_owned()
        } else {
            format!("{label}: {value}")
        };
        row()
            .id(("filter", kind as usize))
            .cursor_pointer()
            .hover(move |h| {
                if enabled {
                    let mut active = rgba(PILL_TINT);
                    active.a = (active.a * 1.5).min(1.);
                    h.bg(active)
                } else {
                    h.bg(rgba(SIDE_INTERACTIVE))
                }
            })
            .track_scroll(self.search.anchor(kind))
            .h(px(PILL_HEIGHT))
            .flex_shrink_0()
            .px(px(PILL_PAD))
            .gap(px(PILL_GAP))
            .rounded(px(PILL_RADIUS))
            .text_color(rgb(tint))
            .text_size(px(PILL_FONT))
            .line_height(px(PILL_HEIGHT))
            .when(enabled, |e| e.bg(rgba(PILL_TINT)))
            .when(kind == Menu::Add && self.search.menu == Some(kind), |e| {
                e.bg(rgba(SIDE_INTERACTIVE))
            })
            .when(kind == Menu::Add, |e| {
                e.pl(px(ADD_FILTER_L))
                    .pr(px(ADD_FILTER_R))
                    .rounded(px(ADD_FILTER_RADIUS))
            })
            .child(
                icon(
                    glyph,
                    if kind == Menu::Add {
                        SEARCH_XS
                    } else {
                        SEARCH_BTN_ICON
                    },
                )
                .text_color(rgb(tint)),
            )
            .child(div().max_w(px(PILL_LABEL_W)).truncate().child(text))
            .when(!matches!(kind, Menu::Title | Menu::Add), |e| {
                e.child(icon("pill-arrowChevronSingleDownSmall", SEARCH_XS).text_color(rgb(tint)))
            })
            .on_click(cx.listener(move |s, _, w, cx| {
                cx.stop_propagation();
                s.open_filter(kind, w, cx)
            }))
    }

    pub(super) fn filter_bar(&self, amount: f32, cx: &mut Context<Self>) -> Stateful<Div> {
        let mut bar = row()
            .id("search-filters")
            .flex_shrink_0()
            .w_full()
            .h(px(FILTER_HEIGHT))
            .relative()
            .top(px(-FILTER_OFFSET * (1. - amount)))
            .gap(px(PILL_GAP))
            .px(px(PILL_X))
            .py(px(PILL_Y))
            .overflow_x_scroll()
            .track_scroll(&self.search.strip);
        for pill in self.workspace.filter_order.0 {
            let label = match pill {
                Pill::Person => PILL_PERSON,
                Pill::Title => PILL_TITLE,
                Pill::Page => PILL_PAGE,
            };
            bar = bar.child(
                self.search_pill(pill.menu(), cx)
                    .on_drag(pill, move |_, _, _, cx| {
                        cx.new(|_| DragPreview(label.to_owned()))
                    })
                    .drag_over::<Pill>(
                        move |e, p, _, _| if *p != pill { e.bg(rgba(DROP_ONTO)) } else { e },
                    )
                    .on_drop(cx.listener(move |s, from: &Pill, _, cx| {
                        s.workspace.filter_order.move_to(*from, pill);
                        s.save(cx)
                    })),
            );
        }
        bar.child(self.search_pill(
            if self.search.date_chip {
                Menu::Date
            } else {
                Menu::Add
            },
            cx,
        ))
    }

    pub(super) fn result_header(&self, count: usize, recent: bool, cx: &mut Context<Self>) -> Div {
        let title = if recent {
            RESULT_PAGES.to_owned()
        } else {
            (if count >= 100 {
                RESULT_LIMIT
            } else {
                RESULT_COUNT
            })
            .replace("{count}", &count.to_string())
        };
        row()
            .flex_shrink_0()
            .justify_between()
            .px(px(MENU_INSET))
            .mt(px(CAPTION_TOP))
            .mb(px(CAPTION_BOTTOM))
            .text_color(rgb(LABEL))
            .text_size(px(CAPTION_FONT))
            .font_weight(FontWeight(CAPTION_WEIGHT))
            .line_height(px(CAPTION_FONT * MENU_LINE_PCT / 100.))
            .child(title)
            .when(!recent, |e| {
                e.child(
                    button("search-sort")
                        .px_0()
                        .h(px(SORT_FONT * SORT_LINE / 100.))
                        .gap(px(SORT_GAP))
                        .text_size(px(SORT_FONT))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(LABEL))
                        .track_scroll(self.search.anchor(Menu::Sort))
                        .child(self.search.filters.sort.label())
                        .child(icon("down", SEARCH_XS))
                        .on_click(cx.listener(|s, _, w, cx| {
                            cx.stop_propagation();
                            s.open_filter(Menu::Sort, w, cx)
                        })),
                )
            })
    }

    pub(super) fn search_footer(&self, cx: &mut Context<Self>) -> Div {
        let key = |binding, label: &'static str| {
            row()
                .gap(px(SEARCH_KEY_GAP))
                .child(hint(binding))
                .child(label)
        };
        row()
            .flex_shrink_0()
            .border_t_1()
            .border_color(crate::theme::border())
            .mt(px(1.))
            .py(px(SEARCH_FOOT_Y))
            .pl(px(SEARCH_FOOT_L))
            .pr(px(SEARCH_FOOT_R))
            .gap(px(SEARCH_HELP_GAP))
            .text_size(px(CAPTION_FONT))
            .text_color(rgb(MUTED))
            .child(
                row()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .gap(px(SEARCH_HELP_GAP))
                    .child(key("Ctrl + Enter", SEARCH_NEW))
                    .child(key("Ctrl + L", SEARCH_COPY)),
            )
            .child(
                button("search-settings")
                    .size(px(MENU_ROW))
                    .px_0()
                    .justify_center()
                    .tracked_tip(
                        self.search.anchor(Menu::Settings).clone(),
                        SEARCH_SETTINGS,
                        None,
                        TipPlacement::Above,
                        SEARCH_TIP_MS,
                    )
                    .child(icon("search-settings", 16.))
                    .on_click(cx.listener(|s, _, w, cx| {
                        cx.stop_propagation();
                        s.open_filter(Menu::Settings, w, cx)
                    })),
            )
    }

    fn filter_choice(
        &self,
        kind: Menu,
        i: usize,
        label: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let cursor = if kind == Menu::DateField {
            self.search.field_cursor
        } else {
            self.search.cursor
        };
        MenuFrame::OPAQUE
            .item(("filter-choice", kind as usize * 100000 + i))
            .when(
                cursor == i && self.search.field_menu == (kind == Menu::DateField),
                |e| e.bg(rgb(HOVER)),
            )
            .when(kind == Menu::Add, |e| {
                e.child(icon("search-calendar", SEARCH_BTN_ICON))
            })
            .child(div().truncate().min_w_0().child(label.into()))
            .on_mouse_move(cx.listener(move |s, _: &MouseMoveEvent, _, cx| {
                let cursor = if kind == Menu::DateField {
                    &mut s.search.field_cursor
                } else {
                    &mut s.search.cursor
                };
                if *cursor != i {
                    *cursor = i;
                    cx.notify()
                }
            }))
            .on_click(cx.listener(move |s, _, w, cx| {
                cx.stop_propagation();
                if s.search.field_menu && kind != Menu::DateField {
                    s.search.field_menu = false;
                    cx.notify();
                    return;
                }
                s.select_filter(i, w, cx)
            }))
    }
    fn tokens(&self, kind: Menu, w: &Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let people = kind == Menu::Person;
        let mut field = row()
            .flex_wrap()
            .gap(px(4.))
            .p(px(4.))
            .rounded(px(MENU_RADIUS))
            .border_2()
            .border_color(rgb(BLUE))
            .max_h(w.viewport_size().height * (TOKEN_LIST_VH / 100.))
            .id("selected-filters")
            .overflow_y_scroll()
            .flex_shrink_0();
        let tokens = if kind == Menu::Team {
            vec![]
        } else if people {
            vec![0; usize::from(self.search.filters.me)]
        } else {
            self.search.filters.parents.clone()
        };
        for id in tokens {
            let label = if people {
                "You"
            } else {
                self.workspace.pages[id].name()
            };
            field = field.child(
                row()
                    .max_w_full()
                    .gap(px(3.))
                    .rounded(px(4.))
                    .pl(px(5.))
                    .bg(rgb(HOVER))
                    .child(div().truncate().child(label.to_owned()))
                    .child(
                        button(("remove-token", id))
                            .size(px(18.))
                            .px_0()
                            .justify_center()
                            .child(icon("sec-remove", 14.))
                            .on_click(cx.listener(move |s, _, w, cx| {
                                cx.stop_propagation();
                                if people {
                                    s.search.filters.me = false
                                } else {
                                    s.search.filters.parents.retain(|&p| p != id)
                                }
                                s.filter_input.read(cx).focus_handle(cx).focus(w, cx);
                                s.filter_changed(cx)
                            })),
                    ),
            );
        }
        field = field.child(
            div()
                .min_w(px(78.))
                .flex_1()
                .line_height(px(20.))
                .child(self.filter_input.clone()),
        );
        let mut candidates = column()
            .id("filter-options")
            .overflow_y_scroll()
            .min_h_0()
            .max_h(w.viewport_size().height * (TOKEN_LIST_VH / 100.))
            .track_scroll(&self.search.items);
        let ids = self.filter_candidates(cx);
        if ids.is_empty() {
            candidates = candidates.child(
                div()
                    .px(px(MENU_INSET))
                    .py(px(MENU_PAD))
                    .text_color(rgb(MUTED))
                    .child(TOKEN_NONE),
            );
        }
        for (i, &id) in ids.iter().enumerate() {
            let symbol = if people {
                icon("search-person", SEARCH_BTN_ICON).into_any_element()
            } else {
                page_icon(self.workspace.pages[id].display_icon()).into_any_element()
            };
            let label = if people {
                "You"
            } else {
                self.workspace.pages[id].name()
            };
            candidates = candidates.child(
                MenuFrame::OPAQUE
                    .item(("candidate", id))
                    .when(self.search.cursor == i, |e| e.bg(rgb(HOVER)))
                    .child(symbol)
                    .child(div().truncate().child(label.to_owned()))
                    .on_mouse_move(cx.listener(move |s, _: &MouseMoveEvent, _, cx| {
                        if s.search.cursor != i {
                            s.search.cursor = i;
                            cx.notify()
                        }
                    }))
                    .on_click(cx.listener(move |s, _, w, cx| {
                        cx.stop_propagation();
                        s.select_filter(i, w, cx)
                    })),
            );
        }
        MenuFrame::OPAQUE
            .panel()
            .id("token-panel")
            .w(px(TOKEN_W))
            .max_h(w.viewport_size().height * (TOKEN_VH / 100.))
            .child(div().p(px(4.)).child(field))
            .child(candidates)
    }

    fn date_picker(&self, w: &Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let state = &self.search;
        let month = state.month();
        let mut menu = MenuFrame::OPAQUE
            .panel()
            .id("dates")
            .w(px(7. * DAY_SIZE + 2. * (DAY_PAD + MENU_PAD)))
            .max_h(w.viewport_size().height * (POPUP_VH / 100.))
            .overflow_y_scroll()
            .child(
                row()
                    .justify_between()
                    .flex_shrink_0()
                    .px(px(DATE_INSET))
                    .pt(px(DATE_TOP))
                    .pb(px(DATE_BOTTOM))
                    .text_color(rgb(LABEL))
                    .font_weight(FontWeight::MEDIUM)
                    .text_size(px(DATE_FONT))
                    .line_height(px(DATE_LINE))
                    .child(
                        button("date-field")
                            .track_scroll(state.anchor(Menu::DateField))
                            .h(px(DATE_LINE))
                            .rounded(px(DATE_RADIUS))
                            .gap(px(DATE_INSET))
                            .px(px(DATE_INSET))
                            .child(DATE_FIELDS[state.filters.field as usize])
                            .child(icon("down", SEARCH_XS))
                            .on_click(cx.listener(|s, _, _, cx| {
                                cx.stop_propagation();
                                s.search.field_menu = !s.search.field_menu;
                                s.search.field_cursor = s.search.filters.field as usize;
                                cx.notify()
                            })),
                    )
                    .child(
                        button("date-clear")
                            .px(px(DATE_INSET))
                            .rounded(px(DATE_RADIUS))
                            .h(px(DATE_LINE))
                            .child(DATE_CLEAR)
                            .on_click(cx.listener(|s, _, _, cx| {
                                cx.stop_propagation();
                                s.search.filters.range = None;
                                s.search.start = None;
                                s.search.hover = None;
                                s.filter_changed(cx)
                            })),
                    ),
            );
        for (i, label) in DATE_QUICK.iter().enumerate() {
            menu = menu.child(self.filter_choice(Menu::Date, i, *label, cx));
        }
        let start = state.start.or_else(|| state.filters.range.map(|r| r.start));
        let end = if state.start.is_some() {
            state.hover
        } else {
            state.filters.range.map(|r| r.end)
        };
        let grid = day_grid::Month {
            month,
            start,
            end,
            calendar: &state.calendar,
            editing: false,
            timed: false,
            choosing: state.start.is_some(),
        }
        .render(cx);
        menu.child(div().flex_shrink_0().h(px(1.)).bg(crate::theme::border()))
            .child(grid)
            .child(div().flex_shrink_0().h(px(1.)).bg(crate::theme::border()))
            .child(self.filter_choice(Menu::Date, DATE_QUICK.len(), DATE_REMOVE, cx))
    }

    pub(super) fn filter_popup(
        &mut self,
        kind: Menu,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let state = &self.search;
        let trigger = state.anchor(kind).bounds();
        let mut root = div().id("search-filter-overlay").absolute().inset_0();
        if trigger.size.width <= px(0.) {
            w.request_animation_frame();
            return root;
        }
        let mut panel = match kind {
            Menu::Add => MenuFrame::OPAQUE
                .panel()
                .id("add-filter")
                .w(px(ADD_FILTER_W))
                .max_h(px(ADD_FILTER_H))
                .child(self.filter_choice(kind, 0, PILL_DATE, cx)),
            Menu::Sort => {
                let mut menu = MenuFrame::OPAQUE.panel().id("sort").min_w(px(180.));
                for (i, label) in SORT_OPTIONS.iter().enumerate() {
                    menu = menu.child(self.filter_choice(kind, i, *label, cx));
                }
                menu
            }
            Menu::Person | Menu::Page | Menu::Team => self.tokens(kind, w, cx),
            Menu::Date => self.date_picker(w, cx),
            Menu::Settings => {
                let switch = actions::toggle(
                    self.workspace.saved_search.is_some(),
                    &mut self.search.switch,
                    w,
                    cx,
                );
                MenuFrame::OPAQUE
                    .panel()
                    .id("sticky")
                    .w(px(SEARCH_SETTINGS_W))
                    .child(
                        self.filter_choice(kind, 0, SEARCH_KEEP, cx)
                            .child(div().flex_1())
                            .child(switch),
                    )
            }
            _ => unreachable!(),
        };
        panel = panel
            .track_scroll(&self.search.popup)
            .occlude()
            .on_click(cx.listener(|s, _, _, cx| {
                cx.stop_propagation();
                if s.search.field_menu {
                    s.search.field_menu = false;
                    cx.notify()
                }
            }));
        let (from, to, dy, origin) = match kind {
            Menu::Settings => (
                Anchor::TopRight,
                Anchor::BottomRight,
                -SEARCH_SETTINGS_GAP,
                Origin::BottomRight,
            ),
            Menu::Person | Menu::Page | Menu::Team => {
                (Anchor::BottomLeft, Anchor::TopLeft, 0., Origin::Fade)
            }
            Menu::Date => (Anchor::BottomLeft, Anchor::TopLeft, 0., Origin::TopLeft),
            _ => (
                Anchor::BottomLeft,
                Anchor::TopLeft,
                SEARCH_FILTER_GAP,
                Origin::TopLeft,
            ),
        };
        let frame = self.popup_layers[1].frame(self.popup.unwrap(), w, cx);
        root = root.child(
            anchored()
                .attach(trigger, from)
                .anchor(to)
                .offset(point(px(0.), px(dy)))
                .child(self.popup_layers[1].wrap(panel, origin, frame)),
        );
        if self.search.field_menu {
            let mut menu = MenuFrame::OPAQUE
                .panel()
                .id("date-kind")
                .occlude()
                .w(px(DATE_KIND_W));
            for (i, label) in DATE_FIELDS.iter().enumerate() {
                menu = menu.child(self.filter_choice(Menu::DateField, i, *label, cx));
            }
            let frame = self.popup_layers[2].frame(self.popup.unwrap(), w, cx);
            root = root.child(
                anchored()
                    .attach(
                        self.search.anchor(Menu::DateField).bounds(),
                        Anchor::BottomLeft,
                    )
                    .anchor(Anchor::TopLeft)
                    .child(self.popup_layers[2].wrap(menu, Origin::TopLeft, frame)),
            );
        }
        root
    }
}
