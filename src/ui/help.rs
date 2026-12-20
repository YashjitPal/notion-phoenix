//! Disconnected Windows Help menu and shortcut reference.
use super::*;
use std::time::Duration;

const MORE_ITEMS: [&str; 5] = [
    HELP_SHORTCUTS,
    HELP_SOCIAL,
    HELP_TERMS,
    HELP_STATUS,
    HELP_CACHE,
];
const SYMBOLS: [&str; 7] = [
    "key-popular",
    "key-desktop",
    "key-create",
    "key-edit",
    "key-markdown",
    "key-commands",
    "key-slash",
];

#[derive(Default)]
pub(crate) struct HelpState {
    pub trigger: ScrollHandle,
    pub panel: ScrollHandle,
    pub more: ScrollHandle,
    pub branch: ScrollHandle,
    pub child: bool,
    pub selected: Option<usize>,
    previous: Option<FocusHandle>,
    pending: Option<(usize, Task<()>)>,
    last: Option<Point<Pixels>>,
    pub browser: Browser,
}

#[derive(Default)]
pub(crate) struct Browser {
    pub modal: ScrollHandle,
    pub list: ScrollHandle,
    pub search: ScrollHandle,
    pub clear: ScrollHandle,
    pub overflow: ScrollHandle,
    pub popup: ScrollHandle,
    pub choices: Vec<usize>,
    pub active: usize,
    pub count: usize,
    pub searching: bool,
    pub open: bool,
    selected: Option<usize>,
    transition: Tween,
    pills: [Tween; 7],
    jump: Option<(Pixels, Pixels, Tween)>,
}

fn step(index: Option<usize>, back: bool, len: usize) -> Option<usize> {
    (len != 0).then(|| match (index, back) {
        (Some(i), true) => (i + len - 1) % len,
        (Some(i), false) => (i + 1) % len,
        (None, true) => len - 1,
        (None, false) => 0,
    })
}

