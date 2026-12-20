//! Window-local transient notifications. Newest first, with a stationary
//! hover target so incoming items cannot move the close button under a pointer.
use super::*;
use std::time::Duration;

#[derive(Default)]
pub(crate) struct Toaster {
    next: usize,
    entries: Vec<Toast>,
}

#[derive(Default)]
struct Toast {
    id: usize,
    text: SharedString,
    undo: Option<(u64, SharedString, SharedString)>,
    undo_button: ScrollHandle,
    active: bool,
    hovered: bool,
    timer: Option<Task<()>>,
    card: ScrollHandle,
    close: ScrollHandle,
    layer: PopupLayer,
    alpha: Tween,
    offset: Tween,
    bottom: f32,
    repeat: Option<(Tween, bool)>,
    started: bool,
}

impl Toast {
    fn dismiss(&mut self) {
        self.active = false;
        self.timer = None;
        self.hovered = false;
    }
    fn pulse(&mut self, w: &mut Window, cx: &App) -> f32 {
        if cx.reduce_motion() {
            self.repeat = None;
        }
        let Some((motion, falling)) = &mut self.repeat else {
            return 1.;
        };
        let ms = TOAST_REPEAT_MS / 2.;
        let target = if *falling { 1. } else { TOAST_REPEAT_SCALE };
        let value = motion.animate(target, ms, w, cx);
        if value == target {
            if *falling {
                self.repeat = None;
            } else {
                *falling = true;
                motion.animate(1., ms, w, cx);
            }
        }
        value
    }

    fn schedule(&mut self, w: &mut Window, cx: &mut Context<Nori>) {
        if self.hovered || self.timer.is_some() || !self.active {
            return;
        }
        let id = self.id;
        let timer = cx
            .background_executor()
            .timer(Duration::from_millis(TOAST_TIMEOUT as u64));
        self.timer = Some(cx.spawn_in(w, async move |weak, cx| {
            timer.await;
            let _ = weak.update(cx, |s, cx| {
                if let Some(t) = s.toasts.by_id(id)
                    && !t.hovered
                {
                    t.active = false;
                    cx.notify()
                }
            });
        }));
    }
}

impl Toaster {
    fn by_id(&mut self, id: usize) -> Option<&mut Toast> {
        self.entries.iter_mut().find(|t| t.id == id)
    }
    #[cfg(test)]
    fn dismiss(&mut self, text: &str) {
        if let Some(t) = self.entries.iter_mut().find(|t| t.text == text) {
            t.dismiss()
        }
    }
    pub(crate) fn post(&mut self, text: impl Into<SharedString>) {
        self.push(text.into(), None);
    }
    pub(crate) fn replaced(
        &mut self,
        count: usize,
        id: u64,
        query: SharedString,
        replacement: SharedString,
    ) {
        let label = if count == 1 { FIND_ONE } else { FIND_OTHER };
        self.push(
            label.replace("{numMatches}", &count.to_string()).into(),
            Some((id, query, replacement)),
        );
    }
    fn push(&mut self, text: SharedString, undo: Option<(u64, SharedString, SharedString)>) {
        if let Some(t) = self.entries.iter_mut().find(|t| t.text == text) {
            t.timer = None;
            t.active = true;
            t.undo = undo;
            t.repeat = Some((Tween::ease_in_from(1.), false));
            return;
        }
        self.next += 1;
        let position = self.entries.iter().position(|t| t.hovered);
        self.entries.insert(
            0,
            Toast {
                id: self.next,
                text,
                undo,
                active: true,
                ..Default::default()
            },
        );
        if let Some(i) = position {
            self.entries.swap(i, i + 1);
        }
    }

    #[cfg(test)]
    pub(crate) fn undo_position(&self) -> Option<Point<Pixels>> {
        self.entries
            .iter()
            .find(|t| t.active && t.undo.is_some())
            .map(|t| t.undo_button.bounds().center())
    }
    #[cfg(test)]
    pub(crate) fn bounds(&self) -> Vec<(Bounds<Pixels>, Bounds<Pixels>, bool)> {
        self.entries
            .iter()
            .map(|t| (t.card.bounds(), t.close.bounds(), t.hovered))
            .collect()
    }
}

