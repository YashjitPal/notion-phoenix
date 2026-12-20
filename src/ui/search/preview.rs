//! Desktop page result card. Its action buttons stay fixed while the content scrolls.
use super::*;

fn table_placeholder() -> Div {
    let mut table = column()
        .flex_shrink_0()
        .my(px(CARD_TABLE_GAP))
        .rounded(px(CARD_TABLE_R))
        .border_1()
        .border_color(crate::theme::border())
        .overflow_hidden()
        .child(
            div()
                .pt(px(CARD_TABLE_TOP))
                .pb(px(CARD_TABLE_PAD))
                .px(px(CARD_TABLE_PAD))
                .text_color(rgb(MUTED))
                .font_weight(FontWeight::SEMIBOLD)
                .border_b_1()
                .border_color(rgb(BORDER))
                .child(div().opacity(0.5).child("Table")),
        );
    for _ in 0..6 {
        let mut line = row()
            .h(px(CARD_TABLE_ROW))
            .border_b_1()
            .border_color(rgb(BORDER));
        for i in 0..3 {
            line = line.child(
                div()
                    .flex_1()
                    .h_full()
                    .when(i < 2, |el| el.border_r_1().border_color(rgb(BORDER))),
            );
        }
        table = table.child(line);
    }
    table
}

