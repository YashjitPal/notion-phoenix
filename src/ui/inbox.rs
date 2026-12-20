//! Secondary sidebar opened by the Inbox control in the tabbed sidebar.
//! Preferences belong to the workspace. Focus, animation and drag state
//! belong to the window. No notification counts are invented for local pages.
use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct InboxPreferences {
    pub pinned: bool,
    pub width: f32,
    pub filter: usize,
    pub restored: bool,
}
impl Default for InboxPreferences {
    fn default() -> Self {
        Self {
            pinned: false,
            width: INBOX_WIDTH,
            filter: 0,
            restored: false,
        }
    }
}
impl InboxPreferences {
    fn width(&self) -> f32 {
        self.width.clamp(INBOX_MIN, INBOX_MAX)
    }
    fn filter(&self) -> usize {
        if self.filter < INBOX_VIEWS.len() {
            self.filter
        } else {
            0
        }
    }
}
pub(crate) struct Inbox {
    pub open: bool,
    pub trigger: ScrollHandle,
    pub surface: ScrollHandle,
    pub buttons: [ScrollHandle; 3],
    pub menu: ScrollHandle,
    pub divider: ScrollHandle,
    pub choice: Option<usize>,
    divider_focus: FocusHandle,
    previous: Option<FocusHandle>,
    slide: Tween,
    edge: Tween,
    hover: bool,
    resize: Option<(Pixels, bool)>,
}
impl Inbox {
    pub(crate) fn new(workspace: &Workspace, cx: &App) -> Self {
        Self {
            open: workspace.inbox.pinned && workspace.inbox.restored,
            trigger: Default::default(),
            surface: Default::default(),
            buttons: Default::default(),
            menu: Default::default(),
            divider: Default::default(),
            choice: None,
            divider_focus: cx.focus_handle(),
            previous: None,
            slide: Default::default(),
            edge: Default::default(),
            hover: false,
            resize: None,
        }
    }
}

impl Nori {
    fn inbox_width(&self) -> f32 {
        self.workspace.inbox.width()
    }
    fn inbox_fits(&self, w: &Window) -> bool {
        f32::from(w.viewport_size().width) - self.panel.reserved
            >= self.inbox_width() + 2. * gutter::GUTTER + TREE_HEIGHT
    }

    pub(super) fn inbox_space(&self, w: &Window) -> f32 {
        if self.inbox.open && self.workspace.inbox.pinned && self.inbox_fits(w) {
            self.inbox_width()
        } else {
            0.
        }
    }
    pub(super) fn document_width(&self, w: &Window) -> f32 {
        (f32::from(w.viewport_size().width) - self.panel.reserved - self.inbox_space(w)).max(0.)
    }

    pub(super) fn inbox_button(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        button("inbox")
            .size(px(INBOX_BUTTON))
            .px_0()
            .rounded(px(INBOX_RADIUS))
            .justify_center()
            .when(self.inbox.open, |el| el.bg(rgb(HOVER)))
            .child(icon("inbox", INBOX_ICON).text_color(rgb(LABEL)))
            .tracked_tip(
                self.inbox.trigger.clone(),
                INBOX_VIEWS[0].0,
                Some(INBOX_KEY),
                TipPlacement::Below,
                TIP_DELAY,
            )
            .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
            .on_click(cx.listener(|s, _, w, cx| s.toggle_inbox(w, cx)))
    }

    fn toggle_inbox(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.inbox.open {
            self.close_inbox(w, cx);
            return;
        }
        self.inbox.previous = w.focused(cx);
        self.panel.dismiss();
        self.popup = None;
        self.editor_state.bar.hide();
        self.inbox.open = true;
        if !self.workspace.inbox.pinned {
            self.focus.focus(w, cx);
        }
        self.workspace.inbox.restored = self.workspace.inbox.pinned;
        self.save(cx);
    }
    fn close_inbox(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.inbox.open = false;
        self.inbox.resize = None;
        self.inbox.hover = false;
        self.workspace.inbox.restored = false;
        if self.popup == Some(Popup::InboxFilter) {
            self.popup = None;
        }
        let old = self.inbox.previous.take();
        if self.focus.is_focused(w) || self.inbox.divider_focus.is_focused(w) {
            old.unwrap_or_else(|| self.focus.clone()).focus(w, cx);
        }
        self.save(cx)
    }
    fn inbox_action(&mut self, index: usize, w: &mut Window, cx: &mut Context<Self>) {
        if !self.inbox.open {
            return;
        }
        match index {
            0 => {
                let prefs = &mut self.workspace.inbox;
                prefs.pinned = !prefs.pinned;
                prefs.restored = prefs.pinned;
                if prefs.pinned {
                    if let Some(old) = self.inbox.previous.take() {
                        old.focus(w, cx);
                    }
                } else {
                    if !self.focus.is_focused(w) {
                        self.inbox.previous = w.focused(cx);
                    }
                    self.focus.focus(w, cx);
                }
                self.save(cx)
            }
            1 => self.close_inbox(w, cx),
            _ => {
                if self.popup == Some(Popup::InboxFilter) {
                    self.dismiss_inbox_filter(w, cx);
                    return;
                }
                self.inbox.choice = None;
                if self.workspace.inbox.pinned && !self.focus.is_focused(w) {
                    self.inbox.previous = w.focused(cx);
                }
                self.show(Popup::InboxFilter, w, cx);
            }
        }
    }
    fn dismiss_inbox_filter(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.popup = None;
        self.inbox.choice = None;
        if self.workspace.inbox.pinned
            && let Some(old) = self.inbox.previous.take()
        {
            old.focus(w, cx);
        }
        cx.notify();
    }
    fn select_inbox_filter(&mut self, i: usize, w: &mut Window, cx: &mut Context<Self>) {
        self.workspace.inbox.filter = i;
        self.dismiss_inbox_filter(w, cx);
        self.save(cx);
    }

