use super::*;
use crate::{block::Color, rich_text::Format};

fn control(id: &'static str) -> Stateful<Div> {
    row()
        .id(id)
        .justify_center()
        .flex_shrink_0()
        .whitespace_nowrap()
        .cursor_pointer()
        .rounded(px(FORMAT_BUTTON_RADIUS))
        .w(px(FORMAT_BUTTON_WIDTH))
        .h(px(FORMAT_BUTTON_HEIGHT))
        .p(px(FORMAT_BUTTON_PAD))
        .hover(|el| el.bg(rgb(HOVER)))
}
fn extended(id: &'static str) -> Stateful<Div> {
    control(id)
        .w_auto()
        .pl(px(FORMAT_START))
        .pr(px(FORMAT_END))
        .gap(px(FORMAT_GAP))
}
fn kind_label(kind: Kind) -> &'static str {
    BASIC_BLOCKS
        .iter()
        .find(|(_, _, other, _)| std::mem::discriminant(other) == std::mem::discriminant(&kind))
        .map_or(FORMAT_TURN, |item| item.0)
}
fn rule() -> Div {
    div()
        .flex_shrink_0()
        .w(px(1.))
        .h(px(FORMAT_DIVIDER))
        .mx(px(FORMAT_DIVIDER_MARGIN))
        .bg(crate::theme::border())
}

impl Nori {
    // The source menu uses a vertical focus order through all three sections.
    pub(super) fn palette_key(&mut self, delta: isize, w: &mut Window, cx: &mut Context<Self>) {
        let bar = &mut self.editor_state.bar;
        let Some(i) = bar.field else {
            return;
        };
        let n = bar.recent.len();
        if delta == 0 {
            if let Some(index) = bar.color_cursor {
                let choice = bar
                    .recent
                    .get(index)
                    .copied()
                    .or_else(|| Color::named(COLOR_NAMES[index - n]));
                if let Some(color) = choice {
                    self.format_text(i, color.format(), cx);
                }
            }
        } else {
            let count = n + COLOR_NAMES.len();
            let index = match bar.color_cursor {
                None if delta < 0 => count - 1,
                None => 0,
                Some(old) => (old as isize + delta).rem_euclid(count as isize) as usize,
            };
            bar.color_cursor = Some(index);
            let row = if index < n {
                1
            } else {
                let total = COLOR_NAMES.len() / 2;
                let section = (index - n) / total;
                3 + section * (1 + total.div_ceil(SWATCH_COLUMNS as usize))
                    + (index - n) % total / SWATCH_COLUMNS as usize
            };
            bar.color_menu.scroll_to_item(row);
        }
        w.prevent_default();
        cx.stop_propagation();
        cx.notify();
    }

