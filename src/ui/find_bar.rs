use super::*;

fn nav(
    glyph: &'static str,
    label: &'static str,
    key: &'static str,
    active: bool,
    disabled: bool,
) -> Stateful<Div> {
    row()
        .id(glyph)
        .justify_center()
        .flex_shrink_0()
        .size(px(ICON_SM + 2. * FIND_ICON_PAD))
        .rounded(px(MENU_RADIUS))
        .text_color(rgb(if active { BLUE } else { LABEL }))
        .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
        .when(!disabled, |el| {
            el.cursor_pointer().hover(move |el| {
                if active {
                    el.bg(rgba(PILL_TINT))
                } else {
                    el.bg(rgb(HOVER))
                }
            })
        })
        .when(disabled, |el| el.cursor(CursorStyle::OperationNotAllowed))
        .child(icon(glyph, ICON_SM))
        .tip(
            label,
            (!disabled).then_some(key),
            TipPlacement::Find,
            TIP_DELAY,
        )
}

impl Nori {
    pub(super) fn find_bar(&mut self, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let locked = self.page().locked;
        let f = &mut self.editor_state.find;
        let frame = f.layer.frame_for((), FIND_OPEN_MS, w, cx);
        let t = f.animation.animate(f32::from(f.replace), FIND_MS, w, cx);
        let query = &self.find_query.read(cx).content;
        let empty = f.hits.is_empty();
        let mut top = row().gap(px(FIND_GAP)).px(px(FIND_X)).child(
            div()
                .flex_1()
                .min_w_0()
                .py(px(FIND_PAD))
                .child(self.find_query.clone()),
        );
        if !empty {
            top = top
                .child(
                    row()
                        .flex_shrink_0()
                        .gap(px(FIND_COUNT_GAP))
                        .text_size(rems(FIND_COUNT_REM))
                        .text_color(rgb(MUTED))
                        .child((f.current + 1).to_string())
                        .child(FIND_OF)
                        .child(f.hits.len().to_string()),
                )
                .child(
                    row()
                        .flex_shrink_0()
                        .gap(px(FIND_NAV_GAP))
                        .child(
                            nav("find-prev", FIND_UP, "Shift+Enter", false, false)
                                .on_click(cx.listener(|s, _, _, cx| s.next_match(-1, cx))),
                        )
                        .child(
                            nav("find-next", FIND_DOWN, "Enter", false, false)
                                .on_click(cx.listener(|s, _, _, cx| s.next_match(1, cx))),
                        )
                        .child(
                            nav(
                                "find-toggle",
                                if locked { FIND_LOCKED } else { FIND_TOGGLE },
                                "Ctrl+Alt+F",
                                f.replace,
                                locked,
                            )
                            .track_scroll(&f.toggle)
                            .when(!locked, |el| {
                                el.on_click(cx.listener(|s, _, w, cx| s.toggle_replace(w, cx)))
                            }),
                        ),
                );
        } else if !query.is_empty() && f.pending.is_none() {
            top = top.child(
                div()
                    .flex_shrink_0()
                    .text_size(px(FIND_EMPTY_FONT))
                    .text_color(rgb(MUTED))
                    .child(NOT_FOUND),
            );
        }
        top = top.child(
            nav("find-close", FIND_CLOSE, "Esc", false, false)
                .on_click(cx.listener(|s, _, w, cx| s.close_find(w, cx))),
        );
        let mut panel = column()
            .id("find-panel")
            .track_scroll(&f.panel)
            .occlude()
            .bg(rgb(POPOVER))
            .text_size(px(FIND_FONT))
            .line_height(px(FIND_FONT * MENU_LINE_PCT / 100.))
            .rounded(px(FIND_RADIUS))
            .w(px(FIND_WIDTH))
            .shadow(popup_shadow())
            .on_mouse_down_out(cx.listener(|s, _, w, cx| s.close_find(w, cx)))
            .child(top);
        if !locked && (f.replace || t > 0.) {
            let button_height = REPLACE_FONT * MENU_LINE_PCT / 100. + REPLACE_Y * 2.;
            let height = FIND_RULE
                + REPLACE_PAD * 2.
                + FIND_FONT * MENU_LINE_PCT / 100.
                + REPLACE_GAP
                + button_height;
            let enabled =
                f.replace && !query.is_empty() && *query != self.replace_query.read(cx).content;
            let action = |label: &'static str, enabled: bool| {
                row()
                    .id(label)
                    .flex_shrink_0()
                    .rounded(px(REPLACE_RADIUS))
                    .px(px(MENU_INSET))
                    .h(px(button_height))
                    .text_size(px(REPLACE_FONT))
                    .gap(px(REPLACE_BTN_GAP))
                    .child(label)
                    .when(enabled, |el| el.cursor_pointer())
                    .when(!enabled, |el| {
                        el.opacity(0.5).cursor(CursorStyle::OperationNotAllowed)
                    })
                    .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
            };
            let body = column()
                .flex_shrink_0()
                .p(px(REPLACE_PAD))
                .gap(px(REPLACE_GAP))
                .child(div().w_full().child(self.replace_query.clone()))
                .child(
                    row()
                        .justify_end()
                        .gap(px(REPLACE_BTN_GAP))
                        .child(
                            action(FIND_ALL, enabled)
                                .track_scroll(&f.all)
                                .text_color(rgb(LABEL))
                                .when(enabled, |el| {
                                    el.hover(|el| el.bg(rgb(HOVER))).on_click(
                                        cx.listener(|s, _, w, cx| s.replace_matches(true, w, cx)),
                                    )
                                }),
                        )
                        .child(
                            action(FIND_REPLACE, enabled && !empty)
                                .bg(rgb(BLUE))
                                .text_color(gpui::rgb(0xffffff))
                                .child(icon("wrap", ICON_SM))
                                .when(enabled && !empty, |el| {
                                    el.on_click(
                                        cx.listener(|s, _, w, cx| s.replace_matches(false, w, cx)),
                                    )
                                }),
                        ),
                );
            panel = panel.child(
                column()
                    .overflow_hidden()
                    .h(px(height * t))
                    .child(
                        div()
                            .flex_shrink_0()
                            .h(px(FIND_RULE))
                            .bg(crate::theme::border()),
                    )
                    .child(body),
            );
        }
        // The CSS outline sits outside the 280px panel.
        let shell = div()
            .p(px(FIND_OUTLINE))
            .rounded(px(FIND_RADIUS + FIND_OUTLINE))
            .bg(rgba(PILL_TINT))
            .child(panel);
        div()
            .absolute()
            .right(px(FIND_RIGHT - FIND_OUTLINE))
            .top(px(
                tab_height(w) + TOPBAR_HEIGHT + FIND_OFFSET - FIND_OUTLINE
            ))
            .child(f.layer.wrap(shell, Origin::Find, frame))
    }
}
