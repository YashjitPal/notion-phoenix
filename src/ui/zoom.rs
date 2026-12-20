//! Desktop zoom applies to the tab strip and client together.
use super::*;
use serde::{Deserialize, Serialize};

/// Signed steps from actual size. Keeping steps integral avoids drift across resets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct Zoom(i16);

impl Zoom {
    fn ticks(self) -> i32 {
        let tick = |factor: f32| (factor / ZOOM_STEP).round() as i32;
        (tick(ZOOM_RESET) + i32::from(self.0)).clamp(tick(ZOOM_MIN), tick(ZOOM_MAX))
    }

    pub(crate) fn factor(self) -> f32 {
        self.ticks() as f32 / ZOOM_STEP.recip()
    }

    pub(crate) fn step(self, direction: i32) -> Self {
        let reset = (ZOOM_RESET / ZOOM_STEP).round() as i32;
        let next = Self((self.ticks() + direction - reset) as i16);
        Self((next.ticks() - reset) as i16)
    }

    pub(super) fn caption_width(self) -> f32 {
        let index = self.ticks() - (ZOOM_MIN / ZOOM_STEP).round() as i32;
        // Native controls keep their platform width beyond the desktop table.
        ZOOM_CAPTIONS
            .get(index as usize)
            .copied()
            .unwrap_or_else(|| TAB_CAPTION_WIDTH / self.factor())
    }
}

impl Nori {
    pub(crate) fn sync_zoom(&mut self, w: &mut Window) {
        let factor = self.workspace.preferences.zoom.factor();
        if w.content_zoom() != factor {
            w.set_content_zoom(factor);
            self.hover = Default::default();
            // A visible layer repaints in the new coordinate space. Its existing
            // tween must continue, or every wheel tick restarts the entrance.
            // PopupLayer::finish discards old dismissal frames when DPI changes.
        }
    }

    pub(crate) fn zoom_action(&mut self, command: &str, w: &mut Window, cx: &mut Context<Self>) {
        let zoom = &mut self.workspace.preferences.zoom;
        let next = match command {
            "zoomIn" => zoom.step(1),
            "zoomOut" => zoom.step(-1),
            "actualSize" => Zoom::default(),
            _ => return,
        };
        if *zoom != next {
            *zoom = next;
            self.sync_zoom(w);
            self.save(cx);
            cx.notify();
        }
    }

    pub(super) fn capture_desktop_key(
        &mut self,
        e: &KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.dismiss_token(cx);
        let modifiers = e.keystroke.modifiers;
        if modifiers.control && !modifiers.alt && !modifiers.platform {
            let command = match e.keystroke.key.as_str() {
                "+" | "=" => "zoomIn",
                "-" if !modifiers.shift => "zoomOut",
                "0" if !modifiers.shift => "actualSize",
                _ => return,
            };
            w.prevent_default();
            cx.stop_propagation();
            self.zoom_action(command, w, cx);
        }
    }

    pub(super) fn zoom_wheel(cx: &mut Context<Self>) -> impl IntoElement {
        let root = cx.weak_entity();
        canvas(
            |_, _, _| (),
            move |_, _, w, _| {
                w.on_mouse_event(move |event: &ScrollEvent, phase, w, cx| {
                    if phase != DispatchPhase::Capture
                        || !event.modifiers.control
                        || event.modifiers.alt
                    {
                        return;
                    }
                    let y = match event.delta {
                        ScrollDelta::Pixels(delta) => f32::from(delta.y),
                        ScrollDelta::Lines(delta) => delta.y,
                    };
                    if y == 0. {
                        return;
                    }
                    let command = if y > 0. { "zoomIn" } else { "zoomOut" };
                    w.prevent_default();
                    cx.stop_propagation();
                    let _ = root.update(cx, |s, cx| s.zoom_action(command, w, cx));
                });
            },
        )
        .absolute()
        .inset_0()
    }
}

#[cfg(test)]
mod tests {
    use super::{Preferences, TAB_CAPTION_WIDTH, Zoom};

    #[test]
    fn zoom_stays_on_desktop_steps_and_recovers_from_old_settings() {
        let prefs: Preferences = serde_json::from_str("{}").unwrap();
        let mut zoom = prefs.zoom;
        assert_eq!(zoom.factor(), 1.);
        assert_eq!(zoom.caption_width(), TAB_CAPTION_WIDTH);
        for _ in 0..100 {
            zoom = zoom.step(-1);
        }
        assert_eq!(zoom.factor(), 0.5);
        for tick in 5..=49 {
            assert_eq!(zoom.factor(), tick as f32 / 10.);
            assert!((zoom.caption_width() * zoom.factor() - TAB_CAPTION_WIDTH).abs() <= 1.5);
            zoom = zoom.step(1);
        }
        assert_eq!(zoom.factor(), 4.9);
        assert_eq!(Zoom(i16::MAX).step(-1).factor(), 4.8);
        assert_eq!(Zoom(i16::MIN).step(1).factor(), 0.6);
    }
}