impl Nori {
    pub(super) fn open_help(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.help = HelpState {
            previous: w.focused(cx),
            trigger: self.help.trigger.clone(),
            ..Default::default()
        };
        self.show(Popup::Help, w, cx);
    }
    fn close_help(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.help.pending = None;
        self.popup = None;
        if let Some(handle) = self.help.previous.take() {
            handle.focus(w, cx);
        }
        cx.notify()
    }
    fn open_shortcuts(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.popup != Some(Popup::Help) {
            self.help.previous = w.focused(cx)
        }
        self.help.pending = None;
        self.help.browser = Default::default();
        self.query.update(cx, |q, cx| {
            q.placeholder(KEY_SEARCH);
            q.set(String::new(), w, cx)
        });
        self.show(Popup::Shortcuts, w, cx)
    }
    fn help_action(&mut self, child: bool, i: usize, w: &mut Window, cx: &mut Context<Self>) {
        self.help.pending = None;
        let url = match (child, i) {
            (false, 0) => HELP_GUIDE_URL,
            (false, 1) => {
                self.help.child = true;
                self.help.selected = Some(0);
                cx.notify();
                return;
            }
            (false, 2) => {
                self.close_help(w, cx);
                self.show_updates(w, cx);
                return;
            }
            (true, 0) => return self.open_shortcuts(w, cx),
            (true, 1) => HELP_SOCIAL_URL,
            (true, 2) => HELP_TERMS_URL,
            (true, 3) => HELP_STATUS_URL,
            _ => return,
        };
        self.close_help(w, cx);
        cx.open_url(url)
    }
    fn hover_help(
        &mut self,
        child: bool,
        i: usize,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        let h = &mut self.help;
        let last = h.last.replace(position);
        if child {
            h.pending = None;
            if h.selected != Some(i) {
                h.selected = Some(i);
                cx.notify()
            }
            return;
        }
        if h.child == (i == 1) {
            h.pending = None;
            if !h.child && h.selected != Some(i) {
                h.selected = Some(i);
                cx.notify()
            }
            return;
        }
        if h.pending.as_ref().is_some_and(|(n, _)| *n == i) {
            return;
        }
        let ms = if !h.child {
            h.selected = Some(i);
            cx.notify();
            EXTENSION_OPEN_MS
        } else if last.is_some_and(|p| actions::on_path(p, position, h.branch.bounds())) {
            EXTENSION_AIM_MS
        } else {
            EXTENSION_CLOSE_MS
        };
        let timer = cx
            .background_executor()
            .timer(Duration::from_millis(ms as u64));
        h.pending = Some((
            i,
            cx.spawn(async move |weak, cx| {
                timer.await;
                let _ = weak.update(cx, |s, cx| {
                    if s.popup == Some(Popup::Help) {
                        s.help.pending = None;
                        s.help.child = i == 1;
                        s.help.selected = if i == 1 { None } else { Some(i) };
                        cx.notify()
                    }
                });
            }),
        ))
    }
    pub(crate) fn help_key(
        &mut self,
        e: &KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = e.keystroke.key.as_str();
        let mods = e.keystroke.modifiers;
        if matches!(self.popup, None | Some(Popup::Help | Popup::Shortcuts))
            && self.presentation.is_none()
            && mods.control
            && mods.alt
            && !mods.shift
            && key == KEY_BINDING.rsplit('+').next().unwrap()
        {
            if self.popup == Some(Popup::Shortcuts) {
                self.close_help(w, cx)
            } else {
                self.open_shortcuts(w, cx)
            }
            return true;
        }
        if self.popup == Some(Popup::Shortcuts) {
            let b = &mut self.help.browser;
            if b.open {
                match key {
                    "escape" => b.open = false,
                    "up" | "down" | "tab" => {
                        b.selected = step(b.selected, key == "up" || mods.shift, b.choices.len())
                    }
                    "enter" | "space" => {
                        if let Some(i) = b.selected.and_then(|n| b.choices.get(n)).copied() {
                            self.jump_section(i, w, cx)
                        }
                    }
                    _ => {}
                }
                cx.notify();
                return true;
            }
            match key {
                "escape" => self.close_help(w, cx),
                "f" if mods.control => self.key_search(true, w, cx),
                "up" | "down" | "pageup" | "pagedown" if !b.searching => {
                    let dy = if key.starts_with("page") {
                        b.list.bounds().size.height
                    } else {
                        px(KEY_ROW)
                    };
                    b.jump = None;
                    b.list.set_offset(point(
                        px(0.),
                        b.list.offset().y + if key.ends_with("up") { dy } else { -dy },
                    ));
                    cx.notify();
                }
                _ => return false,
            }
            return true;
        }
        if self.popup != Some(Popup::Help) {
            return false;
        }
        let h = &mut self.help;
        h.pending = None;
        match key {
            "left" | "escape" if h.child => {
                h.child = false;
                h.selected = Some(1)
            }
            "escape" => self.close_help(w, cx),
            "up" | "down" | "tab" => {
                h.selected = step(
                    h.selected,
                    key == "up" || mods.shift,
                    if h.child { MORE_ITEMS.len() - 1 } else { 3 },
                )
            }
            "right" if !h.child && h.selected == Some(1) => self.help_action(false, 1, w, cx),
            "enter" | "space" => {
                if let Some(i) = h.selected {
                    let child = h.child;
                    self.help_action(child, i, w, cx)
                }
            }
            _ => {}
        }
        cx.notify();
        true
    }