    pub(crate) fn inbox_key(
        &mut self,
        e: &KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.presentation.is_some() || !matches!(self.popup, None | Some(Popup::InboxFilter)) {
            return false;
        }
        let key = e.keystroke.key.as_str();
        let mods = e.keystroke.modifiers;
        if mods.control && mods.alt && !mods.shift && key == "u" {
            self.toggle_inbox(w, cx);
            return true;
        }
        if !self.inbox.open {
            return false;
        }
        if self.popup == Some(Popup::InboxFilter) {
            let n = INBOX_VIEWS.len();
            match key {
                "escape" => self.dismiss_inbox_filter(w, cx),
                "up" => {
                    self.inbox.choice = Some(self.inbox.choice.map_or(n - 1, |i| (i + n - 1) % n))
                }
                "down" => self.inbox.choice = Some(self.inbox.choice.map_or(0, |i| (i + 1) % n)),
                "enter" => {
                    if let Some(i) = self.inbox.choice {
                        self.select_inbox_filter(i, w, cx);
                    }
                }
                _ => return false,
            }
            cx.notify();
            return true;
        }
        if key == "escape" && !self.workspace.inbox.pinned {
            self.close_inbox(w, cx);
            return true;
        }
        false
    }

    // An inward drag crosses the pane and an outward drag crosses the
    // backdrop. Both occlude the root mouse handlers, so keep the active
    // separator above both surfaces until the pointer is released.
    pub(super) fn inbox_drag_layer(&self, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        self.inbox.resize?;
        Some(
            div()
                .id("inbox-resizing")
                .absolute()
                .inset_0()
                .occlude()
                .cursor(CursorStyle::ResizeLeftRight)
                .on_mouse_move(cx.listener(|s, e: &MouseMoveEvent, _, cx| {
                    s.track_inbox_resize(e, cx);
                    cx.stop_propagation();
                }))
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(|s, _, w, cx| {
                        s.finish_inbox_resize(w, cx);
                        cx.stop_propagation();
                    }),
                )
                .on_mouse_up_out(
                    MouseButton::Left,
                    cx.listener(|s, _, w, cx| {
                        s.finish_inbox_resize(w, cx);
                    }),
                ),
        )
    }
    pub(super) fn track_inbox_resize(
        &mut self,
        e: &MouseMoveEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some((origin, moved)) = self.inbox.resize else {
            return false;
        };
        if e.pressed_button != Some(MouseButton::Left) {
            self.inbox.resize = None;
            if moved {
                self.save(cx);
            }
        } else if moved || e.position.x != origin {
            self.inbox.resize = Some((origin, true));
            self.workspace.inbox.width =
                (f32::from(e.position.x) - self.panel.reserved).clamp(INBOX_MIN, INBOX_MAX);
            cx.notify();
        }
        true
    }
    pub(super) fn finish_inbox_resize(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if let Some((_, moved)) = self.inbox.resize.take() {
            if moved {
                self.save(cx)
            } else {
                self.close_inbox(w, cx)
            }
        }
    }
    fn inbox_divider_key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        if e.keystroke.modifiers != Modifiers::default() {
            return;
        }
        match e.keystroke.key.as_str() {
            "left" | "right" => {
                let step = if e.keystroke.key == "left" {
                    -SIDE_STEP
                } else {
                    SIDE_STEP
                };
                self.workspace.inbox.width =
                    (self.inbox_width() + step).clamp(INBOX_MIN, INBOX_MAX);
                self.save(cx);
            }
            "enter" => self.close_inbox(w, cx),
            "escape" if self.workspace.inbox.pinned => {
                self.focus.focus(w, cx);
                cx.notify();
            }
            _ => return,
        }
        w.prevent_default();
        cx.stop_propagation();
    }

    fn inbox_header(&self, cx: &mut Context<Self>) -> Div {
        let active = self.workspace.inbox.filter();
        let pin = if self.workspace.inbox.pinned {
            ("notify-unpin", INBOX_UNPIN)
        } else {
            ("notify-pin", INBOX_PIN)
        };
        let controls = [
            pin,
            ("notify-close", INBOX_CLOSE),
            ("notify-filter", INBOX_FILTER),
        ];
        row()
            .flex_shrink_0()
            .pt(px(INBOX_TOP))
            .pb(px(INBOX_BOTTOM))
            .pl(px(INBOX_LEFT))
            .pr(px(INBOX_RIGHT))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .px(px(INBOX_TITLE_PAD))
                    .truncate()
                    .font_weight(FontWeight::MEDIUM)
                    .text_size(px(INBOX_FONT))
                    .child(INBOX_VIEWS[active].0),
            )
            .child(row().gap(px(INBOX_GAP)).flex_shrink_0().children(
                controls.into_iter().enumerate().map(|(i, (glyph, label))| {
                    let color = if i == 2 && active != 0 {
                        MENU_SELECTED_ICON
                    } else {
                        LABEL
                    };
                    let handle = self.inbox.buttons[i].clone();
                    button(("inbox-action", i))
                        .size(px(INBOX_BUTTON))
                        .px_0()
                        .rounded(px(INBOX_RADIUS))
                        .justify_center()
                        .when(i == 2 && self.popup == Some(Popup::InboxFilter), |el| {
                            el.bg(rgb(HOVER))
                        })
                        .child(icon(glyph, INBOX_ICON).text_color(rgb(color)))
                        .when(self.popup.is_none() && self.inbox.resize.is_none(), |el| {
                            el.tracked_tip(handle.clone(), label, None, TipPlacement::Below, 0.)
                        })
                        .when(self.popup.is_some() || self.inbox.resize.is_some(), |el| {
                            el.track_scroll(&handle)
                        })
                        .on_click(cx.listener(move |s, _, w, cx| s.inbox_action(i, w, cx)))
                }),
            ))
    }

    fn inbox_body(&self) -> Div {
        let active = self.workspace.inbox.filter();
        let (_, _, title, _, glyph) = INBOX_VIEWS[active];
        column()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .px(px(INBOX_BODY_PAD))
            .child(
                column()
                    .flex_1()
                    .min_h(px(INBOX_EMPTY_MIN))
                    .items_center()
                    .justify_center()
                    .px(px(INBOX_EMPTY_PAD))
                    .text_center()
                    .text_size(px(INBOX_BODY_FONT))
                    .line_height(px(INBOX_BODY_LINE))
                    .text_color(rgb(LABEL))
                    .child(
                        div()
                            .pb(px(INBOX_ICON_PAD))
                            .child(icon(glyph, INBOX_EMPTY_ICON).text_color(rgb(MUTED))),
                    )
                    .child(div().w_full().max_w(px(INBOX_COPY_MAX)).child(title))
                    .when(active == INBOX_VIEWS.len() - 1, |el| {
                        el.child(
                            div()
                                .w_full()
                                .max_w(px(INBOX_COPY_MAX))
                                .mt(px(INBOX_MSG_TOP))
                                .mb(px(INBOX_MSG_BOTTOM))
                                .child(INBOX_ACTIVITY),
                        )
                    }),
            )
    }

    pub(super) fn inbox_layer(
        &mut self,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        let open = self.inbox.open;
        let amount = self.inbox.slide.animate(f32::from(open), INBOX_MS, w, cx);
        if amount <= 0. {
            return None;
        }
        let peek = !self.workspace.inbox.pinned || !self.inbox_fits(w);
        let width = self
            .inbox_width()
            .min((f32::from(w.viewport_size().width) - self.panel.reserved).max(0.));
        let drag = self.inbox.resize.is_some();
        let active = drag || self.inbox.hover || self.inbox.divider_focus.is_focused(w);
        let edge = self
            .inbox
            .edge
            .animate(f32::from(active), INBOX_EDGE_MS, w, cx);
        let panel = column()
            .id("inbox-pane")
            .absolute()
            .top_0()
            .bottom_0()
            .left(px((amount - 1.) * width))
            .w(px(width))
            .bg(rgb(CANVAS))
            .occlude()
            .track_scroll(&self.inbox.surface)
            .opacity(INBOX_ALPHA + (1. - INBOX_ALPHA) * amount)
            .when(peek, |el| {
                el.shadow(shadow_layers(if crate::theme::is_light() {
                    LIGHT_INBOX_SHADOWS
                } else {
                    INBOX_SHADOWS
                }))
            })
            .child(self.inbox_header(cx))
            .child(self.inbox_body())
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .right_0()
                    .w(px(INBOX_EDGE + (INBOX_EDGE_ACTIVE - INBOX_EDGE) * edge))
                    .bg(rgb(BORDER))
                    .child(div().size_full().opacity(edge).bg(rgba(SIDE_DIVIDER_COLOR))),
            )
            .when(open, |el| {
                el.child(
                    div()
                        .id("inbox-divider")
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .right(px(-SIDE_RESIZER / 2.))
                        .w(px(SIDE_RESIZER))
                        .track_focus(&self.inbox.divider_focus)
                        .tab_stop(true)
                        .cursor(CursorStyle::ResizeLeftRight)
                        .on_key_down(cx.listener(Self::inbox_divider_key))
                        .when(!drag && self.popup.is_none(), |el| {
                            el.tracked_tip(
                                self.inbox.divider.clone(),
                                INBOX_RESIZE_CLOSE,
                                Some(SIDE_DRAG_HINT),
                                TipPlacement::Divider,
                                0.,
                            )
                        })
                        .when(drag || self.popup.is_some(), |el| {
                            el.track_scroll(&self.inbox.divider)
                        })
                        .on_hover(cx.listener(|s, hover: &bool, _, cx| {
                            s.inbox.hover = *hover;
                            cx.notify();
                        }))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|s, e: &MouseDownEvent, w, cx| {
                                s.inbox.resize = Some((e.position.x, false));
                                s.inbox.divider_focus.focus(w, cx);
                                cx.stop_propagation();
                                cx.notify();
                            }),
                        ),
                )
            });
        Some(
            div()
                .id("inbox-layer")
                .absolute()
                .top(px(tab_height(w)))
                .bottom_0()
                .left(px(self.panel.reserved))
                .right_0()
                .overflow_hidden()
                .when(open && peek, |el| {
                    el.child(
                        div()
                            .id("dismiss-inbox")
                            .absolute()
                            .inset_0()
                            .occlude()
                            .on_click(cx.listener(|s, _, w, cx| {
                                cx.stop_propagation();
                                s.close_inbox(w, cx)
                            })),
                    )
                })
                .child(panel),
        )
    }

    pub(super) fn inbox_filter(
        &mut self,
        frame: MenuFrame,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let origin = self.inbox.buttons[2].bounds();
        let active = self.workspace.inbox.filter();
        let panel = MenuFrame::OPAQUE
            .panel()
            .id("inbox-filter")
            .occlude()
            .w(px(INBOX_MENU_WIDTH))
            .track_scroll(&self.inbox.menu)
            .child(
                div()
                    .px(px(INBOX_MENU_INSET - MENU_PAD))
                    .pt(px(INBOX_MENU_TOP - MENU_PAD))
                    .pb(px(CAPTION_BOTTOM))
                    .text_size(px(CAPTION_FONT))
                    .text_color(rgb(LABEL))
                    .font_weight(FontWeight::MEDIUM)
                    .child(INBOX_FILTER_HEADER),
            )
            .children(
                INBOX_VIEWS
                    .iter()
                    .enumerate()
                    .map(|(i, &(_, name, _, glyph, _))| {
                        frame
                            .item(("inbox-view", i))
                            .when(self.inbox.choice == Some(i), |el| el.bg(rgb(HOVER)))
                            .child(icon(glyph, INBOX_ICON))
                            .child(name)
                            .when(i == active, |el| {
                                el.child(div().flex_1()).child(icon("check", 16.))
                            })
                            .on_mouse_move(cx.listener(move |s, _, _, cx| {
                                if s.inbox.choice != Some(i) {
                                    s.inbox.choice = Some(i);
                                    cx.notify();
                                }
                            }))
                            .on_click(cx.listener(move |s, _, w, cx| {
                                cx.stop_propagation();
                                s.select_inbox_filter(i, w, cx)
                            }))
                    }),
            );
        div()
            .absolute()
            .inset_0()
            .id("inbox-menu-layer")
            .child(
                div()
                    .id("dismiss-inbox-menu")
                    .absolute()
                    .inset_0()
                    .occlude()
                    .on_click(cx.listener(|s, _, w, cx| {
                        cx.stop_propagation();
                        s.dismiss_inbox_filter(w, cx);
                    })),
            )
            .child(
                anchored()
                    .attach(origin, Anchor::BottomLeft)
                    .anchor(Anchor::TopLeft)
                    .offset(point(px(0.), px(INBOX_MENU_GAP)))
                    .snap_to_window_with_margin(px(MENU_PAD))
                    .child(self.popup_layers[0].wrap(panel, Origin::TopLeft, frame)),
            )
    }
}