impl Nori {
    pub(super) fn render_toasts(
        &mut self,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let mut stack = Vec::new();
        let latest = self.latest_change().filter(|_| !self.page().locked);
        let mut y = 0.;
        let left = self.panel.reserved + TOAST_MARGIN;
        let height = f32::from(w.viewport_size().height);
        let hovered = self
            .toasts
            .entries
            .iter()
            .find(|t| t.hovered)
            .map(|t| (t.bottom, t.bottom + f32::from(t.card.bounds().size.height)));
        self.toasts.entries.retain_mut(|t| {
            if t.undo
                .as_ref()
                .is_some_and(|(id, _, _)| Some(*id) != latest)
            {
                t.dismiss();
            }
            let h = f32::from(t.card.bounds().size.height).max(TOAST_H);
            if !t.started {
                t.alpha.animate(0., TOAST_MS, w, cx);
                t.offset.animate(-TOAST_OFFSET, TOAST_MS, w, cx);
                t.started = true;
                w.request_animation_frame();
            }
            let mut target = y;
            if t.hovered {
                target = t.bottom;
            } else if let Some((lo, hi)) = hovered
                && y + h > lo
                && y < hi
            {
                target = hi + TOAST_GAP;
            }
            if target + h + TOAST_MARGIN > height {
                t.dismiss();
            }
            if t.active {
                y = target + h + TOAST_GAP;
                t.schedule(w, cx);
            }
            if !t.hovered && t.active {
                t.bottom = t.offset.animate(target, TOAST_MS, w, cx);
            }
            let opacity = t
                .alpha
                .animate(if t.active { 1. } else { 0. }, TOAST_MS, w, cx);
            if !t.active && opacity == 0. {
                return false;
            }
            let pulse = t.pulse(w, cx);
            let id = t.id;
            let close = row()
                .id(("dismiss-toast", id))
                .track_scroll(&t.close)
                .absolute()
                .right(px(TOAST_CLOSE_PAD))
                .top(px(TOAST_CLOSE_PAD))
                .size(px(TOAST_CLOSE))
                .justify_center()
                .cursor_pointer()
                .rounded(px(TOAST_CLOSE_RADIUS))
                .hover(|el| el.bg(gpui::rgb(HOVER)))
                .child(icon("toast-close", SEARCH_XS).text_color(gpui::rgba(TOAST_X)))
                .on_click(cx.listener(move |s, _, _, cx| {
                    if let Some(t) = s.toasts.by_id(id) {
                        t.dismiss();
                        cx.notify()
                    }
                }));
            let card = div()
                .id(("toast", id))
                .relative()
                .track_scroll(&t.card)
                .w(px(TOAST_W))
                .min_h(px(TOAST_H))
                .p(px(TOAST_PAD))
                .pb(px(TOAST_PB))
                .rounded(px(TOAST_RADIUS))
                .border(px(TOAST_BORDER))
                .border_color(gpui::rgb(BORDER))
                .bg(gpui::rgb(POPOVER))
                .text_color(gpui::rgb(TEXT))
                .text_size(px(TOAST_FONT))
                .line_height(px(TOAST_LINE))
                .child(
                    div()
                        .pt(px(TOAST_TEXT_PT))
                        .pb(px(TOAST_TEXT_PB))
                        .pl(px(TOAST_TEXT_START))
                        .pr(px(TOAST_TEXT_END))
                        .child(t.text.clone())
                        .when_some(t.undo.clone(), |el, (change, query, replacement)| {
                            el.flex().items_center().justify_between().child(
                                button(("undo-find", id))
                                    .track_scroll(&t.undo_button)
                                    .text_color(gpui::rgb(TEXT))
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(FIND_UNDO)
                                    .on_click(cx.listener(move |s, _, w, cx| {
                                        if s.latest_change() != Some(change) || s.page().locked {
                                            return;
                                        }
                                        if let Some(toast) = s.toasts.by_id(id) {
                                            toast.dismiss();
                                        }
                                        if s.editor_state.find.open {
                                            s.close_find(w, cx);
                                        }
                                        s.history_step(false, w, cx);
                                        s.focus.focus(w, cx);
                                        s.find_query
                                            .update(cx, |f, cx| f.set(query.to_string(), w, cx));
                                        s.replace_query.update(cx, |f, cx| {
                                            f.set(replacement.to_string(), w, cx)
                                        });
                                        s.open_find(true, w, cx);
                                    })),
                            )
                        }),
                )
                .child(close)
                .when(t.active, |el| {
                    el.occlude()
                        .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
                        .on_hover(cx.listener(move |s, hover: &bool, _, cx| {
                            if let Some(t) = s.toasts.by_id(id)
                                && t.active
                                && t.hovered != *hover
                            {
                                t.hovered = *hover;
                                t.timer = None;
                                cx.notify()
                            }
                        }))
                });
            stack.push(
                div()
                    .absolute()
                    .left(px(left))
                    .bottom(px(TOAST_MARGIN + t.bottom))
                    .child(
                        t.layer
                            .wrap(card, Origin::Toast(pulse), MenuFrame { opacity }),
                    )
                    .into_any_element(),
            );
            true
        });
        stack
    }
}

#[cfg(test)]
mod tests {
    use super::Toaster;
    #[test]
    fn replacement_and_hover_keep_identity() {
        let mut queue = Toaster::default();
        queue.post("first");
        queue.post("second");
        queue.entries[1].hovered = true;
        queue.post("third");
        assert_eq!(
            queue
                .entries
                .iter()
                .map(|t| t.text.as_ref())
                .collect::<Vec<_>>(),
            ["third", "first", "second"]
        );
        let first = queue.entries[1].id;
        queue.post("first");
        assert_eq!(queue.entries.len(), 3);
        assert_eq!(queue.entries[1].id, first);
        assert!(queue.entries[1].repeat.is_some());
        queue.dismiss("first");
        assert!(!queue.entries[1].active);
        assert!(!queue.entries[1].hovered);
    }
}
