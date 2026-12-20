use super::*;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Labels {
    Icons,
    Active,
    All,
}

pub(super) fn label_mode(available: f32, count: usize, hide: bool) -> Labels {
    let gaps = count.saturating_sub(1) as f32;
    let room = available - SIDE_TAB_INSET;
    if hide
        || count == 0
        || room - SIDE_TAB_COMPACT * gaps - SIDE_TAB_FIXED - SIDE_TAB_EXTRA < SIDE_TAB_MIN_LABEL
    {
        Labels::Icons
    } else if (room - SIDE_TAB_GAP * gaps) / count as f32 - SIDE_TAB_FIXED < SIDE_TAB_MIN_LABEL {
        Labels::Active
    } else {
        Labels::All
    }
}

#[derive(Default)]
struct Edge {
    previous: Option<(Point<Pixels>, Instant)>,
    speed: Option<f32>,
    suppressed: bool,
}

impl Edge {
    fn observe(&mut self, pos: Point<Pixels>, now: Instant, width: f32, height: f32) -> bool {
        if let Some((last, time)) = self.previous.replace((pos, now))
            && now.duration_since(time).as_millis() < PEEK_SAMPLE_MS as u128
        {
            self.speed = Some(f32::from(pos.x - last.x).hypot(f32::from(pos.y - last.y)));
        }
        if self.suppressed {
            self.suppressed = pos.x < px(width);
            return false;
        }
        pos.x < px(PEEK_EDGE)
            && pos.y <= px(height - PEEK_EXCLUDE_BOTTOM)
            && self.speed.is_some_and(|v| v < PEEK_MAX_SPEED)
    }
}

pub(crate) struct SidebarState {
    pub expanded: bool,
    pub(super) recent_order: Vec<usize>,
    compact: bool,
    pub width: f32,
    pub reserved: f32,
    pub preview: bool,
    pub customize: bool,
    pub strip: ScrollHandle,
    pub(super) divider_hover: bool,
    pub(super) divider_focus: FocusHandle,
    pub(super) list_rules: [Tween; 2],
    dock: Tween,
    visible: Tween,
    edge: Edge,
    delay: Option<Task<()>>,
    resize: Option<(Pixels, bool)>,
}

impl SidebarState {
    pub(crate) fn new(workspace: &Workspace, cx: &App) -> Self {
        let width = workspace
            .sidebar_width
            .unwrap_or(SIDE_MIN)
            .clamp(SIDE_MIN, SIDE_MAX);
        let expanded = workspace.sidebar_expanded;
        Self {
            width,
            expanded,
            compact: false,
            recent_order: Vec::new(),
            reserved: if expanded { width } else { 0. },
            preview: false,
            customize: false,
            strip: ScrollHandle::new(),
            divider_hover: false,
            divider_focus: cx.focus_handle(),
            list_rules: Default::default(),
            dock: Tween::default(),
            visible: Tween::default(),
            edge: Edge::default(),
            delay: None,
            resize: None,
        }
    }

    pub(crate) fn dismiss(&mut self) {
        self.preview = false;
        self.delay = None;
    }

    pub(super) fn docked(&self) -> bool {
        self.expanded && !self.compact
    }

    pub(super) fn visible_width(&self, w: &Window) -> f32 {
        self.width.min(f32::from(w.viewport_size().width))
    }

    pub(super) fn animate(&mut self, w: &mut Window, cx: &App, min_client: f32) -> Frame {
        // At high zoom keep a whole tab and the window controls reachable.
        // This temporary layout must never overwrite the saved dock setting.
        let compact =
            self.resize.is_none() && f32::from(w.viewport_size().width) < self.width + min_client;
        let changed = compact != self.compact;
        if changed {
            self.dismiss();
            self.compact = compact;
        }
        let expanded = self.docked();
        let ms = if changed || self.resize.is_some() {
            0.
        } else {
            SIDE_MOTION_MS
        };
        let dock = self.dock.animate(f32::from(expanded), ms, w, cx);
        let opacity = self
            .visible
            .animate(f32::from(expanded || self.preview), ms, w, cx);
        self.reserved = dock * self.width;
        Frame {
            opacity,
            x: (1. - opacity) * (SIDE_HIDDEN_INSET - self.visible_width(w)),
            y: (1. - dock) * (TOPBAR_HEIGHT + PEEK_GAP),
            bottom: (1. - dock) * PEEK_BOTTOM,
        }
    }
}

