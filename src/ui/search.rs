mod preview;
use super::*;

impl Nori {
    pub(super) fn search_dialog(
        &mut self,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let viewport = w.viewport_size();
        // 9vh is measured inside the document viewport, below the desktop tab strip.
        let client_height = (f32::from(viewport.height) - tab_height(w)).max(1.);
        let top = tab_height(w) + client_height * SEARCH_TOP / 100.;
        let max_width = f32::from(viewport.width);
        let can_preview = max_width >= SEARCH_WIDE;
        let show_preview = self.workspace.search_preview && can_preview;
        let width = self.search_motion[0].animate(
            max_width.min(if show_preview {
                SEARCH_WIDE
            } else {
                SEARCH_COMPACT
            }),
            SEARCH_MS,
            w,
            cx,
        );
        let limit = f32::from(viewport.height) - top - SEARCH_BOTTOM;
        let height = self.search_motion[1].animate(
            limit.min(if self.workspace.search_filters {
                SEARCH_FULL
            } else {
                SEARCH_SHORT
            }),
            SEARCH_MS,
            w,
            cx,
        );
        let filter_amount = self.search_motion[2].animate(
            if self.workspace.search_filters {
                1.
            } else {
                0.
            },
            SEARCH_MS,
            w,
            cx,
        );
        let ids = self.results(cx);
        let filters = self.filter_bar(filter_amount, cx);
        let query = self.query.read(cx).content.trim().to_lowercase();
        let recent = self.search.filters.recent(&query);
        let mut list = column()
            .id("results")
            .flex_1()
            .min_w_0()
            .overflow_y_scroll()
            .track_scroll(&self.results_scroll)
            .px(px(RESULT_PAD))
            .pt(px(3.))
            .pb(px(RESULT_PAD));
        if ids.is_empty() {
            let empty_query = query.is_empty();
            let hint = if self.search.filters.applied() {
                RESULT_FILTERED
            } else {
                RESULT_TRY
            };
            list = list.child(
                column()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .py(px(NO_RESULTS_PAD))
                    .text_size(px(14.))
                    .line_height(px(20.))
                    .text_color(rgb(MUTED))
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(LABEL))
                            .child(RESULT_NONE),
                    )
                    .when(empty_query, |e| e.child(hint))
                    .when(!empty_query, |e| {
                        e.child(TRASH_INTRO).child(
                            row()
                                .id("search-deleted")
                                .track_scroll(&self.trash.link)
                                .h(px(TRASH_LINK_HEIGHT))
                                .cursor_pointer()
                                .text_color(rgb(FONT_SELECTED))
                                .hover(|h| h.underline())
                                .child(TRASH_LINK)
                                .on_click(cx.listener(|s, _, w, cx| {
                                    cx.stop_propagation();
                                    let query = s.query.read(cx).content.to_string();
                                    s.open_trash(query, w, cx)
                                })),
                        )
                    }),
            );
        } else {
            list = list.child(self.result_header(ids.len(), recent, cx));
        }
        for (index, &id) in ids.iter().enumerate() {
            let p = &self.workspace.pages[id];
            let path = self.workspace.page_path(id);
            let title = div()
                .min_w_0()
                .truncate()
                .font_weight(FontWeight(450.))
                .child(matched(p.name().to_owned(), &query));
            let location = div()
                .min_w_0()
                .text_size(px(12.))
                .text_color(rgb(MUTED))
                .truncate();
            let details = if recent {
                row()
                    .gap(px(MENU_ICON_GAP))
                    .child(title)
                    .child(location.child(format!("—   {path}")))
            } else {
                let mut details = column().child(title).child(location.child(path));
                if !query.is_empty()
                    && !self.search.filters.title
                    && let Some(body) = p
                        .blocks
                        .iter()
                        .map(|b| self.workspace.visible_text(b))
                        .find(|body| body.to_lowercase().contains(&query))
                {
                    let line = body
                        .lines()
                        .find(|l| l.to_lowercase().contains(&query))
                        .unwrap_or(&body);
                    details = details.child(
                        div()
                            .truncate()
                            .text_size(px(13.))
                            .text_color(rgb(LABEL))
                            .child(matched(line.replace('\t', "  "), &query)),
                    );
                }
                details
            };
            list = list.child(
                button(("result", id))
                    .h_auto()
                    .min_h(px(if recent { MENU_ROW } else { RESULT_MIN }))
                    .py(px(if recent { RECENT_PAD } else { RESULT_Y }))
                    .rounded(px(RESULT_RADIUS))
                    .px(px(RESULT_INSET))
                    .gap(px(MENU_ICON_GAP))
                    .flex_shrink_0()
                    .when(index == self.selected, |el| el.bg(rgb(0x31312f)))
                    .child(page_icon(p.display_icon()))
                    .child(details.flex_1().min_w_0().line_height(px(20.)))
                    .on_hover(cx.listener(move |s, over: &bool, _, cx| {
                        if *over && s.selected != index && s.search.menu.is_none() {
                            s.selected = index;
                            s.search.preview.set_offset(Point::default());
                            cx.notify()
                        }
                    }))
                    .on_click(cx.listener(move |s, e: &ClickEvent, w, cx| {
                        s.open_result(
                            id,
                            s.popup == Some(Popup::NewTab) || e.modifiers().control,
                            w,
                            cx,
                        )
                    })),
            );
        }
        let mut content = row()
            .items_stretch()
            .flex_1()
            .min_h_0()
            .child(list)
            .child(self.scrollbar("result-bar", &self.results_scroll, cx));
        if width > SEARCH_COMPACT {
            let peek_width = (width - SEARCH_COMPACT).min(PREVIEW_W);
            let mut preview = column()
                .w(px(PREVIEW_W))
                .h_full()
                .flex_shrink_0()
                .overflow_hidden()
                .pt(px(if recent { PREVIEW_RECENT_TOP } else { 0. }))
                .pl(px(PREVIEW_LEFT))
                .pr(px(PREVIEW_RIGHT))
                .pb(px(PREVIEW_RIGHT));
            if let Some(&id) = ids.get(self.selected) {
                preview = preview.child(self.search_preview_card(id, &query, cx));
            }
            content = content.child(
                row()
                    .flex_shrink_0()
                    .w(px(peek_width))
                    .overflow_hidden()
                    .opacity(peek_width / PREVIEW_W)
                    .child(preview),
            );
        }
        let toggle = |id: &'static str, glyph, active: bool, label: &'static str| {
            button(id)
                .size(px(SEARCH_BTN))
                .px_0()
                .rounded_full()
                .flex_shrink_0()
                .justify_center()
                .tip(label, None, TipPlacement::Search, SEARCH_TIP_MS)
                .child(icon(glyph, SEARCH_BTN_ICON).when(active, |el| el.text_color(rgb(BLUE))))
        };
        let paper = self.effects.paper(w, width, height, top);
        let box_ui = column()
            .id("search-panel")
            .occlude()
            .relative()
            .w(px(width))
            .h(px(height))
            .track_scroll(&self.effects.search)
            .rounded(px(SEARCH_RADIUS))
            .shadow(dialog::shadow())
            .when_some(paper, |el, image| {
                el.child(
                    img(image)
                        .absolute()
                        .inset_0()
                        .size_full()
                        .rounded(px(SEARCH_RADIUS)),
                )
            })
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(SEARCH_RADIUS))
                    .bg(rgba(SEARCH_TINT)),
            )
            .on_click(cx.listener(|s, _, w, cx| {
                cx.stop_propagation();
                if s.search.menu.is_some() {
                    s.close_filter(w, cx)
                }
            }))
            .child(
                row()
                    .flex_shrink_0()
                    .pl(px(SEARCH_MARGIN + SEARCH_GLASS_START))
                    .pr(px(SEARCH_END))
                    .text_size(px(16.))
                    .line_height(px(24.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(icon("search", SEARCH_GLASS).mr(px(SEARCH_GLASS_END + SEARCH_ICON_GAP)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .my(px(SEARCH_MARGIN))
                            .mr(px(SEARCH_MARGIN))
                            .child(self.query.clone()),
                    )
                    .when(can_preview, |el| {
                        el.child(
                            toggle(
                                "preview-toggle",
                                "preview-right",
                                show_preview,
                                if show_preview { PEEK_HIDE } else { PEEK_SHOW },
                            )
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.workspace.search_preview = !s.workspace.search_preview;
                                s.save(cx)
                            })),
                        )
                    })
                    .child(
                        toggle(
                            "filters-toggle",
                            "search-filter",
                            self.workspace.search_filters,
                            if self.workspace.search_filters {
                                FILTER_HIDE
                            } else {
                                FILTER_SHOW
                            },
                        )
                        .ml(px(FILTER_MARGIN))
                        .on_click(cx.listener(|s, _, w, cx| {
                            s.workspace.search_filters = !s.workspace.search_filters;
                            s.close_filter(w, cx);
                            s.save(cx)
                        })),
                    ),
            )
            .when(filter_amount > 0., |el| {
                el.child(
                    column()
                        .flex_shrink_0()
                        .h(px(FILTER_HEIGHT * filter_amount))
                        .overflow_hidden()
                        .opacity(filter_amount)
                        .child(filters),
                )
            })
            .child(content)
            .child(self.search_footer(cx));
        div()
            .id("dismiss-search")
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_start()
            .pt(px(top))
            .justify_center()
            .child(box_ui)
            .when_some(self.search.menu, |e, menu| {
                e.child(self.filter_popup(menu, w, cx))
            })
            .on_click(cx.listener(|s, _, w, cx| {
                if s.search.menu.is_some() {
                    s.close_filter(w, cx);
                    return;
                }
                s.popup = None;
                s.focus.focus(w, cx);
                cx.notify()
            }))
    }
}

// A lowercase mapping can expand a character. Translate the match back to
// UTF-8 boundaries of the displayed string before handing the span to GPUI.
fn matched(text: String, query: &str) -> StyledText {
    if !query.is_empty()
        && let Some(at) = text.to_lowercase().find(query)
    {
        let mut offset = 0;
        let mut start = 0;
        for (i, c) in text.char_indices() {
            if offset <= at {
                start = i;
            }
            offset += c.to_lowercase().map(char::len_utf8).sum::<usize>();
            if offset >= at + query.len() {
                let end = i + c.len_utf8();
                return StyledText::new(text).with_highlights([(
                    start..end,
                    HighlightStyle {
                        color: Some(rgb(FONT_SELECTED).into()),
                        font_weight: Some(FontWeight::MEDIUM),
                        ..Default::default()
                    },
                )]);
            }
        }
    }
    StyledText::new(text)
}