    pub(super) fn help_popup(
        &mut self,
        frame: MenuFrame,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let root = self.help.trigger.bounds();
        let mut panel = MenuFrame::OPAQUE
            .panel()
            .id("help-menu")
            .occlude()
            .track_scroll(&self.help.panel)
            .w(px(HELP_W))
            .max_w(px(HELP_MAX));
        for (i, (label, glyph)) in [(HELP_GUIDE, "help-docs"), (HELP_MORE, "fly-more")]
            .into_iter()
            .enumerate()
        {
            let active = if self.help.child {
                i == 1
            } else {
                self.help.selected == Some(i)
            };
            panel = panel.child(
                MenuFrame::OPAQUE
                    .item(("help-option", i))
                    .when(active, |el| el.bg(rgb(HOVER)))
                    .child(icon(glyph, SIDE_GLYPH))
                    .child(label)
                    .when(i == 1, |el| {
                        el.track_scroll(&self.help.more)
                            .child(div().flex_1())
                            .child(icon("right", CAPTION_FONT))
                    })
                    .on_mouse_move(cx.listener(move |s, e: &MouseMoveEvent, _, cx| {
                        s.hover_help(false, i, e.position, cx)
                    }))
                    .on_click(cx.listener(move |s, _, w, cx| {
                        cx.stop_propagation();
                        s.help_action(false, i, w, cx)
                    })),
            );
        }
        let mut news = column()
            .mt(px(HELP_FEED_GAP + MENU_PAD))
            .min_h(px(HELP_FEED_H))
            .border_t_1()
            .border_color(rgba(SIDE_DIVIDER_COLOR))
            .pt(px(HELP_FEED_PAD))
            .child(
                row()
                    .mt(px(HELP_FEED_TITLE))
                    .mb(px(HELP_FEED_BOTTOM))
                    .px(px(MENU_INSET))
                    .justify_between()
                    .text_color(rgb(MUTED))
                    .text_size(px(CAPTION_FONT))
                    .font_weight(FontWeight::MEDIUM)
                    .child(HELP_NEWS)
                    .child(
                        div()
                            .text_size(px(HELP_HINT_FONT))
                            .child(concat!("v", env!("CARGO_PKG_VERSION"))),
                    ),
            );
        for (glyph, title, subtitle) in super::updates::HIGHLIGHTS {
            news = news.child(
                row()
                    .px(px(MENU_INSET))
                    .py(px(5.))
                    .gap(px(10.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(32.))
                            .rounded(px(7.))
                            .bg(rgb(SIDE))
                            .child(icon(glyph, 18.).text_color(rgb(LABEL))),
                    )
                    .child(
                        column()
                            .min_w_0()
                            .flex_1()
                            .child(
                                div()
                                    .text_size(px(14.))
                                    .line_height(px(19.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(title),
                            )
                            .child(
                                div()
                                    .text_size(px(HELP_HINT_FONT))
                                    .line_height(px(16.))
                                    .text_color(rgb(LABEL))
                                    .child(subtitle),
                            ),
                    ),
            );
        }
        panel = panel.child(
            news.child(
                MenuFrame::OPAQUE
                    .item("release-notes")
                    .mt(px(4.))
                    .when(self.help.selected == Some(2) && !self.help.child, |el| {
                        el.bg(rgb(HOVER))
                    })
                    .text_size(px(CAPTION_FONT))
                    .text_color(rgb(BLUE))
                    .child(if self.update_available() {
                        "View update"
                    } else {
                        "See all release notes"
                    })
                    .child(div().flex_1())
                    .child(icon("right", CAPTION_FONT))
                    .on_mouse_move(cx.listener(|s, e: &MouseMoveEvent, _, cx| {
                        s.hover_help(false, 2, e.position, cx)
                    }))
                    .on_click(cx.listener(|s, _, w, cx| {
                        cx.stop_propagation();
                        s.help_action(false, 2, w, cx)
                    })),
            ),
        );
        let mut overlay = div()
            .id("help-layer")
            .absolute()
            .inset_0()
            .child(
                div()
                    .id("help-dismiss")
                    .absolute()
                    .inset_0()
                    .occlude()
                    .on_click(cx.listener(|s, _, w, cx| s.close_help(w, cx))),
            )
            .child(
                anchored()
                    .attach(root, Anchor::TopLeft)
                    .anchor(Anchor::BottomLeft)
                    .offset(point(px(0.), px(-HELP_GAP)))
                    .snap_to_window_with_margin(px(MENU_PAD))
                    .child(self.popup_layers[0].wrap(panel, Origin::BottomLeft, frame)),
            );
        if self.help.child {
            let mut child = MenuFrame::OPAQUE
                .panel()
                .id("help-child")
                .occlude()
                .track_scroll(&self.help.branch)
                .min_w(px(HELP_MIN));
            for (i, label) in MORE_ITEMS.into_iter().enumerate() {
                let disabled = i == MORE_ITEMS.len() - 1;
                let item = MenuFrame::OPAQUE
                    .item(("more-help", i))
                    .child(label)
                    .when(i == 0, |el| {
                        el.child(div().flex_1()).child(
                            div()
                                .text_size(px(HELP_HINT_FONT))
                                .text_color(rgb(MUTED))
                                .child(caps(KEY_BINDING).join("+")),
                        )
                    })
                    .when(self.help.selected == Some(i), |el| el.bg(rgb(HOVER)))
                    .when(disabled, |el| {
                        el.cursor_default().text_color(rgb(MUTED)).tip(
                            "This workspace has no offline page cache.",
                            None,
                            TipPlacement::Above,
                            TIP_DELAY,
                        )
                    })
                    .when(!disabled, |el| {
                        el.on_mouse_move(cx.listener(move |s, e: &MouseMoveEvent, _, cx| {
                            s.hover_help(true, i, e.position, cx)
                        }))
                        .on_click(cx.listener(move |s, _, w, cx| {
                            cx.stop_propagation();
                            s.help_action(true, i, w, cx)
                        }))
                    });
                child = child.child(item)
            }
            child = child.child(
                div()
                    .mt(px(MENU_PAD))
                    .pt(px(MENU_PAD))
                    .border_t_1()
                    .border_color(rgba(SIDE_DIVIDER_COLOR))
                    .px(px(MENU_INSET))
                    .text_size(px(CAPTION_FONT))
                    .line_height(px(INBOX_BODY_LINE))
                    .text_color(rgb(MUTED))
                    .child(concat!("Notion Phoenix ", env!("CARGO_PKG_VERSION"))),
            );
            let b = self.help.more.bounds();
            let sub = self.popup_layers[1].frame(Popup::Help, w, cx);
            overlay = overlay.child(
                anchored()
                    .attach(b, Anchor::TopRight)
                    .anchor(Anchor::TopLeft)
                    .offset(point(px(MENU_PAD), px(-MENU_PAD)))
                    .snap_to_window_with_margin(px(MENU_PAD))
                    .child(self.popup_layers[1].wrap(child, Origin::Beside(b.center()), sub)),
            )
        }
        overlay
    }

    pub(crate) fn reset_key_results(&mut self, cx: &mut Context<Self>) {
        let b = &mut self.help.browser;
        b.jump = None;
        b.list.set_offset(Point::default());
        b.open = false;
        b.active = results(&self.query.read(cx).content)
            .first()
            .map_or(0, |r| r.0);
        cx.notify()
    }
    fn key_search(&mut self, visible: bool, w: &mut Window, cx: &mut Context<Self>) {
        let b = &mut self.help.browser;
        b.searching = visible;
        b.open = false;
        if visible {
            self.query
                .update(cx, |q, cx| q.focus_at(q.content.len(), w, cx));
        } else {
            self.query.update(cx, |q, cx| q.set(String::new(), w, cx));
            self.focus.focus(w, cx);
            self.reset_key_results(cx)
        }
        cx.notify()
    }
    fn jump_section(&mut self, id: usize, w: &mut Window, cx: &mut Context<Self>) {
        let b = &mut self.help.browser;
        b.open = false;
        let rows = results(&self.query.read(cx).content);
        if let Some(index) = rows.iter().position(|r| r.0 == id)
            && let Some(bounds) = b.list.bounds_for_item(index)
        {
            let target = (b.list.bounds().top() - bounds.top()).max(-b.list.max_offset().y);
            let mut motion = Tween::ease_in_out();
            motion.animate(0., KEY_SEARCH_MS, w, cx);
            b.jump = Some((b.list.offset().y, target, motion));
            b.active = id;
        }
        cx.notify()
    }
    fn key_nav(
        &mut self,
        ids: &[usize],
        width: f32,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let b = &mut self.help.browser;
        let t = b
            .transition
            .animate(f32::from(b.searching), KEY_SEARCH_MS, w, cx);
        let room = width * KEY_PILL_FRACTION - if b.searching { KEY_CAP } else { 0. };
        let mut left = room;
        let mut shown = 0;
        for &id in ids {
            let label = KEY_SECTIONS[id].0;
            let mut run = w.text_style().to_run(label.len());
            run.font = font("Segoe UI Variable Display");
            run.font.weight = FontWeight::MEDIUM;
            let size = f32::from(
                w.text_system()
                    .shape_line(label.into(), px(KEY_DESC), &[run], None)
                    .width(),
            );
            left -= (size + KEY_MEASURE_PAD).min(KEY_CAP);
            if left < 0. {
                break;
            }
            shown += 1;
        }
        shown = shown.min(ids.len().saturating_sub(1));
        let mut order = ids.to_vec();
        if shown > 0
            && let Some(i) = order.iter().position(|&id| id == b.active)
            && i >= shown
        {
            let id = order.remove(i);
            order.insert(shown - 1, id);
        }
        b.choices = order.split_off(shown);
        let pill = |i| {
            row()
                .id(("category", i))
                .h(px(KEY_PILL_H))
                .px(px(KEY_PILL_X))
                .cursor_pointer()
                .rounded(px(KEY_PILL_R))
                .flex_shrink_0()
                .gap(px(KEY_GAP))
                .text_color(rgb(MUTED))
                .hover(|e| e.bg(rgba(SIDE_INTERACTIVE)))
        };
        let mut bar = row()
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .gap(px(KEY_PILL_GAP));
        for id in order {
            let active = id == b.active;
            let a = b.pills[id].animate(f32::from(active), KEY_PILL_S * 1000., w, cx);
            bar = bar.child(
                pill(id)
                    .bg(Hsla::from(rgb(HOVER)).opacity(a))
                    .when(active, |el| el.text_color(rgb(TEXT)))
                    .child(icon(SYMBOLS[id], SIDE_GLYPH).text_color(rgb(MUTED)))
                    .child(KEY_SECTIONS[id].0)
                    .on_click(cx.listener(move |s, _, w, cx| {
                        cx.stop_propagation();
                        s.jump_section(id, w, cx)
                    })),
            );
        }
        if !b.choices.is_empty() {
            let active = b.choices.contains(&b.active);
            bar = bar.child(
                pill(KEY_SECTIONS.len())
                    .track_scroll(&b.overflow)
                    .child(if active {
                        KEY_SECTIONS[b.active].0
                    } else {
                        KEY_MORE
                    })
                    .when(active, |el| {
                        el.bg(rgb(HOVER)).child(icon("key-down", CAPTION_FONT))
                    })
                    .on_click(cx.listener(|s, _, _, cx| {
                        cx.stop_propagation();
                        let b = &mut s.help.browser;
                        b.selected = None;
                        b.open = !b.open;
                        cx.notify()
                    })),
            )
        }
        row()
            .flex_shrink_0()
            .px(px(KEY_INSET))
            .h(px(KEY_NAV_H))
            .text_size(px(KEY_DESC))
            .font_weight(FontWeight::MEDIUM)
            .child(bar)
            .child(
                button("search-shortcuts")
                    .size(px(KEY_PILL_H))
                    .rounded(px(KEY_PILL_R))
                    .px_0()
                    .justify_center()
                    .tracked_tip(
                        b.search.clone(),
                        KEY_SEARCH,
                        None,
                        TipPlacement::Above,
                        TIP_DELAY,
                    )
                    .child(icon("search", SIDE_GLYPH).text_color(rgb(MUTED)))
                    .on_click(cx.listener(|s, _, w, cx| {
                        cx.stop_propagation();
                        s.key_search(true, w, cx)
                    })),
            )
            .when(b.searching || t > 0., |el| {
                el.child(
                    row()
                        .w(px(t * KEY_SEARCH_W))
                        .min_w_0()
                        .overflow_hidden()
                        .opacity(t)
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .overflow_hidden()
                                .font_weight(FontWeight::NORMAL)
                                .child(self.query.clone()),
                        )
                        .child(
                            button("close-shortcuts-search")
                                .size(px(MENU_ROW))
                                .px_0()
                                .justify_center()
                                .tracked_tip(
                                    b.clear.clone(),
                                    KEY_CLOSE,
                                    None,
                                    TipPlacement::Above,
                                    TIP_DELAY,
                                )
                                .child(icon("tab-close", SIDE_GLYPH))
                                .on_click(cx.listener(|s, _, w, cx| {
                                    cx.stop_propagation();
                                    s.key_search(false, w, cx)
                                })),
                        ),
                )
            })
    }
    fn key_overflow(&mut self, w: &mut Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let b = &self.help.browser;
        let menu = MenuFrame::OPAQUE
            .panel()
            .id("key-categories")
            .occlude()
            .min_w(px(HELP_MIN))
            .max_h(w.viewport_size().height - px(tab_height(w) + MENU_PAD * 2.))
            .overflow_y_scroll()
            .track_scroll(&b.popup)
            .children(b.choices.iter().enumerate().map(|(i, &id)| {
                MenuFrame::OPAQUE
                    .item(("overflow-section", id))
                    .when(b.selected == Some(i), |el| el.bg(rgb(HOVER)))
                    .child(icon(SYMBOLS[id], SIDE_GLYPH))
                    .child(KEY_SECTIONS[id].0)
                    .on_mouse_move(cx.listener(move |s, _, _, cx| {
                        if s.help.browser.selected != Some(i) {
                            s.help.browser.selected = Some(i);
                            cx.notify()
                        }
                    }))
                    .on_click(cx.listener(move |s, _, w, cx| {
                        cx.stop_propagation();
                        s.jump_section(id, w, cx)
                    }))
            }));
        let layer = &mut self.popup_layers[2];
        let frame = layer.frame(Popup::Shortcuts, w, cx);
        div()
            .id("dismiss-categories")
            .absolute()
            .inset_0()
            .occlude()
            .child(
                anchored()
                    .attach(b.overflow.bounds(), Anchor::BottomCenter)
                    .anchor(Anchor::TopCenter)
                    .offset(point(px(0.), px(MENU_PAD)))
                    .snap_to_window_with_margin(px(MENU_PAD))
                    .child(layer.wrap(menu, Origin::TopCenter, frame)),
            )
            .on_click(cx.listener(|s, _, _, cx| {
                cx.stop_propagation();
                s.help.browser.open = false;
                cx.notify()
            }))
    }
    pub(super) fn shortcuts_popup(
        &mut self,
        frame: MenuFrame,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let viewport = w.viewport_size();
        let width = px(KEY_WIDTH).min((viewport.width - px(KEY_GUTTER)).max(px(1.)));
        let height =
            px(KEY_HEIGHT).min((viewport.height - px(tab_height(w) + KEY_GUTTER)).max(px(1.)));
        let query = self.query.read(cx).content.to_lowercase();
        let filtered = results(&query);
        let ids: Vec<_> = filtered.iter().map(|r| r.0).collect();
        let b = &mut self.help.browser;
        b.count = filtered.iter().map(|r| r.1.len()).sum();
        if let Some((from, to, tween)) = &mut b.jump {
            let t = tween.animate(1., KEY_SEARCH_MS, w, cx);
            b.list.set_offset(point(px(0.), *from + (*to - *from) * t));
            if t == 1. {
                b.jump = None
            }
        } else if let Some((id, _)) = ids
            .iter()
            .enumerate()
            .filter_map(|(i, &id)| {
                let bounds = b.list.bounds_for_item(i)?;
                let y = bounds.top() + b.list.offset().y - b.list.bounds().top();
                (y <= px(KEY_NEAR)).then_some((id, y.abs()))
            })
            .min_by(|a, b| f32::from(a.1).total_cmp(&b.1.into()))
        {
            b.active = id;
        }
        let bar = self.key_nav(&ids, width.into(), w, cx);
        let b = &self.help.browser;
        let mut list = column()
            .id("shortcut-list")
            .track_scroll(&b.list)
            .overflow_y_scroll()
            .flex_1()
            .min_w_0()
            .pl(px(KEY_INSET))
            .pr(px(KEY_END))
            .pb(px(KEY_TOP))
            .pt(px(KEY_FADE_H))
            .on_scroll(cx.listener(|s, _, _, cx| {
                s.help.browser.jump = None;
                cx.notify()
            }));
        if filtered.is_empty() {
            list = list.child(
                column()
                    .h(px(KEY_EMPTY_H))
                    .items_center()
                    .justify_center()
                    .text_center()
                    .gap(px(KEY_TITLE_GAP))
                    .child(
                        div()
                            .font_weight(FontWeight::LIGHT)
                            .text_size(px(KEY_EMPTY_FONT))
                            .child(KEY_EMPTY),
                    )
                    .child(
                        div()
                            .max_w(px(KEY_EMPTY_W))
                            .text_color(rgb(MUTED))
                            .child(KEY_EMPTY_DESC),
                    ),
            );
        }
        for (id, rows) in filtered {
            list = list.child(key_group(id, rows, &query))
        }
        let modal = column()
            .id("shortcuts-dialog")
            .occlude()
            .w(width)
            .h(height)
            .overflow_hidden()
            .rounded(px(KEY_RADIUS))
            .text_size(px(KEY_DESC))
            .track_scroll(&b.modal)
            .bg(rgb(POPOVER))
            .shadow(dialog::shadow())
            .child(
                div()
                    .pt(px(KEY_TOP))
                    .pl(px(KEY_INSET))
                    .text_size(px(DIALOG_FONT * KEY_TITLE_EM))
                    .line_height(px(DIALOG_FONT * KEY_TITLE_EM * 1.2))
                    .font_weight(FontWeight::BOLD)
                    .child(KEY_TITLE),
            )
            .child(bar)
            .child(
                row()
                    .items_stretch()
                    .flex_1()
                    .min_h_0()
                    .relative()
                    .child(list)
                    .child(self.scrollbar("key-scroll", &b.list, cx))
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left(px(KEY_INSET))
                            .right(px(KEY_INSET))
                            .h(px(KEY_FADE_H))
                            .bg(linear_gradient(
                                180.,
                                linear_color_stop(rgb(POPOVER), 0.),
                                linear_color_stop(rgba(POPOVER << 8), 1.),
                            )),
                    ),
            )
            .on_click(|_, _, cx| cx.stop_propagation());
        let zoom = self.popup_layers[1].frame(Popup::Shortcuts, w, cx);
        div()
            .id("shortcut-overlay")
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .pt(px(tab_height(w)))
            .justify_center()
            .items_center()
            .child(self.popup_layers[0].wrap(
                div().absolute().inset_0().bg(rgba(DIALOG_UNDERLAY)),
                Origin::Fade,
                frame,
            ))
            .child(self.popup_layers[1].wrap(modal, Origin::Dialog, zoom))
            .when(b.open, |el| el.child(self.key_overflow(w, cx)))
            .on_click(cx.listener(|s, _, w, cx| {
                cx.stop_propagation();
                s.close_help(w, cx)
            }))
    }
}