pub(super) struct Frame {
    opacity: f32,
    x: f32,
    y: f32,
    bottom: f32,
}

impl Nori {
    pub(crate) fn toggle_sidebar(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let panel = &mut self.panel;
        if panel.compact {
            panel.preview = !panel.preview;
            panel.delay = None;
            panel.edge.suppressed = !panel.preview;
            cx.notify();
            return;
        }
        panel.expanded = !panel.expanded;
        panel.dismiss();
        panel.resize = None;
        panel.edge = Edge {
            suppressed: !panel.expanded,
            ..Default::default()
        };
        panel.divider_hover = false;
        if panel.divider_focus.is_focused(w) && !panel.expanded {
            self.focus.focus(w, cx);
        }
        self.save(cx);
    }

    pub(super) fn open_sidebar_button(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        button("open-sidebar")
            .w(px(30.))
            .px_0()
            .justify_center()
            .flex_shrink_0()
            .child(icon("panel", SIDE_OPEN_ICON))
            .when(self.popup.is_none() && !cx.has_active_drag(), |el| {
                el.tip(
                    SIDE_LOCK_LABEL,
                    Some("Ctrl+\\"),
                    TipPlacement::Below,
                    TIP_DELAY,
                )
            })
            .on_mouse_move(cx.listener(|s, e: &MouseMoveEvent, _, cx| {
                if !s.panel.docked()
                    && !s.panel.compact
                    && !s.panel.preview
                    && !s.panel.edge.suppressed
                    && s.popup.is_none()
                    && e.pressed_button.is_none()
                    && !cx.has_active_drag()
                {
                    s.panel.delay = None;
                    s.panel.preview = true;
                    cx.notify();
                }
            }))
            .on_click(cx.listener(|s, _, w, cx| s.toggle_sidebar(w, cx)))
    }

    pub(super) fn track_sidebar(
        &mut self,
        e: &MouseMoveEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if let Some((origin, moved)) = self.panel.resize {
            if e.pressed_button == Some(MouseButton::Left) {
                if moved || e.position.x != origin {
                    self.panel.resize = Some((origin, true));
                    self.panel.width = f32::from(e.position.x).clamp(SIDE_MIN, SIDE_MAX);
                    cx.notify();
                }
                return true;
            }
            self.panel.resize = None;
            if moved {
                self.save(cx);
            }
        }
        self.panel.delay = None;
        if self.panel.docked()
            || self.popup.is_some()
            || cx.has_active_drag()
            || e.pressed_button.is_some()
        {
            return false;
        }
        let near = self.panel.edge.observe(
            e.position,
            Instant::now(),
            self.panel.width,
            f32::from(w.viewport_size().height),
        );
        if self.panel.preview {
            if e.position.x > px(self.panel.width + SIDE_RESIZER / 2.) {
                self.panel.dismiss();
                if self.panel.divider_focus.is_focused(w) {
                    self.focus.focus(w, cx);
                }
                cx.notify();
            }
        } else if near {
            let timer = cx
                .background_executor()
                .timer(Duration::from_millis(PEEK_DELAY as u64));
            self.panel.delay = Some(cx.spawn_in(w, async move |weak, cx| {
                timer.await;
                let _ = weak.update(cx, |s, cx| {
                    if !s.panel.docked()
                        && s.panel.resize.is_none()
                        && s.popup.is_none()
                        && !cx.has_active_drag()
                    {
                        s.panel.preview = true;
                        cx.notify();
                    }
                });
            }));
        }
        false
    }

    pub(super) fn sidebar_exit(
        &mut self,
        _: &MouseExitEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.panel.edge = Edge::default();
        self.panel.delay = None;
        if self.panel.preview && self.popup.is_none() && self.panel.resize.is_none() {
            self.panel.dismiss();
            cx.notify();
        }
    }

    pub(super) fn finish_sidebar_drag(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if let Some((_, moved)) = self.panel.resize.take() {
            if moved {
                self.save(cx);
            } else {
                self.toggle_sidebar(w, cx);
            }
        }
    }

