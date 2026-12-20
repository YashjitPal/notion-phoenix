//! Record icons have a different popup from the sidebar tab identity control.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Choices {
    Tone,
    Color,
    Emoji(&'static str),
    Icon(&'static str),
}
impl Choices {
    fn count(self) -> usize {
        match self {
            Self::Tone => MEDIA_HANDS.len(),
            Self::Emoji(key) => DATA.variations.get(key).map_or(1, |v| v.len() + 1),
            Self::Color => MEDIA_PALETTE.len() + 1,
            Self::Icon(_) => MEDIA_PALETTE.len(),
        }
    }
    fn cols(self) -> usize {
        match self {
            Self::Tone => self.count(),
            Self::Emoji(_) => self.count().min(PICK_COLS as usize),
            _ => MEDIA_COLOR_COLS as usize,
        }
    }
    fn symbol(self, i: usize) -> String {
        match self {
            Self::Tone => MEDIA_HANDS[i].to_owned(),
            Self::Emoji(key) if i == 0 => key.to_owned(),
            Self::Emoji(key) => DATA.variations[key][i - 1].clone(),
            Self::Icon(key) => icon_value(key, i),
            Self::Color => unreachable!(),
        }
    }
}
pub(super) fn icon_value(key: &str, color: usize) -> String {
    if color == 0 {
        format!("icon:{key}")
    } else {
        format!("icon:{key}:{}", MEDIA_PALETTE[color].0)
    }
}

fn grid_rows(grid: &Grid) -> impl Iterator<Item = (usize, &std::ops::Range<usize>)> {
    grid.lines
        .iter()
        .enumerate()
        .filter_map(|(i, line)| match line {
            Line::Cells(range) => Some((i, range)),
            _ => None,
        })
}

impl Nori {
    pub(super) fn navigate_grid(&mut self, x: isize, y: isize, cx: &App) {
        let grid = self.header_grid(cx);
        let rows: Vec<_> = grid_rows(&grid).collect();
        let Some(cursor) = rows.iter().position(|(_, r)| r.contains(&self.selected)) else {
            return;
        };
        let col = self.selected - rows[cursor].1.start;
        let (line, row) = rows[cursor.saturating_add_signed(y).min(rows.len() - 1)];
        self.selected = (row.start + col.saturating_add_signed(x)).min(row.end - 1);
        self.header.focus_visible = true;
        self.header.grid.scroll_to_item(line);
    }
    pub(super) fn submit_grid(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let grid = self.header_grid(cx);
        let Some(key) = grid.get(self.selected) else {
            return;
        };
        let Some((row, range)) = grid_rows(&grid).find(|(_, r)| r.contains(&self.selected)) else {
            return;
        };
        let mut anchor = self
            .header
            .grid
            .bounds_for_item(row)
            .unwrap_or(self.header.grid.bounds());
        anchor.origin += self.header.grid.offset();
        anchor.origin.x += px(MEDIA_CELL * (self.selected - range.start) as f32);
        anchor.size = size(px(MEDIA_CELL), px(MEDIA_CELL));
        self.pick_symbol(key, anchor, w, cx);
    }
    fn pick_symbol(
        &mut self,
        key: &'static str,
        b: Bounds<Pixels>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match self.header.mode {
            Picker::Emoji
                if self.workspace.media.tone().is_none()
                    && DATA.variations.get(key).is_some_and(|v| !v.is_empty()) =>
            {
                self.open_choices(Choices::Emoji(key), b, w, cx)
            }
            Picker::Icon if self.workspace.media.color().is_none() => {
                self.open_choices(Choices::Icon(key), b, w, cx)
            }
            _ => self.set_page_icon(self.icon_value(key), w, cx),
        }
    }
    fn open_choices(
        &mut self,
        kind: Choices,
        bounds: Bounds<Pixels>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.header.origin = bounds;
        self.header.choices = Some(kind);
        self.header.choice_index = match kind {
            Choices::Tone => self.workspace.media.tone().unwrap_or_default(),
            Choices::Color => self.workspace.media.color().unwrap_or(MEDIA_PALETTE.len()),
            _ => 0,
        };
        self.header.sub_layer = Default::default();
        self.focus.focus(w, cx);
        cx.notify()
    }
    fn close_choices(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.header.choices = None;
        if let Some(Popup::InlineEmoji(field)) = self.popup {
            self.fields[field].focus_handle(cx).focus(w, cx);
        } else {
            self.page_ui.input.read(cx).focus_handle(cx).focus(w, cx);
        }
        cx.notify()
    }
    fn select_choice(&mut self, i: usize, w: &mut Window, cx: &mut Context<Self>) {
        let Some(kind) = self.header.choices else {
            return;
        };
        if i >= kind.count() {
            return;
        }
        match kind {
            Choices::Tone => self.workspace.media.tone = Some(i),
            Choices::Color if i == MEDIA_PALETTE.len() => {
                self.workspace.media.color = if self.workspace.media.color().is_some() {
                    None
                } else {
                    Some(0)
                };
                self.save(cx);
                cx.notify();
                return;
            }
            Choices::Color => self.workspace.media.color = Some(i),
            Choices::Emoji(_) | Choices::Icon(_) => {
                if matches!(kind, Choices::Emoji(_)) && kind.count() == MEDIA_HANDS.len() {
                    self.workspace.media.tone = Some(i);
                }
                self.set_page_icon(kind.symbol(i), w, cx);
                return;
            }
        }
        self.close_choices(w, cx);
        self.save(cx)
    }
    pub(super) fn choices_key(&mut self, key: &str, w: &mut Window, cx: &mut Context<Self>) {
        let Some(kind) = self.header.choices else {
            return;
        };
        let i = self.header.choice_index;
        let n = kind.count();
        let cols = kind.cols();
        self.header.choice_index = match key {
            "escape" => {
                self.close_choices(w, cx);
                return;
            }
            "enter" | "space" => {
                self.select_choice(i, w, cx);
                return;
            }
            "left" => (i + n - 1) % n,
            "right" | "tab" => (i + 1) % n,
            "up" => i
                .checked_sub(cols)
                .unwrap_or_else(|| ((n - 1) / cols * cols + i).min(n - 1)),
            "down" if (i / cols + 1) * cols >= n => i % cols,
            "down" => (i + cols).min(n - 1),
            _ => return,
        };
        cx.notify()
    }

    fn choices_popup(
        &mut self,
        kind: Choices,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let swatches = kind == Choices::Color;
        let icons = matches!(kind, Choices::Icon(_));
        let cols = kind.cols();
        let n = kind.count() - usize::from(swatches);
        let side = if swatches { MEDIA_SWATCH } else { MEDIA_CELL };
        let (pad, gap, outer) = if swatches {
            (MEDIA_COLOR_PAD, MEDIA_COLOR_GAP, 0.)
        } else if icons {
            (MEDIA_VARIANT_PAD, MEDIA_VARIANT_GAP, 0.)
        } else {
            (0., 0., MEDIA_HAND_PAD)
        };
        let width = side * cols as f32 + gap * (cols - 1) as f32 + 2. * (outer + pad);
        let mut panel = menu()
            .id("picker-choices")
            .occlude()
            .track_scroll(&self.header.choice_panel)
            .w(px(width))
            .p(px(outer))
            .when(swatches, |el| el.py(px(MEDIA_COLOR_PAD)));
        for start in (0..n).step_by(cols) {
            let mut line = row().p(px(pad)).gap(px(gap));
            // When Ask every time is on, the palette is a disabled preview.
            let disabled = swatches && self.workspace.media.color().is_none();
            for i in start..(start + cols).min(n) {
                let mut cell = row()
                    .id(("picker-variant", i))
                    .justify_center()
                    .cursor_pointer()
                    .flex_shrink_0()
                    .size(px(side))
                    .rounded(px(MEDIA_CELL_R))
                    .when(disabled, |el| el.cursor_default())
                    .when(!disabled && i == self.header.choice_index, |el| {
                        el.bg(rgb(HOVER))
                    })
                    .on_mouse_move(cx.listener(move |s, _, _, cx| {
                        if !disabled && s.header.choice_index != i {
                            s.header.choice_index = i;
                            cx.notify()
                        }
                    }))
                    .on_click(cx.listener(move |s, _, w, cx| {
                        cx.stop_propagation();
                        if !disabled {
                            s.select_choice(i, w, cx)
                        }
                    }));
                if swatches {
                    let tint = tab_icons::tint(i);
                    cell = cell
                        .rounded_full()
                        .tip(
                            MEDIA_PALETTE.get(i).expect("swatch index").1,
                            None,
                            TipPlacement::Below,
                            TIP_DELAY,
                        )
                        .when(self.workspace.media.color() == Some(i), |el| {
                            el.border_1().border_color(tint)
                        })
                        .child(div().rounded_full().size(px(side - 6.)).bg(tint));
                } else {
                    cell = cell.child(icons::page_symbol(&kind.symbol(i), MEDIA_EMOJI));
                }
                line = line.child(cell);
            }
            panel = panel.child(
                line.when(swatches && self.workspace.media.color().is_none(), |el| {
                    el.opacity(0.5)
                }),
            );
        }
        if swatches {
            let toggle = actions::toggle(
                self.workspace.media.color().is_none(),
                &mut self.header.toggle,
                w,
                cx,
            );
            panel = panel.child(
                div()
                    .mt(px(MEDIA_COLOR_PAD))
                    .pt(px(MEDIA_COLOR_PAD))
                    .border_t_1()
                    .border_color(rgb(BORDER))
                    .child(
                        button("ask-icon-color")
                            .track_scroll(&self.header.ask)
                            .w_full()
                            .text_size(px(CAPTION_FONT))
                            .gap(px(MEDIA_COLOR_GAP))
                            .justify_between()
                            .when(self.header.choice_index == n, |el| el.bg(rgb(HOVER)))
                            .child(MEDIA_ASK)
                            .child(toggle)
                            .on_click(cx.listener(move |s, _, w, cx| s.select_choice(n, w, cx))),
                    ),
            );
        }
        panel
    }

    fn picker_tabs(&self, cover: bool, cx: &mut Context<Self>) -> Div {
        let compact = matches!(self.popup, Some(Popup::CalloutIcon(_, true)));
        let mut tabs = row()
            .px(px(EMOJI_NAV_X))
            .h(px(MEDIA_ACTION + SHARE_TAB_PT + SHARE_TAB_PB))
            .flex_shrink_0()
            .border_b_1()
            .border_color(rgb(PRIMARY_BORDER));
        if cover {
            tabs = tabs.child("Gallery").child(div().flex_1()).child(
                button("local-image")
                    .child(PAGE_UPLOAD)
                    .on_click(cx.listener(|s, _, w, cx| s.image_file(true, w, cx))),
            );
        } else {
            for (i, (mode, label)) in [
                (Picker::Emoji, PAGE_EMOJI_TAB),
                (Picker::Icon, PAGE_ICONS_TAB),
                (Picker::Custom, PAGE_CUSTOM_TAB),
            ]
            .into_iter()
            .enumerate()
            {
                if compact && mode == Picker::Custom {
                    continue;
                }
                let active = mode == self.header.mode;
                tabs = tabs.child(
                    column()
                        .h_full()
                        .justify_center()
                        .relative()
                        .child(
                            button(label)
                                .track_scroll(&self.header.tabs[i])
                                .flex_shrink_0()
                                .text_color(rgb(if active { TEXT } else { LABEL }))
                                .font_weight(FontWeight::MEDIUM)
                                .child(label)
                                .on_click(
                                    cx.listener(move |s, _, w, cx| s.change_media_tab(mode, w, cx)),
                                ),
                        )
                        .when(active, |el| {
                            el.child(
                                div()
                                    .absolute()
                                    .bottom_0()
                                    .w_full()
                                    .h(px(SHARE_RULE))
                                    .bg(rgb(TEXT)),
                            )
                        }),
                );
            }
            tabs = tabs.child(div().flex_1())
        }
        if let Some(Popup::CalloutIcon(key, true)) = self.popup
            && !self
                .page()
                .blocks
                .iter()
                .any(|b| b.key == key && !b.callout_symbol().is_empty())
        {
            return tabs;
        }
        tabs.child(
            button("page-remove")
                .track_scroll(&self.header.remove)
                .child(PAGE_REMOVE)
                .on_click(cx.listener(move |s, _, w, cx| {
                    if cover {
                        s.page_mut().cover.clear();
                        s.dismiss_picker(w, cx);
                        s.save(cx)
                    } else {
                        s.set_page_icon(String::new(), w, cx)
                    }
                })),
        )
    }
    fn change_media_tab(&mut self, mode: Picker, w: &mut Window, cx: &mut Context<Self>) {
        self.header.mode = mode;
        self.selected = 0;
        self.header.focus_visible = false;
        self.header.grid = ScrollHandle::new();
        if mode == Picker::Custom {
            self.focus.focus(w, cx)
        } else {
            self.page_ui.input.read(cx).focus_handle(cx).focus(w, cx)
        }
        cx.notify()
    }

    fn picker_filter(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let is_emoji = self.header.mode == Picker::Emoji;
        let control = |id| {
            button(id)
                .size(px(MEDIA_ACTION))
                .flex_shrink_0()
                .p_0()
                .justify_center()
                .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
        };
        let kind = if is_emoji {
            Choices::Tone
        } else {
            Choices::Color
        };
        let options = control("symbol-options")
            .ml(px(MEDIA_ACTION_GAP))
            .tracked_tip(
                self.header.options.clone(),
                if is_emoji { MEDIA_HAND } else { MEDIA_COLOR },
                None,
                TipPlacement::Below,
                TIP_DELAY,
            )
            .when(is_emoji, |el| {
                el.child(icons::page_symbol(
                    MEDIA_HANDS[self.workspace.media.tone().unwrap_or_default()],
                    MEDIA_HAND_FONT,
                ))
            })
            .when(!is_emoji, |el| {
                el.child(
                    div()
                        .size(px(14.))
                        .rounded_full()
                        .bg(tab_icons::tint(self.workspace.media.color().unwrap_or(1))),
                )
            })
            .on_click(cx.listener(move |s, _, w, cx| {
                s.open_choices(kind, s.header.options.bounds(), w, cx)
            }));
        let filled = !self.page_ui.input.read(cx).content.is_empty();
        row()
            .id("media-filter")
            .track_scroll(&self.header.filter)
            .flex_shrink_0()
            .mt(px(MEDIA_FILTER_MT))
            .mb(px(MEDIA_FILTER_MB))
            .mx(px(EMOJI_NAV_X))
            .gap(px(MEDIA_ACTION_GAP))
            .child(
                row()
                    .flex_1()
                    .min_w_0()
                    .h(px(SIDE_NAME_H))
                    .px(px(MEDIA_ACTION_GAP))
                    .gap(px(MEDIA_ACTION_GAP))
                    .border_1()
                    .border_color(rgb(if self.header.choices.is_none() {
                        BLUE
                    } else {
                        PRIMARY_BORDER
                    }))
                    .rounded(px(MENU_RADIUS))
                    .child(icon("lib-search", 16.))
                    .child(div().flex_1().min_w_0().child(self.page_ui.input.clone()))
                    .when(filled, |el| {
                        el.child(
                            control("clear-icon-search")
                                .size(px(SIDE_GLYPH))
                                .track_scroll(&self.header.clear)
                                .child(icon("tab-close", 16.))
                                .on_click(
                                    cx.listener(|s, _, w, cx| {
                                        s.select_picker(s.header.mode, w, cx)
                                    }),
                                ),
                        )
                    }),
            )
            .when(self.popup != Some(Popup::Reaction), |el| {
                el.child(
                    control("random-symbol")
                        .tracked_tip(
                            self.header.shuffle.clone(),
                            PAGE_RANDOM,
                            None,
                            TipPlacement::Below,
                            TIP_DELAY,
                        )
                        .child(icon("pick-shuffle", 16.))
                        .on_click(cx.listener(|s, _, _, cx| s.shuffle_symbol(cx))),
                )
            })
            .child(options)
    }

    fn picker_list(&self, grid: &Grid, height: f32, cx: &mut Context<Self>) -> Stateful<Div> {
        let mut list = column()
            .flex_1()
            .min_h_0()
            .id("page-icon-rows")
            .overflow_y_scroll()
            .track_scroll(&self.header.grid)
            .px(px(EMOJI_NAV_X))
            .pb(px(MEDIA_VIEW_PB))
            .max_h(px(MEDIA_VIEW_MAX))
            .on_scroll(cx.listener(|_, _, _, cx| cx.notify()));
        if grid.keys.is_empty() {
            return list
                .items_center()
                .justify_center()
                .text_color(rgb(MUTED))
                .child(PICK_EMPTY);
        }
        let top = -f32::from(self.header.grid.offset().y);
        let mut at = 0.;
        for line in &grid.lines {
            match line {
                Line::Title(title) => {
                    list = list.child(
                        div()
                            .flex_shrink_0()
                            .h(px(PICK_TITLE))
                            .mb(px(PICK_BOTTOM))
                            .ml(px(PICK_START))
                            .text_color(rgb(LABEL))
                            .font_weight(FontWeight::MEDIUM)
                            .text_size(px(CAPTION_FONT))
                            .child(*title),
                    );
                    at += PICK_TITLE + PICK_BOTTOM;
                }
                Line::Cells(range) => {
                    let mut cells = row().h(px(MEDIA_CELL)).flex_shrink_0();
                    if (at >= top - height && at < top + 2. * height)
                        || range.contains(&self.selected)
                    {
                        for index in range.clone() {
                            let key = grid.keys[index];
                            let label = if self.header.mode == Picker::Emoji {
                                DATA.names.get(key).map_or(key, String::as_str)
                            } else {
                                tab_icons::label(key)
                            };
                            let handle = ScrollHandle::new();
                            let symbol = self.icon_value(key);
                            cells = cells.child(
                                row()
                                    .id(("pick-page-symbol", index))
                                    .cursor_pointer()
                                    .size(px(MEDIA_CELL))
                                    .flex_shrink_0()
                                    .justify_center()
                                    .rounded(px(MEDIA_CELL_R))
                                    .hover(|el| el.bg(rgb(HOVER)))
                                    .when(
                                        self.header.focus_visible && self.selected == index,
                                        |el| el.border_1().border_color(rgb(BLUE)),
                                    )
                                    .on_mouse_move(cx.listener(move |s, _, _, cx| {
                                        if s.selected != index || s.header.focus_visible {
                                            s.selected = index;
                                            s.header.focus_visible = false;
                                            cx.notify()
                                        }
                                    }))
                                    .tracked_tip(
                                        handle.clone(),
                                        label.replace('_', " "),
                                        None,
                                        TipPlacement::Below,
                                        TIP_DELAY,
                                    )
                                    .child(icons::page_symbol(&symbol, MEDIA_EMOJI))
                                    .on_click(cx.listener(move |s, _, w, cx| {
                                        cx.stop_propagation();
                                        s.pick_symbol(key, handle.bounds(), w, cx)
                                    })),
                            );
                        }
                    }
                    list = list.child(cells);
                    at += MEDIA_CELL;
                }
            }
        }
        list
    }
    fn picker_categories(&self, grid: &Grid, cx: &mut Context<Self>) -> Stateful<Div> {
        let is_emoji = self.header.mode == Picker::Emoji;
        let mut nav = row()
            .id("media-nav")
            .track_scroll(&self.header.nav)
            .px(px(EMOJI_NAV_X))
            .pt(px(EMOJI_NAV_TOP))
            .pb(px(EMOJI_NAV_BOTTOM))
            .border_t_1()
            .border_color(rgb(BORDER))
            .justify_between()
            .flex_shrink_0();
        let top = self.header.grid.top_item();
        let mut sections = Vec::new();
        for (i, line) in grid.lines.iter().enumerate() {
            if let Line::Title(title) = line {
                sections.push((*title, i));
            }
        }
        let selected = sections
            .iter()
            .rev()
            .find(|(_, i)| *i <= top)
            .map(|(title, _)| *title);
        let names: Vec<_> = if is_emoji {
            std::iter::once(PICK_RECENT)
                .chain(DATA.groups.iter().map(|(name, _)| name.as_str()))
                .collect()
        } else {
            tab_icons::categories()
                .filter(|title| sections.iter().any(|(n, _)| n == title))
                .collect()
        };
        let icons = if is_emoji {
            [
                "pick-recent",
                "pick-people",
                "pick-nature",
                "pick-food",
                "pick-ball",
                "pick-plane",
                "pick-bulb",
                "page-local",
                "pick-flag",
            ]
        } else {
            [
                "pick-recent",
                "pick-people",
                "pick-nature",
                "pick-pizza",
                "pick-ball",
                "pick-plane",
                "pick-cube",
                "pick-arrows",
                "pick-circle",
            ]
        };
        for title in names {
            let row_index = sections.iter().find(|(n, _)| *n == title).map(|(_, i)| *i);
            let index = if is_emoji {
                DATA.groups
                    .iter()
                    .position(|(s, _)| s == title)
                    .map_or(0, |i| i + 1)
            } else {
                tab_icons::categories()
                    .position(|s| s == title)
                    .unwrap_or(0)
            };
            nav = nav.child(
                button(("symbol-category", index))
                    .size(px(MEDIA_CELL))
                    .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
                    .p_0()
                    .justify_center()
                    .flex_shrink_0()
                    .tip(title, None, TipPlacement::Below, TIP_DELAY)
                    .when(selected == Some(title), |el| el.bg(rgb(HOVER)))
                    .when(row_index.is_none(), |el| el.opacity(0.35).cursor_default())
                    .child(icon(icons[index], MEDIA_NAV_ICON))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        if let Some(row) = row_index {
                            s.header.grid.scroll_to_top_of_item(row);
                            cx.notify()
                        }
                    })),
            );
        }
        nav
    }

    pub(in crate::ui) fn header_picker(
        &mut self,
        frame: MenuFrame,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let inline = if let Some(Popup::InlineEmoji(field)) = self.popup {
            Some(field)
        } else {
            None
        };
        let reaction = self.popup == Some(Popup::Reaction);
        let cover = self.popup == Some(Popup::Cover);
        let upload = self.header.mode == Picker::Custom;
        let view = w.viewport_size();
        let compact = matches!(self.popup, Some(Popup::CalloutIcon(_, true)));
        let width = (if compact {
            CALLOUT_MENU_WIDTH
        } else if inline.is_some() {
            INLINE_EMOJI_W
        } else {
            PAGE_PICK_W
        })
        .min(f32::from(view.width) - 2. * MENU_PAD);
        let height = (if inline.is_some() {
            let grid = self.header_grid(cx);
            let mut height = MEDIA_VIEW_PB;
            let mut categories = false;
            for line in &grid.lines {
                height += match line {
                    Line::Cells(_) => MEDIA_CELL,
                    Line::Title(_) => {
                        categories = true;
                        PICK_TITLE + PICK_BOTTOM
                    }
                };
            }
            let nav = if categories {
                EMOJI_NAV_TOP + MEDIA_CELL + EMOJI_NAV_BOTTOM + 1.
            } else {
                0.
            };
            height.clamp(MEDIA_CELL, MEDIA_VIEW_MAX) + nav
        } else if compact {
            CALLOUT_MENU_HEIGHT
        } else if cover {
            if self.page().cover.starts_with("file:") {
                155.
            } else {
                112.
            }
        } else if upload {
            142.
        } else {
            MEDIA_HEIGHT
        })
        .min(f32::from(view.height) - 2. * MENU_PAD);
        let slot = self.header.icon.bounds();
        let origin = if let Some(field) = inline {
            let Some(origin) = self.command_anchor(field, cx) else {
                cx.on_next_frame(w, |_, _, cx| cx.notify());
                return div().id("inline-emoji-measure");
            };
            origin
        } else if let Some(Popup::CalloutIcon(key, from_menu)) = self.popup {
            if from_menu {
                self.header.callout_anchor
            } else {
                self.editor_state
                    .callouts
                    .get(&key)
                    .map(|h| h.bounds())
                    .filter(|b| b.size.width > px(0.))
                    .unwrap_or(self.header.callout_anchor)
            }
        } else if reaction {
            self.editor_state.bar.react.bounds()
        } else if self.workspace_picker() {
            self.settings.icon.bounds()
        } else if cover {
            Bounds::new(self.menu_anchor, Size::default())
        } else if self.page().icon.is_empty() || slot.size.width == px(0.) {
            self.header.controls.bounds()
        } else {
            slot
        };
        let mut panel = menu()
            .p_0()
            .gap_0()
            .w(px(width))
            .h(px(height))
            .occlude()
            .id("page-icon-picker")
            .track_scroll(&self.header.picker)
            .overflow_hidden()
            .when(!reaction && inline.is_none(), |el| {
                el.child(self.picker_tabs(cover, cx))
            });
        if cover {
            let mut colors = row().gap(px(MENU_INSET)).p(px(EMOJI_NAV_X));
            for color in COVER_COLORS {
                colors = colors.child(
                    div()
                        .id(("color", color as usize))
                        .flex_1()
                        .h(px(40.))
                        .bg(rgb(color))
                        .rounded(px(MENU_RADIUS))
                        .cursor_pointer()
                        .on_click(cx.listener(move |s, _, w, cx| {
                            s.page_mut().cover = format!("{color:06x}");
                            s.dismiss_picker(w, cx);
                            s.save(cx)
                        })),
                )
            }
            panel = panel.child(colors);
            if self.page().cover.starts_with("file:") {
                let pos = self.page().cover_position.unwrap_or(50).min(100);
                let mut controls = row().px(px(EMOJI_NAV_X)).gap(px(6.)).child("Position");
                for (step, label) in [(-5, "↑"), (5, "↓"), (0, "Center")] {
                    controls = controls.child(button(label).child(label).on_click(cx.listener(
                        move |s, _, _, cx| {
                            if s.page().locked {
                                return;
                            }
                            let pos = i16::from(s.page().cover_position.unwrap_or(50));
                            s.page_mut().cover_position = Some(if step == 0 {
                                50
                            } else {
                                (pos + step).clamp(0, 100) as u8
                            });
                            s.save(cx);
                            cx.notify();
                        },
                    )));
                }
                panel = panel.child(controls.child(format!("{pos}%")));
            }
        } else if upload {
            panel = panel.child(
                row().flex_1().justify_center().child(
                    button("local-image")
                        .child(PAGE_UPLOAD)
                        .on_click(cx.listener(|s, _, w, cx| s.image_file(false, w, cx))),
                ),
            );
        } else {
            let grid = self.header_grid(cx);
            panel = panel
                .when(inline.is_none(), |el| el.child(self.picker_filter(cx)))
                .child(self.picker_list(&grid, height, cx))
                .when(
                    grid.lines.iter().any(|line| matches!(line, Line::Title(_))),
                    |el| el.child(self.picker_categories(&grid, cx)),
                );
        }
        let layer = if self.workspace_picker() { 2 } else { 0 };
        let mut overlay = div()
            .id("picker-overlay")
            .absolute()
            .inset_0()
            .child(
                div()
                    .id("dismiss-picker")
                    .absolute()
                    .inset_0()
                    .occlude()
                    .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
                    .on_click(cx.listener(|s, _, w, cx| s.dismiss_picker(w, cx))),
            )
            .child(
                anchored()
                    .attach(
                        origin,
                        if reaction {
                            Anchor::BottomCenter
                        } else {
                            Anchor::BottomLeft
                        },
                    )
                    .anchor(if reaction {
                        Anchor::TopCenter
                    } else {
                        Anchor::TopLeft
                    })
                    .offset(point(
                        px(0.),
                        px(if inline.is_some() {
                            INLINE_EMOJI_GAP
                        } else {
                            PAGE_PICK_GAP
                        }),
                    ))
                    .snap_to_window_with_margin(px(MENU_PAD))
                    .child(self.popup_layers[layer].wrap(
                        panel,
                        if reaction {
                            Origin::Vertical(origin.center().y)
                        } else {
                            Origin::TopLeft
                        },
                        frame,
                    )),
            );
        if let Some(choices) = self.header.choices {
            let body = self.choices_popup(choices, w, cx);
            let frame = self.header.sub_layer.frame(Popup::Icons, w, cx);
            let b = self.header.origin;
            let above = b.bottom() + px(3. * MEDIA_CELL) > view.height;
            let (outer, inner, pivot, dy) = if above {
                (
                    Anchor::TopLeft,
                    Anchor::BottomLeft,
                    Origin::BottomLeft,
                    -PICK_GAP,
                )
            } else {
                (
                    Anchor::BottomLeft,
                    Anchor::TopLeft,
                    Origin::TopLeft,
                    PICK_GAP,
                )
            };
            overlay = overlay
                .child(
                    div()
                        .id("dismiss-picker-choice")
                        .absolute()
                        .inset_0()
                        .occlude()
                        .on_click(cx.listener(|s, _, w, cx| s.close_choices(w, cx))),
                )
                .child(
                    anchored()
                        .attach(b, outer)
                        .anchor(inner)
                        .offset(point(px(0.), px(dy)))
                        .snap_to_window_with_margin(px(MENU_PAD))
                        .child(self.header.sub_layer.wrap(body, pivot, frame)),
                );
        }
        overlay.children(self.header.sub_layer.finish(w, cx))
    }
}