fn results(query: &str) -> Vec<(usize, Vec<&'static KeyEntry>)> {
    let needle = query.to_lowercase();
    let all = needle.trim().is_empty();
    KEY_SECTIONS
        .iter()
        .enumerate()
        .filter_map(|(id, (_, _, rows))| {
            // Popular is a duplicate index, omitted in search results.
            if !all && id == 0 {
                return None;
            }
            let matches: Vec<_> = rows
                .iter()
                .filter(|entry| {
                    all || entry.2.to_lowercase().contains(&needle)
                        || entry.3.to_lowercase().contains(&needle)
                })
                .collect();
            (!matches.is_empty()).then_some((id, matches))
        })
        .collect()
}

fn marked(text: &str, query: &str) -> StyledText {
    let label = StyledText::new(text.to_owned());
    if query.trim().is_empty() {
        return label;
    }
    let lower = text.to_ascii_lowercase();
    label.with_highlights(lower.match_indices(query).map(|(i, m)| {
        (
            i..i + m.len(),
            HighlightStyle {
                background_color: Some(rgba(KEY_MARK).into()),
                ..Default::default()
            },
        )
    }))
}

fn caps(keys: &str) -> Vec<String> {
    let mut pieces = vec![keys];
    if keys.contains('+') && !keys.starts_with(['+', '/', '@']) && !keys.starts_with("[[") {
        pieces = keys
            .split('+')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
    }
    pieces
        .into_iter()
        .map(|word| {
            let mut text = word.to_owned();
            if let Some(first) = text.get_mut(..1) {
                first.make_ascii_uppercase()
            }
            text
        })
        .collect()
}