    fn divider_key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        if e.keystroke.modifiers != Modifiers::default() {
            return;
        }
        match e.keystroke.key.as_str() {
            "left" | "right" => {
                let delta = if e.keystroke.key == "left" {
                    -SIDE_STEP
                } else {
                    SIDE_STEP
                };
                self.panel.width = (self.panel.width + delta).clamp(SIDE_MIN, SIDE_MAX);
                self.save(cx);
            }
            "enter" => self.toggle_sidebar(w, cx),
            "escape" => {
                self.focus.focus(w, cx);
                cx.notify();
            }
            _ => return,
        }
        w.prevent_default();
        cx.stop_propagation();
    }

    pub(super) fn sidebar_layer(
        &mut self,
        frame: Frame,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        if frame.opacity <= 0. {
            return None;
        }
        let expanded = self.panel.docked();
        let resizing = self.panel.resize.is_some();
        let active = resizing || self.panel.divider_hover || self.panel.divider_focus.is_focused(w);
        let tip = if expanded {
            SIDE_COLLAPSE_HINT
        } else {
            SIDE_PIN_HINT
        };
        let pane = self.sidebar(w, cx);
        Some(
            div()
                .id("sidebar-layer")
                .absolute()
                .left(px(frame.x))
                .top(px(frame.y))
                .bottom(px(frame.bottom))
                .w(px(self.panel.visible_width(w)))
                .opacity(frame.opacity)
                .when(!expanded, |el| {
                    el.rounded_r(px(PEEK_RADIUS))
                        .shadow(popup_shadow())
                        .occlude()
                        .on_mouse_move(cx.listener(|s, e: &MouseMoveEvent, w, cx| {
                            if !s.track_sidebar(e, w, cx) {
                                s.drag_scroll(e, cx);
                            }
                        }))
                        .on_mouse_up(
                            MouseButton::Left,
                            cx.listener(|s, _, w, cx| {
                                s.finish_sidebar_drag(w, cx);
                                s.dragging = None;
                            }),
                        )
                        .on_mouse_exit(cx.listener(Self::sidebar_exit))
                })
                .child(pane)
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .right_0()
                        .w(px(if active { SIDE_BORDER_HOVER } else { 1. }))
                        .when(active, |el| el.bg(rgba(SIDE_DIVIDER_COLOR)))
                        .when(expanded && !active, |el| el.bg(rgb(BORDER))),
                )
                .child(
                    div()
                        .id("sidebar-divider")
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .right(px(-SIDE_RESIZER / 2.))
                        .w(px(SIDE_RESIZER))
                        .cursor(CursorStyle::ResizeLeftRight)
                        .track_focus(&self.panel.divider_focus)
                        .tab_stop(true)
                        .on_key_down(cx.listener(Self::divider_key))
                        .on_hover(cx.listener(|s, over: &bool, _, cx| {
                            s.panel.divider_hover = *over;
                            cx.notify();
                        }))
                        .when(
                            !resizing && self.popup.is_none() && !cx.has_active_drag(),
                            |el| el.tip(tip, Some(SIDE_DRAG_HINT), TipPlacement::Divider, 0.),
                        )
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|s, e: &MouseDownEvent, w, cx| {
                                s.panel.resize = Some((e.position.x, false));
                                s.panel.divider_focus.focus(w, cx);
                                cx.stop_propagation();
                                cx.notify();
                            }),
                        ),
                ),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{Edge, Instant, Labels, label_mode, point, px};
    #[test]
    fn responsive_labels() {
        assert_eq!(label_mode(165., 3, false), Labels::Icons);
        assert_eq!(label_mode(166., 3, false), Labels::Active);
        assert_eq!(label_mode(279., 3, false), Labels::Active);
        assert_eq!(label_mode(280., 3, false), Labels::All);
        assert_eq!(label_mode(580., 3, true), Labels::Icons);
    }
    #[test]
    fn edge_requires_slow_motion_and_skips_the_lower_corner() {
        let now = Instant::now();
        let mut edge = Edge::default();
        let mut check = |x, y| edge.observe(point(px(x), px(y)), now, 270., 800.);
        assert!(!check(50., 311.));
        assert!(!check(4., 311.));
        assert!(check(3., 311.));
        assert!(!check(2., 776.));
        assert!(!check(3., 776.));
        assert!(!check(24., 312.));
        assert!(!check(24., 313.));
        edge.suppressed = true;
        assert!(!edge.observe(point(px(1.), px(311.)), now, 270., 800.));
        assert!(edge.suppressed);
        assert!(!edge.observe(point(px(270.), px(311.)), now, 270., 800.));
        assert!(!edge.suppressed);
    }
}