fn preview_blocks(workspace: &Workspace, page: &Page, query: &str) -> Div {
    let body = column()
        .pt(px(CARD_TEXT_TOP))
        .text_size(px(CARD_BODY))
        .line_height(px(CARD_LINE))
        .text_color(rgb(LABEL))
        .flex_shrink_0();
    let mut tree = PreviewTree::default();
    let mut closed = None;
    let mut lists = crate::list::Lists::default();
    let mut count = 0;
    for block in &page.blocks {
        if closed.is_some_and(|level| block.level > level) {
            continue;
        }
        closed = block.toggle_open().is_some().then_some(block.level);
        if count >= CARD_LIMIT as usize {
            tree.close_to(0);
            tree.append(
                div()
                    .mt(px(CARD_TEXT_TOP))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(CARD_MORE),
            );
            break;
        }
        count += 1;
        tree.close_to(block.level);
        let marker = lists.advance(block);
        if block.kind == Kind::Table {
            tree.append(table_placeholder());
            continue;
        }
        let text = workspace.visible_text(block);
        if block.kind == Kind::Divider
            || (text.is_empty() && !block.kind.is_frame() && block.kind != Kind::Code)
        {
            continue;
        }
        let header = match block.kind {
            Kind::Heading => Some(0),
            Kind::Subheading => Some(1),
            Kind::Heading3 => Some(2),
            Kind::Heading4 => Some(3),
            _ => None,
        };
        let (font, line, em) = header
            .map(|n| CARD_HEADINGS[n])
            .unwrap_or((CARD_BODY, CARD_LINE, 0.));
        let top = if tree.first_child() {
            0.
        } else if block.kind == Kind::Callout {
            CARD_CALLOUT_TOP
        } else if header.is_some() {
            em * font
        } else {
            CARD_BLOCK_GAP
        };
        let mut item = row()
            .items_start()
            .flex_shrink_0()
            .mt(px(top))
            .text_size(px(font))
            .line_height(px(line))
            .when(header.is_some(), |el| {
                el.font_weight(FontWeight::SEMIBOLD).text_color(rgb(TEXT))
            });
        if block.toggle_open().is_some() {
            item = item.gap(px(CARD_GAP)).child(
                row().size(px(line)).justify_center().flex_shrink_0().child(
                    icon("toggle-arrow", font * TOGGLE_EM).with_transformation(
                        Transformation::rotate(radians(-std::f32::consts::FRAC_PI_2)),
                    ),
                ),
            );
        }
        // Preserve the CSS line box even when the font rasterizer rounds down.
        let mut label = div().min_w_0().min_h(px(line)).flex_shrink_0();
        match block.kind {
            Kind::Todo(checked) => {
                item = item.gap(px(CARD_GAP)).child(
                    row()
                        .size(px(CARD_LINE))
                        .justify_center()
                        .flex_shrink_0()
                        .child(
                            row()
                                .justify_center()
                                .size(px(CARD_CHECK))
                                .rounded(px(CARD_CHECK_R))
                                .when(!checked, |el| {
                                    el.border(px(CARD_CHECK_LINE))
                                        .border_color(crate::theme::border())
                                })
                                .when(checked, |el| {
                                    el.bg(rgb(SWITCH_ON)).child(
                                        icon("check", CARD_TICK).text_color(gpui::rgb(0xffffff)),
                                    )
                                }),
                        ),
                );
                if checked {
                    label = label.line_through().opacity(0.5);
                }
            }
            Kind::Numbered | Kind::Bullet => {
                let mark = marker.map_or_else(|| "•".to_owned(), |m| m.text);
                item = item.child(div().min_w(px(CARD_LIST)).flex_shrink_0().child(mark));
            }
            Kind::Callout => {
                let symbol = block.callout_symbol();
                item = item
                    .gap(px(CARD_CALLOUT_GAP))
                    .p(px(CARD_CALLOUT_PAD))
                    .rounded(px(CARD_CALLOUT_RADIUS))
                    .text_size(px(CARD_CALLOUT_FONT))
                    .bg(rgb(SIDE))
                    .when(!symbol.is_empty(), |el| {
                        let size = if symbol.starts_with("icon:") || symbol.starts_with("file:") {
                            CARD_CALLOUT_ICON
                        } else {
                            CARD_CALLOUT_FONT * CARD_CALLOUT_EM
                        };
                        el.child(
                            row()
                                .size(px(CARD_CALLOUT_ICON))
                                .flex_shrink_0()
                                .justify_center()
                                .child(icons::page_symbol(symbol, size)),
                        )
                    });
            }
            Kind::Code => {
                item = item
                    .bg(rgb(SIDE))
                    .p(px(CARD_CODE_PAD))
                    .rounded(px(CARD_CODE_R));
                label = label
                    .font_family("Consolas")
                    .text_size(px(CARD_CODE))
                    .overflow_hidden();
            }
            Kind::Quote => {
                item = item
                    .border_l(px(CARD_QUOTE_LINE))
                    .border_color(rgb(LABEL))
                    .pl(px(CARD_QUOTE_X))
                    .py(px(CARD_QUOTE_Y))
            }
            Kind::Page | Kind::PageLink => {
                if let Some(p) = block.target.and_then(|id| workspace.pages.get(id)) {
                    item = item
                        .gap(px(CARD_GAP))
                        .child(icons::page_symbol(p.display_icon(), CARD_LINE));
                }
            }
            _ => {}
        }
        let content = column().min_w_0().flex_1().when(!text.is_empty(), |el| {
            el.child(label.child(matched(text.into_owned(), query)))
        });
        tree.push(block.level, item, content);
    }
    body.children(tree.finish())
}