fn key_group(id: usize, rows: Vec<&KeyEntry>, query: &str) -> Div {
    let mut section = column().flex_shrink_0().mb(px(KEY_SECTION_GAP)).child(
        div()
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(DIALOG_FONT * 1.5))
            .line_height(px(DIALOG_FONT * 1.8))
            .mb(px(KEY_TITLE_GAP))
            .child(KEY_SECTIONS[id].1),
    );
    let mut previous = "";
    for KeyEntry(heading, label, _, keys) in rows {
        if previous != *heading {
            section = section.child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(KEY_EMPTY_FONT))
                    .mt(px(KEY_EMPTY_FONT))
                    .mb(px(KEY_TITLE_GAP))
                    .child(*heading),
            );
            previous = heading;
        }
        section = section.child(
            row()
                .h(px(KEY_ROW))
                .flex_shrink_0()
                .border_b_1()
                .border_color(rgba(SIDE_DIVIDER_COLOR))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .mr(px(KEY_END))
                        .child(marked(label, query)),
                )
                .child(
                    row()
                        .gap(px(KEY_GAP))
                        .children(caps(keys).into_iter().map(|cap| {
                            row()
                                .h(px(KEY_H))
                                .px(px(KEY_X))
                                .py(px(KEY_Y))
                                .rounded(px(KEY_R))
                                .font_family("Consolas")
                                .line_height(px(KEY_H - KEY_Y * 2.))
                                .text_size(px(KEY_FONT))
                                .text_color(rgb(MUTED))
                                .bg(rgb(HOVER))
                                .child(marked(&cap, query))
                        })),
                ),
        );
    }
    section
}

