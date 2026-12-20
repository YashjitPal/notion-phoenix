use super::*;
use crate::search::Menu;

impl Nori {
    fn trash_header(&self, cx: &mut Context<Self>) -> Div {
        let query = &self.query.read(cx).content;
        let input = row()
            .w_full()
            .h(px(MENU_FIELD_HEIGHT))
            .py(px(MENU_FIELD_Y))
            .px(px(MENU_FIELD_X))
            .text_size(px(MENU_FONT))
            .line_height(px(MENU_FONT * MENU_LINE_PCT / 100.))
            .border_1()
            .border_color(rgb(if self.search.menu.is_none() {
                BLUE
            } else {
                PRIMARY_BORDER
            }))
            .bg(rgb(CANVAS))
            .rounded(px(MENU_RADIUS))
            .child(div().flex_1().min_w_0().child(self.query.clone()))
            .when(!query.is_empty(), |el| {
                el.child(
                    button("trash-clear-search")
                        .size(px(18.))
                        .px_0()
                        .justify_center()
                        .child(icon("sec-remove", SEARCH_XS))
                        .on_click(cx.listener(|s, _, w, cx| {
                            cx.stop_propagation();
                            s.query.update(cx, |q, cx| q.set(String::new(), w, cx));
                            s.trash.reset_list();
                            s.close_filter(w, cx)
                        })),
                )
            });
        column()
            .pt(px(TRASH_HEADER))
            .flex_shrink_0()
            .child(div().mx(px(TRASH_FILTER_X)).py(px(MENU_PAD)).child(input))
            .child(
                row()
                    .id("trash-filters")
                    .overflow_x_scroll()
                    .track_scroll(&self.search.strip)
                    .mx(px(TRASH_FILTER_X))
                    .my(px(TRASH_FILTER_Y))
                    .gap(px(TRASH_FILTER_GAP))
                    .children(
                        [Menu::Person, Menu::Page, Menu::Team].map(|m| self.search_pill(m, cx)),
                    ),
            )
    }
    fn trash_item(&self, i: usize, id: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let page = &self.workspace.pages[id];
        let path = self
            .workspace
            .trash_path(id)
            .into_iter()
            .map(|a| self.workspace.pages[a].name())
            .collect::<Vec<_>>()
            .join(" / ");
        let mut name = column()
            .flex_1()
            .min_w_0()
            .child(div().truncate().child(page.name().to_string()));
        if !path.is_empty() {
            name = name.child(
                div()
                    .truncate()
                    .text_size(px(CAPTION_FONT))
                    .text_color(rgb(MUTED))
                    .child(path),
            );
        }
        let mut buttons = row().flex_shrink_0().gap(px(TRASH_ACTION_GAP));
        for (delete, tip, glyph) in [
            (false, TRASH_RESTORE, "page-undo"),
            (true, TRASH_CLEAR, "trash-delete"),
        ] {
            let handle = if i != 0 {
                ScrollHandle::new()
            } else if delete {
                self.trash.first_delete.clone()
            } else {
                self.trash.first_restore.clone()
            };
            buttons = buttons.child(
                button((glyph, id))
                    .size(px(TRASH_BTN))
                    .px_0()
                    .justify_center()
                    .tracked_tip(handle, tip, None, TipPlacement::Below, SEARCH_TIP_MS)
                    .child(icon(glyph, TRASH_ACTION_ICON))
                    .on_click(cx.listener(move |s, _, w, cx| {
                        cx.stop_propagation();
                        if s.search.menu.is_some() {
                            s.close_filter(w, cx)
                        } else if delete {
                            s.trash_confirm(id, w, cx)
                        } else {
                            s.trash_restore(id, w, cx)
                        }
                    })),
            );
        }
        MenuFrame::OPAQUE
            .item(("trash-item", id))
            .h_auto()
            .min_h(px(MENU_ROW))
            .py(px(BLOCK_PAD_Y))
            .when(self.trash.cursor == Some(i), |e| e.bg(rgb(HOVER)))
            .child(icons::page_symbol(page.display_icon(), TRASH_RESULT_ICON))
            .child(name)
            .child(buttons)
            .on_mouse_move(cx.listener(move |s, _: &MouseMoveEvent, _, cx| {
                if s.search.menu.is_none() && s.trash.cursor != Some(i) {
                    s.trash.cursor = Some(i);
                    cx.notify()
                }
            }))
            .on_click(cx.listener(move |s, _, w, cx| {
                cx.stop_propagation();
                if s.search.menu.is_some() {
                    s.close_filter(w, cx)
                } else {
                    s.trash_view(id, w, cx)
                }
            }))
    }
    fn trash_results(&self, cx: &mut Context<Self>) -> Div {
        let ids = self.trash_ids(cx);
        if ids.is_empty() {
            let searching = !self.query.read(cx).content.is_empty();
            return column()
                .flex_1()
                .min_h_0()
                .items_center()
                .justify_center()
                .gap(px(TRASH_ICON_GAP))
                .child(icon(
                    if searching { "trash-empty" } else { "trash" },
                    SEARCH_GLASS,
                ))
                .child(
                    column()
                        .max_w(px(TRASH_EMPTY_WIDTH))
                        .gap(px(TRASH_EMPTY_GAP))
                        .items_center()
                        .child(div().font_weight(FontWeight::SEMIBOLD).child(if searching {
                            TRASH_MISS
                        } else {
                            TRASH_NONE
                        }))
                        .when(searching, |e| {
                            e.child(div().text_color(rgb(LABEL)).child(TRASH_CHECK))
                        }),
                );
        }
        let more = self.trash.limit < ids.len();
        let list = column()
            .id("trash-rows")
            .min_h_0()
            .flex_1()
            .overflow_y_scroll()
            .track_scroll(&self.trash.rows)
            .px(px(MENU_PAD))
            .gap(px(MENU_GAP))
            .children(
                ids.into_iter()
                    .take(self.trash.limit)
                    .enumerate()
                    .map(|(i, id)| self.trash_item(i, id, cx)),
            )
            .when(more, |el| {
                el.on_scroll(cx.listener(|_, _, w, cx| {
                    let weak = cx.weak_entity();
                    w.on_next_frame(move |_, cx| {
                        let _ = weak.update(cx, |s, cx| {
                            let rows = &s.trash.rows;
                            if s.popup == Some(Popup::Trash)
                                && rows.max_offset().y + rows.offset().y <= px(TRASH_MORE)
                            {
                                s.trash.limit += TRASH_LIMIT as usize;
                                cx.notify()
                            }
                        });
                    });
                }))
            });
        row()
            .flex_1()
            .min_h_0()
            .items_stretch()
            .child(list)
            .child(self.scrollbar("trash-scroll", &self.trash.rows, cx))
    }
    pub(super) fn trash_banner(&self, id: usize, cx: &mut Context<Self>) -> Div {
        let p = &self.workspace.pages[id];
        column()
            .flex_shrink_0()
            .child(
                row()
                    .h(px(TOPBAR_HEIGHT))
                    .gap(px(MENU_ICON_GAP))
                    .px(px(MENU_INSET))
                    .child(
                        button("trash-return")
                            .child(icon("left", SEARCH_BTN_ICON))
                            .child(TRASH_BACK)
                            .on_click(cx.listener(|s, _, w, cx| s.trash_back(w, cx))),
                    )
                    .child(page_icon(p.display_icon()))
                    .child(div().truncate().child(p.name().to_owned())),
            )
            .child(
                row()
                    .h(px(TOPBAR_HEIGHT))
                    .justify_center()
                    .gap(px(MENU_ICON_GAP))
                    .text_size(px(MENU_FONT))
                    .bg(rgba(0xf36b601c))
                    .child(icon("trash-delete", TRASH_ACTION_ICON))
                    .child(TRASH_IN)
                    .child(
                        button("trash-restore-page")
                            .border_1()
                            .border_color(crate::theme::border())
                            .child(TRASH_RESTORE)
                            .on_click(cx.listener(move |s, _, w, cx| s.trash_restore(id, w, cx))),
                    )
                    .child(
                        button("trash-delete-page")
                            .border_1()
                            .border_color(crate::theme::border())
                            .child(TRASH_CLEAR)
                            .on_click(cx.listener(move |s, _, w, cx| s.trash_confirm(id, w, cx))),
                    ),
            )
    }
    pub(super) fn trash_popup(
        &mut self,
        frame: MenuFrame,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let mut overlay = div().id("trash-overlay").absolute().inset_0();
        if self.trash_preview().is_none() {
            let screen = w.viewport_size();
            let retention =
                "Pages stay in local Trash until you restore or permanently delete them.";
            let footer = row()
                .flex_shrink_0()
                .border_t_1()
                .border_color(crate::theme::border())
                .bg(rgba(TRASH_FOOT_TINT))
                .pl(px(TRASH_FOOT_START + MENU_PAD))
                .pr(px(TRASH_FOOT_END + MENU_PAD))
                .py(px(MENU_PAD * 2.))
                .text_size(px(CAPTION_FONT))
                .text_color(rgb(LABEL))
                .child(retention);
            let panel = menu()
                .id("trash-panel")
                .track_scroll(&self.trash.panel)
                .w(px(TRASH_WIDTH).min(screen.width))
                .h((screen.height - px(tab_height(w))) * (TRASH_VH / 100.))
                .p_0()
                .occlude()
                .overflow_hidden()
                .line_height(px(MENU_FONT * MENU_LINE_PCT / 100.))
                .on_click(cx.listener(|s, _, w, cx| {
                    cx.stop_propagation();
                    if s.search.menu.is_some() {
                        s.close_filter(w, cx)
                    }
                }))
                .child(self.trash_header(cx))
                .child(self.trash_results(cx))
                .child(footer);
            let trigger = self.trash.trigger.bounds();
            let at = if (self.panel.docked() || self.panel.preview) && trigger.size.width > px(0.) {
                point(trigger.right(), trigger.top().max(px(tab_height(w))))
            } else {
                point(px(self.panel.reserved), px(tab_height(w) + TOPBAR_HEIGHT))
            };
            overlay = overlay
                .occlude()
                .on_click(cx.listener(|s, _, w, cx| s.trash_back(w, cx)))
                .child(
                    if self.trash.from_footer {
                        anchored()
                            .attach(self.footer.grid.bounds(), Anchor::TopLeft)
                            .anchor(Anchor::BottomLeft)
                            .offset(point(px(0.), px(-FOOTER_TRASH_GAP)))
                            .snap_to_window_with_margin(px(MENU_PAD))
                    } else {
                        anchored().position(at).anchor(Anchor::TopLeft)
                    }
                    .child(self.popup_layers[0].wrap(
                        panel,
                        Origin::Fade,
                        frame,
                    )),
                );
            if let Some(menu) = self.search.menu {
                overlay = overlay.child(self.filter_popup(menu, w, cx));
            }
        }
        overlay
    }
}