impl Nori {
    pub(super) fn search_preview_card(
        &self,
        id: usize,
        query: &str,
        cx: &mut Context<Self>,
    ) -> Div {
        let page = &self.workspace.pages[id];
        let open = move |s: &mut Nori, e: &ClickEvent, w: &mut Window, cx: &mut Context<Nori>| {
            cx.stop_propagation();
            s.open_result(
                id,
                s.popup == Some(Popup::NewTab) || e.modifiers().control,
                w,
                cx,
            )
        };
        let mut cover = preview_tree::cover(page, CARD_COVER, CARD_R, Some(rgb(SIDE)));
        if !page.icon.is_empty() {
            cover = cover.child(
                div()
                    .absolute()
                    .left(px(CARD_ICON_X))
                    .bottom(px(-CARD_ICON_OVERLAP))
                    .size(px(CARD_ICON))
                    .id("preview-icon")
                    .track_scroll(&self.search.preview_icon)
                    .child(icons::page_symbol(page.display_icon(), CARD_ICON)),
            );
        }
        let mut content = column()
            .flex_shrink_0()
            .pt(px(CARD_TOP))
            .px(px(CARD_PAD))
            .pb(px(CARD_PAD))
            .gap(px(CARD_GAP));
        if !self.workspace.ancestors(id).is_empty() {
            let path = self.workspace.page_path(id);
            content = content.child(
                div()
                    .id("preview-path")
                    .min_w_0()
                    .truncate()
                    .text_color(rgb(MUTED))
                    .text_size(px(CARD_PATH))
                    .tip(path.clone(), None, TipPlacement::Above, SEARCH_TIP_MS)
                    .child(matched(path, query)),
            );
        }
        let untitled = page.title.trim().is_empty();
        content = content.child(
            div()
                .id("preview-title")
                .track_scroll(&self.search.preview_title)
                .cursor_pointer()
                .text_size(px(CARD_TITLE))
                .line_height(px(CARD_TITLE_LINE))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(if untitled { MUTED } else { TEXT }))
                .on_click(cx.listener(open))
                .child(matched(
                    if untitled {
                        CARD_UNTITLED.to_owned()
                    } else {
                        page.name().to_owned()
                    },
                    query,
                )),
        );
        let matches: Vec<_> = if !query.is_empty() && !self.search.filters.title {
            page.blocks
                .iter()
                .map(|b| self.workspace.visible_text(b))
                .filter(|text| text.to_lowercase().contains(query))
                .take(CARD_MAX_LINES as usize)
                .collect()
        } else {
            vec![]
        };
        let mut body = column()
            .id("preview-body")
            .cursor_pointer()
            .on_click(cx.listener(open));
        if matches.is_empty() {
            body = body.child(preview_blocks(&self.workspace, page, query));
        } else {
            let mut remaining = CARD_MAX_LINES as usize;
            for text in matches {
                if remaining == 0 {
                    break;
                }
                let lines = text.lines().count().max(1).min(remaining);
                body = body.child(
                    div()
                        .text_color(rgb(LABEL))
                        .text_size(px(CARD_BODY))
                        .line_height(px(CARD_LINE))
                        .mb(px(CARD_BLOCK_GAP))
                        .line_clamp(remaining)
                        .child(matched(text.into_owned(), query)),
                );
                remaining -= lines;
            }
        }
        let scroll = column()
            .id("preview")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.search.preview)
            .child(cover)
            .child(content.child(body));
        let action = |name: &'static str, tooltip: &'static str, handle: &ScrollHandle| {
            button(name)
                .p_0()
                .justify_center()
                .size(px(CARD_ACTION_H - 2. * CARD_BAR_PAD))
                .tracked_tip(
                    handle.clone(),
                    tooltip,
                    None,
                    TipPlacement::Above,
                    SEARCH_TIP_MS,
                )
                .child(icon(name, ICON_SM))
        };
        let bar = row()
            .absolute()
            .top(px(CARD_ACTION_Y))
            .right(px(CARD_ACTION_X))
            .p(px(CARD_BAR_PAD))
            .h(px(CARD_ACTION_H))
            .rounded(px(CARD_BAR_R))
            .bg(rgb(POPOVER))
            .shadow(if crate::theme::is_light() {
                shadow_layers(LIGHT_CARD_BAR_SHADOWS)
            } else {
                shadow_layers(CARD_BAR_SHADOWS)
            })
            .occlude()
            .child(
                action("link", CARD_COPY, &self.search.preview_copy).on_click(cx.listener(
                    move |s, _, _, cx| {
                        cx.stop_propagation();
                        crate::clipboard::write(
                            cx,
                            ClipboardItem::new_string(format!("nori://local/page/{id}")),
                        );
                        s.toasts.post(CARD_COPIED);
                        cx.notify();
                    },
                )),
            )
            .child(
                action("new-tab", CARD_OPEN, &self.search.preview_open).on_click(cx.listener(open)),
            );
        column()
            .relative()
            .h(px(CARD_H))
            .max_h_full()
            .min_h_0()
            .rounded(px(CARD_R))
            .overflow_hidden()
            .bg(rgb(CANVAS))
            .shadow(popup_shadow())
            .child(scroll)
            .child(bar)
    }
}
