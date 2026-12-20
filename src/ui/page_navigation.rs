use super::*;
use crate::pages::Destination;

fn slash() -> Div {
    div()
        .flex_shrink_0()
        .px(px(3.))
        .text_color(rgb(MUTED))
        .child("/")
}

impl Nori {
    pub(super) fn breadcrumbs(&self, room: f32, cx: &mut Context<Self>) -> Div {
        self.page_trail(self.id(), Some(room), cx)
    }
    pub(super) fn block_crumbs(&self, id: usize, cx: &mut Context<Self>) -> Div {
        self.page_trail(id, None, cx)
    }
    fn page_trail(&self, page: usize, toolbar: Option<f32>, cx: &mut Context<Self>) -> Div {
        let ancestors = self.workspace.ancestors(page);
        let (limit, parent_max, current_max) = if toolbar.is_some() {
            (CRUMB_LIMIT, CRUMB_PARENT_MAX, CRUMB_MAX)
        } else {
            (BLOCK_CRUMB_LIMIT, BLOCK_PARENT_MAX, BLOCK_CRUMB_MAX)
        };
        let mut trail = row()
            .min_w_0()
            .overflow_hidden()
            .when_some(toolbar, |el, room| el.max_w(px((room - 320.).max(50.))))
            .when(toolbar.is_none(), |el| {
                el.flex_1()
                    .py(px(CAPTION_BLOCK_PAD_Y))
                    .px(px(CAPTION_BLOCK_PAD_X))
            });
        let count = ancestors.len();
        for (index, id) in ancestors.into_iter().enumerate() {
            if count > limit as usize && index > 0 && index + 1 < count {
                if index == 1 {
                    trail = trail
                        .child(
                            button("crumb-overflow")
                                .flex_shrink_0()
                                .child(icon("more", 16.))
                                .on_click(cx.listener(|s, e: &ClickEvent, w, cx| {
                                    s.menu_anchor = e.position();
                                    s.show(Popup::Ancestors, w, cx)
                                })),
                        )
                        .child(slash())
                }
                continue;
            }
            let p = &self.workspace.pages[id];
            trail = trail
                .child(
                    button(("ancestor", id))
                        .max_w(px(parent_max))
                        .min_w_0()
                        .pl(px(CRUMB_START))
                        .pr(px(CRUMB_END))
                        .py(px(CRUMB_PAD_Y))
                        .child(page_icon(p.display_icon()))
                        .child(div().truncate().min_w_0().child(p.name().to_string()))
                        .on_click(cx.listener(move |s, e: &ClickEvent, w, cx| {
                            s.open(id, e.modifiers().control, w, cx)
                        }))
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener(move |s, e: &MouseDownEvent, w, cx| {
                                s.open_row(id, false, e.position, w, cx);
                            }),
                        ),
                )
                .child(slash())
        }
        let p = &self.workspace.pages[page];
        if toolbar.is_none() {
            return trail.child(
                row()
                    .min_w_0()
                    .max_w(px(current_max))
                    .pl(px(CRUMB_START))
                    .pr(px(CRUMB_END))
                    .py(px(CRUMB_PAD_Y))
                    .gap(px(6.))
                    .child(page_icon(p.display_icon()))
                    .child(div().truncate().min_w_0().child(p.name().to_owned())),
            );
        }
        trail.child(
            button("crumb")
                .min_w_0()
                .max_w(px(current_max))
                .gap(px(6.))
                .child(page_icon(p.display_icon()))
                .child(div().min_w_0().truncate().child(p.name().to_owned()))
                .on_click(cx.listener(|s, e: &ClickEvent, w, cx| {
                    if !s.page().locked {
                        s.menu_anchor = e.position();
                        s.open_page_input(Popup::Rename(s.id()), w, cx);
                    }
                })),
        )
    }
    pub(super) fn page_overlay(
        &self,
        popup: Popup,
        frame: MenuFrame,
        w: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let size = w.viewport_size();
        let max_w = (f32::from(size.width) - POPUP_GUTTER).max(1.);
        let max_h = (f32::from(size.height) - 16.).max(1.);
        let mut panel = frame
            .panel()
            .id("page-overlay")
            .occlude()
            .absolute()
            .on_mouse_down_out(cx.listener(|s, _, w, cx| {
                if matches!(s.popup, Some(Popup::Rename(_))) {
                    s.submit_page_input(w, cx);
                }
                s.popup = None;
                cx.notify()
            }));
        let (width, height) = match popup {
            Popup::Row(id, recent) => {
                let mut section = "";
                let mut height = 2. * MENU_PAD - MENU_GAP;
                for (index, (group, cmd, label, glyph)) in
                    self.row_actions(id, recent).into_iter().enumerate()
                {
                    if section != group && index != 0 {
                        panel = panel.child(
                            div()
                                .h(px(1.))
                                .my(px(4.))
                                .mx(px(6.))
                                .flex_shrink_0()
                                .bg(crate::theme::border()),
                        );
                        height += 9. + MENU_GAP;
                    }
                    section = group;
                    panel = panel.child(
                        frame
                            .item(("row-action", index))
                            .when(self.selected == index, |el| el.bg(rgb(HOVER)))
                            .child(icon(glyph, 18.))
                            .child(label)
                            .when(cmd == "moveTo", |el| {
                                el.child(div().flex_1()).child(icon("right", 14.))
                            })
                            .on_hover(cx.listener(move |s, b: &bool, _, cx| {
                                if *b {
                                    s.selected = index;
                                    cx.notify()
                                }
                            }))
                            .on_click(cx.listener(move |s, _, w, cx| {
                                cx.stop_propagation();
                                s.row_action(id, cmd, w, cx)
                            })),
                    );
                    height += MENU_ROW + MENU_GAP;
                }
                panel = panel.overflow_y_scroll().track_scroll(&self.results_scroll);
                (BLOCK_WIDTH, height)
            }
            Popup::Rename(_) => {
                panel = panel.px(px(RENAME_X)).py(px(RENAME_Y)).child(
                    div()
                        .bg(rgb(HOVER))
                        .rounded(px(RENAME_RADIUS))
                        .border_1()
                        .border_color(crate::theme::border())
                        .text_size(px(RENAME_FONT))
                        .line_height(px(RENAME_LINE))
                        .px(px(RENAME_INPUT_X))
                        .py(px(RENAME_INPUT_Y))
                        .child(self.page_ui.input.clone()),
                );
                (
                    RENAME_WIDTH,
                    RENAME_LINE + 2. * (RENAME_INPUT_Y + RENAME_Y) + 6.,
                )
            }
            Popup::Ancestors => {
                let path = self.workspace.ancestors(self.id());
                let count = path.len().saturating_sub(2);
                for (index, id) in path.into_iter().skip(1).take(count).enumerate() {
                    let p = &self.workspace.pages[id];
                    panel = panel.child(
                        frame
                            .item(("ancestor-jump", id))
                            .when(self.selected == index, |el| el.bg(rgb(HOVER)))
                            .on_hover(cx.listener(move |s, over: &bool, _, cx| {
                                if *over {
                                    s.selected = index;
                                    cx.notify()
                                }
                            }))
                            .child(page_icon(p.display_icon()))
                            .child(div().truncate().child(p.name().to_owned()))
                            .on_click(cx.listener(move |s, e: &ClickEvent, w, cx| {
                                s.open(id, e.modifiers().control, w, cx)
                            })),
                    );
                }
                panel = panel.overflow_y_scroll().track_scroll(&self.results_scroll);
                (
                    ANCESTORS_WIDTH,
                    2. * MENU_PAD + (MENU_ROW + MENU_GAP) * count as f32,
                )
            }
            Popup::Language(i) => {
                let mut list = column()
                    .id("code-languages")
                    .gap(px(MENU_GAP))
                    .overflow_y_scroll()
                    .min_h_0()
                    .track_scroll(&self.results_scroll);
                let current = self.page().blocks[i].code.as_ref();
                for (index, key) in self.destinations(cx).into_iter().flatten().enumerate() {
                    let name = LANGUAGES[key];
                    list = list.child(
                        frame
                            .item(("lang", key))
                            .when(self.selected == index, |el| el.bg(rgb(HOVER)))
                            .child(name)
                            .when(current.is_some_and(|c| c.language == name), |el| {
                                el.child(div().flex_1()).child(icon("check", 16.))
                            })
                            .on_hover(cx.listener(move |s, over: &bool, _, cx| {
                                if *over {
                                    s.selected = index;
                                    cx.notify()
                                }
                            }))
                            .on_click(cx.listener(move |s, _, w, cx| {
                                s.set_code_option(i, Some(name), w, cx)
                            })),
                    );
                }
                panel = panel
                    .child(
                        div()
                            .my_1()
                            .p_1()
                            .border_1()
                            .rounded(px(4.))
                            .border_color(rgb(BLUE))
                            .child(self.page_ui.input.clone()),
                    )
                    .child(list);
                (LANG_WIDTH, max_h * LANG_VH / 100.)
            }
            Popup::Destination(mode) => {
                let options = self.destinations(cx);
                let height = (60. + (MENU_ROW + MENU_GAP) * (options.len().max(1) as f32))
                    .min(max_h * PAGE_LINK_VH / 100.);
                let mut list = column()
                    .id("page-destinations")
                    .gap(px(MENU_GAP))
                    .overflow_y_scroll()
                    .min_h_0()
                    .track_scroll(&self.results_scroll);
                if options.is_empty() {
                    list = list.child(div().p(px(8.)).text_color(rgb(MUTED)).child("No results"))
                }
                for (index, target) in options.into_iter().enumerate() {
                    let mut entry = frame
                        .item(("destination", index))
                        .when(self.selected == index, |el| el.bg(rgb(HOVER)))
                        .on_hover(cx.listener(move |s, b: &bool, _, cx| {
                            if *b {
                                s.selected = index;
                                cx.notify()
                            }
                        }))
                        .on_click(cx.listener(move |s, _, w, cx| {
                            cx.stop_propagation();
                            s.choose_destination(mode, target, w, cx)
                        }));
                    if let Some(i) = target {
                        let p = &self.workspace.pages[i];
                        entry = entry
                            .child(page_icon(p.display_icon()))
                            .child(div().min_w_0().truncate().child(p.name().to_owned()));
                        if let Some(parent) = self.workspace.parent_of(i) {
                            entry = entry.child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(rgb(MUTED))
                                    .truncate()
                                    .child(self.workspace.pages[parent].name().to_string()),
                            );
                        }
                    } else {
                        entry = entry.child(icon("nav-lock", 16.)).child(PRIVATE_ROOT)
                    }
                    list = list.child(entry)
                }
                panel = panel
                    .child(
                        row()
                            .h(px(34.))
                            .flex_shrink_0()
                            .px(px(8.))
                            .mb(px(6.))
                            .gap(px(6.))
                            .rounded(px(6.))
                            .border_1()
                            .border_color(rgb(BLUE))
                            .child(icon("search", 16.))
                            .child(div().flex_1().min_w_0().child(self.page_ui.input.clone())),
                    )
                    .child(list);
                (
                    if matches!(mode, Destination::Link(_)) {
                        PAGE_LINK_WIDTH
                    } else {
                        RENAME_WIDTH
                    },
                    height,
                )
            }
            _ => unreachable!(),
        };
        let width = width.min(max_w);
        let height = height
            .min(max_h)
            .min(f32::from(size.height) * POPUP_VH / 100.);
        let left = f32::from(self.menu_anchor.x)
            .clamp(POPUP_GUTTER / 2., max_w - width + POPUP_GUTTER / 2.);
        let top = f32::from(self.menu_anchor.y).clamp(8., max_h - height + 8.);
        panel
            .left(px(left))
            .top(px(top))
            .w(px(width))
            .max_h(px(height))
    }
}
