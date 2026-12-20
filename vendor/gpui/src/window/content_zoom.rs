use super::*;
use crate::ScrollDelta;

impl Window {
    /// Platform-independent pixels per content pixel.
    pub fn content_zoom(&self) -> f32 {
        self.content_zoom
    }

    /// Relayout at a different content scale without changing the OS window or DPI.
    pub fn set_content_zoom(&mut self, factor: f32) {
        if !factor.is_finite() || factor <= 0. || factor == self.content_zoom {
            return;
        }
        self.mouse_position = self.mouse_position * (self.content_zoom / factor);
        self.content_zoom = factor;
        self.sync_content_scale();
        self.invalidate_character_coordinates();
        self.refresh();
    }

    pub(super) fn sync_content_scale(&mut self) {
        let scale = self.platform_window.scale_factor() * self.content_zoom;
        if self.scale_factor != scale {
            self.scale_factor = scale;
            if let Some(layout) = self.layout_engine.as_mut() {
                layout.clear_layout_cache();
            }
        }
        self.viewport_size = self.platform_window.content_size().map(|v| v * self.content_zoom.recip());
    }

    /// Normalize platform input once. Internally synthesized events already use layout coordinates.
    pub fn dispatch_platform_input(
        &mut self,
        mut event: PlatformInput,
        cx: &mut App,
    ) -> DispatchEventResult {
        if self.content_zoom != 1. {
            let inv = self.content_zoom.recip();
            match &mut event {
                PlatformInput::MouseMove(e) => e.position *= inv,
                PlatformInput::MouseDown(e) => e.position *= inv,
                PlatformInput::MouseUp(e) => e.position *= inv,
                PlatformInput::MousePressure(e) => e.position *= inv,
                PlatformInput::MouseExited(e) => e.position *= inv,
                PlatformInput::Pinch(e) => e.position *= inv,
                PlatformInput::Scroll(e) => {
                    e.position *= inv;
                    if let ScrollDelta::Pixels(delta) = &mut e.delta {
                        *delta *= inv;
                    }
                }
                PlatformInput::Touch(e) => {
                    e.position *= inv;
                    if let Some(p) = &mut e.predicted_position {
                        *p *= inv;
                    }
                }
                PlatformInput::LongPress(e) => {
                    e.position *= inv;
                    e.start_position *= inv;
                }
                PlatformInput::TouchDrag(e) => {
                    e.position *= inv;
                    e.start_position *= inv;
                }
                PlatformInput::BackGesture(e) => e.start_position *= inv,
                PlatformInput::FileDrop(
                    FileDropEvent::Entered { position, .. }
                    | FileDropEvent::Pending { position }
                    | FileDropEvent::Submit { position },
                ) => *position *= inv,
                PlatformInput::FileDrop(FileDropEvent::Exited | FileDropEvent::Ended)
                | PlatformInput::KeyDown(_)
                | PlatformInput::KeyUp(_)
                | PlatformInput::ModifiersChanged(_) => {}
            }
        }
        self.dispatch_event(event, cx)
    }
}