#[cfg(test)]
mod tests {
    use super::{KEY_BINDING, SYMBOLS, caps, results, step};
    #[test]
    fn shortcut_search_uses_registry_keys_and_omits_popular() {
        let all = results("");
        assert_eq!(all.iter().map(|(_, v)| v.len()).sum::<usize>(), 100);
        assert_eq!(all.len(), SYMBOLS.len());
        assert_eq!(results("   ").len(), all.len());
        let hits = results("CTRL+B");
        assert!(
            hits.iter()
                .any(|(id, v)| *id == 2 && v.iter().any(|r| r.3 == "ctrl+b"))
        );
        assert!(hits.iter().all(|(id, _)| *id != 0));
        assert_eq!(results("/emoji")[0].1[0].3, "/emoji");
        assert!(results("no_match_42").is_empty());
        assert_eq!(KEY_BINDING, "ctrl+alt+/");
    }

    #[test]
    fn shortcut_caps_keep_command_prefixes() {
        assert_eq!(caps("ctrl+shift+0"), ["Ctrl", "Shift", "0"]);
        assert_eq!(caps("+page"), ["+page"]);
        assert_eq!(caps("/code"), ["/code"]);
        assert_eq!(caps("# + space"), ["#", "Space"]);
        assert_eq!(step(None, true, 4), Some(3));
        assert_eq!(step(Some(3), false, 4), Some(0));
        assert_eq!(step(None, true, 0), None);
    }
}