    pub(super) fn formatting(
        &mut self,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        let multiple = self.editor_state.multi.is_some();
        let size = w.viewport_size();
        let bar = &mut self.editor_state.bar;
        let i = bar.field?;
        let linked = self.editor_state.link_field == Some(i) && self.links.from_toolbar;
        let turning = self.popup == Some(Popup::Turn(i));
        if !(linked || turning || bar.visible && self.popup.is_none()) {
            return None;
        }
        let cell = self.tables.rich.filter(|at| at.block + 1 == i);
        let field = cell
            .and_then(|at| self.tables.field(at))
            .or_else(|| self.fields.get(i))?
            .read(cx);
        if !linked && !turning && !field.focus_handle(cx).is_focused(w) {
            return None;
        }
        if !linked
            && !turning
            && let Some(position) = field.selection_origin()
        {
            bar.anchor = Some(position)
        }
        let origin = bar.anchor?;
        let target = origin
            - point(
                px(FORMAT_SHIFT - FORMAT_MARGIN),
                px(FORMAT_HEIGHT + FORMAT_CLEARANCE - FORMAT_MARGIN),
            );
        let frame = bar.layer.frame_for(i, FORMAT_MS, w, cx);
        let kind = self.workspace.pages[self.tabs[self.active].id]
            .blocks
            .get(i.checked_sub(1)?)?
            .kind;
        let has_link = field
            .marks
            .link_at(field.selected_range.start)
            .is_some_and(|(range, _)| range.end >= field.selected_range.end);
        let colors = bar.colors;
        let color_button = bar.color_button.clone();
        let color_menu = bar.color_menu.clone();
        let selected = |format| {
            self.editor_state
                .multi
                .map_or_else(|| field.active(format), |s| s.active(self.page(), format))
        };
        let ink = (0..TINTS.len())
            .find(|&index| selected(Format::Foreground(Some(index))))
            .or_else(|| {
                if cell.is_none() {
                    self.page().blocks[i - 1]
                        .color
                        .filter(|c| !c.background())
                        .and_then(Color::tint)
                } else {
                    None
                }
            });
        let back = (0..TINTS.len()).find(|&index| selected(Format::Background(Some(index))));
        let preview_ink = ink.map_or_else(|| rgb(TEXT), |n| gpui::rgb(crate::theme::swatch(n).0));
        let preview_border = crate::theme::swatch(back.unwrap_or(0)).1;
        let glyph = FORMAT_BUTTON_WIDTH - 2. * FORMAT_BUTTON_PAD;
        let handles = &self.editor_state.bar;
        let mut strip = row()
            .id("format-selection")
            .occlude()
            .track_scroll(&handles.strip)
            .h(px(FORMAT_HEIGHT))
            .p(px(FORMAT_PAD))
            .text_size(px(FORMAT_FONT))
            .line_height(px(FORMAT_FONT * MENU_LINE_PCT / 100.))
            .bg(rgb(POPOVER))
            .rounded(px(FORMAT_RADIUS))
            .shadow(popup_shadow())
            .on_mouse_down(MouseButton::Left, |_, w, cx| {
                w.prevent_default();
                cx.stop_propagation()
            })
            .child(
                control("selection-comment")
                    .w_auto()
                    .px(px(COMMENT_PADDING))
                    .gap(px(COMMENT_GAP))
                    .tracked_tip(
                        handles.comment.clone(),
                        THREAD_COMMENT,
                        Some(THREAD_SHORTCUT),
                        TipPlacement::Above,
                        TIP_DELAY,
                    )
                    .child(icon("page-discussions", SIDE_GLYPH).text_color(rgb(TEXT)))
                    .child(THREAD_COMMENT)
                    .on_click(cx.listener(move |s, _, w, cx| s.start_thread(i, false, w, cx))),
            )
            .child(
                control("selection-react")
                    .p_0()
                    .tracked_tip(
                        handles.react.clone(),
                        FORMAT_REACT,
                        None,
                        TipPlacement::Above,
                        TIP_DELAY,
                    )
                    .child(icon("format-react", SIDE_GLYPH).text_color(rgb(TEXT)))
                    .on_click(cx.listener(move |s, _, w, cx| s.react_to_selection(i, w, cx))),
            )
            .child(
                control("selection-suggest")
                    .p_0()
                    .tracked_tip(
                        handles.suggest.clone(),
                        if self.editor_state.suggesting {
                            FORMAT_SUGGEST_OFF
                        } else {
                            FORMAT_SUGGEST_ON
                        },
                        Some(FORMAT_SUGGEST_KEY),
                        TipPlacement::Above,
                        TIP_DELAY,
                    )
                    .child(icon("format-suggest", SIDE_GLYPH).text_color(rgb(
                        if self.editor_state.suggesting {
                            MENU_SELECTED_ICON
                        } else {
                            TEXT
                        },
                    )))
                    .on_click(cx.listener(|s, _, _, cx| s.toggle_suggest(cx))),
            )
            .child(rule())
            .when(!multiple && cell.is_none(), |el| {
                el.child(
                    extended("convert-selection")
                        .tracked_tip(
                            handles.turn.clone(),
                            FORMAT_TURN,
                            None,
                            TipPlacement::Above,
                            TIP_DELAY,
                        )
                        .child(kind_label(kind))
                        .child(
                            icon("pill-arrowChevronSingleDownSmall", SEARCH_XS)
                                .text_color(rgb(MUTED)),
                        )
                        .on_click(cx.listener(move |s, _, w, cx| s.show(Popup::Turn(i), w, cx))),
                )
            });
        for (name, format, label, key) in [
            ("textBoldSmall", Format::Bold, FORMAT_BOLD, FORMAT_BOLD_KEY),
            (
                "textItalicSmall",
                Format::Italic,
                FORMAT_ITALIC,
                FORMAT_ITALIC_KEY,
            ),
            (
                "textUnderlineSmall",
                Format::Underline,
                FORMAT_UNDERLINE,
                FORMAT_UNDERLINE_KEY,
            ),
            (
                "textStrikethroughSmall",
                Format::Strike,
                FORMAT_STRIKE,
                FORMAT_STRIKE_KEY,
            ),
            ("codeSmall", Format::Code, FORMAT_CODE, FORMAT_CODE_KEY),
        ] {
            if format == Format::Code && kind == Kind::Code {
                continue;
            }
            let ink = if selected(format) {
                MENU_SELECTED_ICON
            } else {
                TEXT
            };
            let track = if format == Format::Bold {
                handles.bold.clone()
            } else {
                ScrollHandle::new()
            };
            strip = strip.child(
                control(name)
                    .tracked_tip(track, label, Some(key), TipPlacement::Above, TIP_DELAY)
                    .child(icon(name, glyph).text_color(rgb(ink)))
                    .on_click(cx.listener(move |s, _, _, cx| s.format_text(i, format, cx))),
            );
        }
        strip = strip.when(!multiple, |el| {
            el.child(
                control("format-equation")
                    .tracked_tip(
                        handles.equation.clone(),
                        FORMAT_EQUATION,
                        Some(FORMAT_EQUATION_KEY),
                        TipPlacement::Above,
                        TIP_DELAY,
                    )
                    .child(icon("format-equation", glyph).text_color(rgb(TEXT)))
                    .on_click(cx.listener(move |s, _, w, cx| s.open_equation(i, None, w, cx))),
            )
        });
        strip = strip
            .when(!multiple, |el| {
                el.child(
                    extended("selection-link")
                        .tracked_tip(
                            handles.link.clone(),
                            FORMAT_LINK,
                            Some(FORMAT_LINK_KEY),
                            TipPlacement::Above,
                            TIP_DELAY,
                        )
                        .child(icon("pill-linkSmall", ICON_SM).text_color(rgb(if has_link {
                            MENU_SELECTED_ICON
                        } else {
                            TEXT
                        })))
                        .child(
                            icon("pill-arrowChevronSingleDownSmall", SEARCH_XS)
                                .text_color(rgb(MUTED)),
                        )
                        .on_click(cx.listener(move |s, _, w, cx| {
                            s.edit_link(i, w, cx);
                            s.links.from_toolbar = s.editor_state.link_field == Some(i);
                        })),
                )
            })
            .child(
                extended("selection-color")
                    .py_0()
                    .when(!colors, |el| {
                        el.tracked_tip(
                            color_button.clone(),
                            FORMAT_COLOR,
                            Some(HIGHLIGHT_HINT),
                            TipPlacement::Above,
                            TIP_DELAY,
                        )
                    })
                    .when(colors, |el| el.track_scroll(&color_button))
                    .child(
                        row()
                            .size(px(COLOR_BUTTON_SIZE))
                            .justify_center()
                            .text_color(preview_ink)
                            .text_size(px(COLOR_BUTTON_FONT))
                            .font_weight(FontWeight::MEDIUM)
                            .rounded(px(COLOR_RADIUS))
                            .border_1()
                            .border_color(gpui::rgba(preview_border))
                            .when_some(back, |e, index| {
                                e.bg(gpui::rgba(crate::theme::swatch(index).3))
                            })
                            .child("A"),
                    )
                    .on_click(cx.listener(|s, _, _, cx| {
                        let state = &mut s.editor_state.bar;
                        state.colors = !state.colors;
                        state.color_cursor = None;
                        if state.colors {
                            state.recent = s.workspace.recent_colors.clone();
                            if state.recent.is_empty() {
                                state.recent.push(s.workspace.last_color());
                            }
                        }
                        cx.notify()
                    })),
            )
            .when(!multiple && cell.is_none(), |el| {
                el.child(rule()).child(
                    control("selection-more")
                        .track_scroll(&handles.more)
                        .child(icon("more", glyph).text_color(rgb(TEXT)))
                        .on_click(cx.listener(move |s, _, w, cx| {
                            s.menu_anchor = s.editor_state.bar.more.bounds().bottom_left();
                            s.show(Popup::Block(i), w, cx)
                        })),
                )
            });
        let mut overlay = div().absolute().inset_0().id("selection-overlay").child(
            anchored()
                .position(target)
                .anchor(Anchor::TopLeft)
                .snap_to_window_with_margin(Edges {
                    top: px(TOPBAR_HEIGHT + FORMAT_MARGIN),
                    bottom: px(FORMAT_CLEARANCE - FORMAT_MARGIN),
                    left: px(FORMAT_START_MIN + FORMAT_MARGIN),
                    right: px(FORMAT_END_MIN + FORMAT_MARGIN),
                })
                .child(handles.layer.wrap(strip, Origin::Formatting, frame)),
        );
        if colors {
            let mut menu = menu()
                .id("text-colors")
                .occlude()
                .track_scroll(&color_menu)
                .w(px(SWATCH_WIDTH))
                .max_h(size.height - px(2. * MENU_PAD))
                .overflow_y_scroll()
                .on_mouse_down(MouseButton::Left, |_, w, cx| {
                    w.prevent_default();
                    cx.stop_propagation()
                })
                .on_mouse_down_out(cx.listener(|s, e: &MouseDownEvent, _, cx| {
                    if !s
                        .editor_state
                        .bar
                        .color_button
                        .bounds()
                        .contains(&e.position)
                    {
                        s.editor_state.bar.colors = false;
                        cx.notify();
                    }
                }));
            let all = COLOR_NAMES.map(|name| Color::named(name).unwrap());
            let (text, background) = all.split_at(all.len() / 2);
            let mut offset = 0;
            for (group, (title, choices)) in [
                (COLOR_RECENT, self.editor_state.bar.recent.as_slice()),
                (COLOR_TEXT, text),
                (COLOR_BACK, background),
            ]
            .into_iter()
            .enumerate()
            {
                menu = menu.child(
                    div()
                        .flex_shrink_0()
                        .px(px(SWATCH_INSET))
                        .pt(px(CAPTION_TOP))
                        .pb(px(CAPTION_BOTTOM))
                        .text_size(px(CAPTION_FONT))
                        .line_height(px(CAPTION_FONT * MENU_LINE_PCT / 100.))
                        .font_weight(FontWeight(CAPTION_WEIGHT))
                        .text_color(rgb(LABEL))
                        .child(title),
                );
                for (r, chunk) in choices.chunks(SWATCH_COLUMNS as usize).enumerate() {
                    let mut line = row()
                        .flex_shrink_0()
                        .gap(px(SWATCH_GAP))
                        .px(px(SWATCH_INSET))
                        .when(r != 0, |el| el.mt(px(SWATCH_GAP)));
                    for (j, &choice) in chunk.iter().enumerate() {
                        let index = offset + r * SWATCH_COLUMNS as usize + j;
                        let focused = self.editor_state.bar.color_cursor == Some(index);
                        let active = match group {
                            1 => choice.tint() == ink && (ink.is_some() || back.is_none()),
                            2 => back.is_some() && choice.tint() == back,
                            _ => false,
                        };
                        line = line.child(
                            row()
                                .id((title, r * SWATCH_COLUMNS as usize + j))
                                .cursor_pointer()
                                .size(px(SWATCH_BUTTON))
                                .justify_center()
                                .tip(choice.label(), None, TipPlacement::Above, GRIP_TIP_MS)
                                .child(
                                    blocks::swatch(choice, active)
                                        .when(focused, |el| el.border(px(COLOR_ACTIVE_BORDER))),
                                )
                                .on_mouse_move(cx.listener(move |s, _, _, cx| {
                                    if s.editor_state.bar.color_cursor != Some(index) {
                                        s.editor_state.bar.color_cursor = Some(index);
                                        cx.notify();
                                    }
                                }))
                                .on_click(cx.listener(move |s, _, _, cx| {
                                    s.format_text(i, choice.format(), cx)
                                })),
                        );
                    }
                    menu = menu.child(line);
                }
                offset += choices.len();
            }
            let panel = menu.pb(px(SWATCH_INSET));
            let palette = &mut self.editor_state.bar.palette;
            let frame = palette.frame(i, w, cx);
            overlay = overlay.child(
                anchored()
                    .attach(color_button.bounds(), Anchor::BottomCenter)
                    .anchor(Anchor::TopCenter)
                    .offset(point(px(0.), px(COLOR_POPUP_GAP)))
                    .child(palette.wrap(
                        panel,
                        Origin::Vertical(color_button.bounds().center().y),
                        frame,
                    )),
            );
        }
        Some(overlay)
    }
}
