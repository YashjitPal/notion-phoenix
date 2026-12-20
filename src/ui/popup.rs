//! Compose the popup in device space around the edge facing its trigger.
//! Layout stays at the final size. Text is shaped once at its regular size.
//! On dismissal we retain only draw commands, never the old event handlers.
use super::*;
use std::{cell::RefCell, rc::Rc};

#[derive(Clone, Copy)]
pub(super) enum Origin {
    TopRight,
    TopCenter,
    TopLeft,
    BottomLeft,
    Vertical(Pixels),
    BottomRight,
    Beside(Point<Pixels>),
    Fade,
    Find,
    Dialog,
    Formatting,
    Toast(f32),
}
impl Origin {
    fn initial_scale(self) -> f32 {
        match self {
            Self::Fade | Self::Find => 1.,
            Self::Dialog => DIALOG_SCALE,
            Self::Formatting => FORMAT_SCALE,
            Self::Toast(_) => TOAST_SCALE,
            _ => POPUP_SCALE,
        }
    }

    fn point(self, bounds: Bounds<Pixels>) -> Point<Pixels> {
        match self {
            Self::TopLeft | Self::Fade | Self::Find => bounds.origin,
            Self::Dialog | Self::Formatting | Self::Toast(_) => bounds.center(),
            Self::BottomLeft => bounds.bottom_left(),
            Self::Vertical(y) => {
                if y < bounds.center().y {
                    bounds.top_center()
                } else {
                    bounds.bottom_center()
                }
            }
            Self::BottomRight => bounds.bottom_right(),
            Self::TopRight => bounds.top_right(),
            Self::TopCenter => bounds.top_center(),
            Self::Beside(trigger) => point(
                if trigger.x > bounds.center().x {
                    bounds.right()
                } else {
                    bounds.left()
                },
                bounds.center().y,
            ),
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Pose {
    pivot: Point<Pixels>,
    zoom: f32,
    shift: Pixels,
    alpha: f32,
}

impl Pose {
    fn new(pivot: Point<Pixels>, scale: f32, alpha: f32) -> Self {
        Self {
            pivot,
            shift: px(0.),
            zoom: scale + (1. - scale) * alpha,
            alpha,
        }
    }

    fn target(self, bounds: &mut Bounds<Pixels>) {
        bounds.origin = self.pivot + (bounds.origin - self.pivot) * self.zoom;
        bounds.origin.y += self.shift;
        bounds.size *= self.zoom;
    }

    fn draw(self, group: &PaintGroup, w: &mut Window) {
        if self.alpha <= 0. {
            return;
        }
        let scale = self.zoom;
        let mut offset = self.pivot.scale(w.scale_factor()) * (1. - scale);
        offset.y += self.shift.scale(w.scale_factor());
        let matrix = TransformationMatrix::unit()
            .translate(offset)
            .scale(size(scale, scale));
        let map = |b: &mut Bounds<ScaledPixels>| {
            b.origin = b.origin * scale + offset;
            b.size *= scale;
        };
        group.replay(w, |primitive| {
            match primitive {
                Primitive::Quad(q) => {
                    map(&mut q.bounds);
                    map(&mut q.content_mask.bounds);
                    q.border_widths *= scale;
                    q.corner_radii *= scale;
                    q.background = q.background.opacity(self.alpha);
                    q.border_color = q.border_color.opacity(self.alpha);
                }
                Primitive::Shadow(s) => {
                    map(&mut s.bounds);
                    map(&mut s.shape_bounds);
                    map(&mut s.content_mask.bounds);
                    s.corner_radii *= scale;
                    s.shape_corner_radii *= scale;
                    s.blur_radius *= scale;
                    s.color = s.color.opacity(self.alpha);
                }
                Primitive::Underline(u) => {
                    map(&mut u.bounds);
                    map(&mut u.content_mask.bounds);
                    u.thickness *= scale;
                    u.color = u.color.opacity(self.alpha);
                }
                Primitive::MonochromeSprite(s) => {
                    s.transformation = matrix.compose(s.transformation);
                    map(&mut s.content_mask.bounds);
                    s.color = s.color.opacity(self.alpha);
                }
                Primitive::SubpixelSprite(s) => {
                    s.transformation = matrix.compose(s.transformation);
                    map(&mut s.content_mask.bounds);
                    s.color = s.color.opacity(self.alpha);
                }
                Primitive::PolychromeSprite(s) => {
                    map(&mut s.bounds);
                    map(&mut s.content_mask.bounds);
                    s.corner_radii *= scale;
                    s.opacity *= self.alpha;
                }
                // These menus contain GPUI text, quads and atlas sprites.
                Primitive::NativeView(_) | Primitive::Surface(_) | Primitive::Path(_) => {}
            }
        });
    }
}

#[derive(Default)]
struct Recorded {
    group: PaintGroup,
    exit_shift: Pixels,
    pivot: Point<Pixels>,
    scale: f32,
    dpi: f32,
    viewport: Size<Pixels>,
}

pub(crate) struct PopupLayer<K = Popup> {
    recorded: Rc<RefCell<Recorded>>,
    motion: Option<(K, Tween)>,
    duration: f32,
    visible: bool,
}

impl<K> Default for PopupLayer<K> {
    fn default() -> Self {
        Self {
            recorded: Default::default(),
            motion: None,
            duration: FADE_MS,
            visible: false,
        }
    }
}
impl<K: Copy + PartialEq> PopupLayer<K> {
    pub(crate) fn key(&self) -> Option<K> {
        self.motion.as_ref().map(|(key, _)| *key)
    }

    pub(super) fn frame(&mut self, key: K, w: &mut Window, cx: &App) -> MenuFrame {
        self.frame_for(key, FADE_MS, w, cx)
    }
    pub(super) fn frame_for(
        &mut self,
        key: K,
        duration: f32,
        w: &mut Window,
        cx: &App,
    ) -> MenuFrame {
        self.visible = true;
        self.duration = duration;
        if self.key() != Some(key) {
            let mut tween = Tween::default();
            tween.animate(0., self.duration, w, cx);
            self.motion = Some((key, tween));
        }
        let opacity = self
            .motion
            .as_mut()
            .unwrap()
            .1
            .animate(1., self.duration, w, cx);
        MenuFrame { opacity }
    }

    pub(super) fn wrap(
        &self,
        child: impl IntoElement,
        origin: Origin,
        frame: MenuFrame,
    ) -> AnimatedPanel {
        AnimatedPanel {
            child: child.into_any_element(),
            origin,
            alpha: frame.opacity,
            recorded: self.recorded.clone(),
        }
    }

    // One call per level after composing the current overlay. Closing a child
    // keeps its parent interactive. Reopening a layer reverses the same tween.
    pub(super) fn finish(&mut self, w: &mut Window, cx: &App) -> Option<AnyElement> {
        if std::mem::take(&mut self.visible) {
            return None;
        }
        let (_, motion) = self.motion.as_mut()?;
        let alpha = motion.animate(0., self.duration, w, cx);
        let saved = self.recorded.borrow();
        if alpha <= 0. || saved.dpi != w.scale_factor() || saved.viewport != w.viewport_size() {
            drop(saved);
            *self = Self::default();
            return None;
        }
        let mut pose = Pose::new(saved.pivot, saved.scale, alpha);
        pose.shift = saved.exit_shift * (1. - alpha);
        let layer = self.recorded.clone();
        Some(
            canvas(
                |_, _, _| (),
                move |_, _, w, _| {
                    let saved = layer.borrow();
                    saved.group.retain_images(w);
                    pose.draw(&saved.group, w);
                },
            )
            .absolute()
            .inset_0()
            .into_any_element(),
        )
    }
}

pub(super) struct AnimatedPanel {
    child: AnyElement,
    origin: Origin,
    alpha: f32,
    recorded: Rc<RefCell<Recorded>>,
}

impl Element for AnimatedPanel {
    type RequestLayoutState = ();
    type PrepaintState = Pose;
    fn id(&self) -> Option<ElementId> {
        None
    }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }
    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        w: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.child.request_layout(w, cx), ())
    }
    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        w: &mut Window,
        cx: &mut App,
    ) -> Pose {
        let mut pose = Pose::new(
            self.origin.point(bounds),
            self.origin.initial_scale(),
            self.alpha,
        );
        if matches!(self.origin, Origin::Find) {
            pose.shift = -px(TOPBAR_HEIGHT + FIND_OFFSET) * (1. - self.alpha);
        }
        if let Origin::Toast(pulse) = self.origin {
            pose.zoom *= pulse;
        }
        if pose.zoom == 1. && pose.shift == px(0.) {
            self.child.prepaint(w, cx);
        } else {
            w.map_group_hitboxes(
                |w| {
                    self.child.prepaint(w, cx);
                },
                |h| {
                    pose.target(&mut h.bounds);
                    pose.target(&mut h.content_mask.bounds);
                },
            );
        }
        pose
    }
    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        pose: &mut Pose,
        w: &mut Window,
        cx: &mut App,
    ) {
        let mut saved = self.recorded.borrow_mut();
        saved.pivot = pose.pivot;
        saved.exit_shift = if matches!(self.origin, Origin::Find) {
            -px(FIND_OFFSET)
        } else {
            px(0.)
        };
        saved.scale = self.origin.initial_scale();
        saved.viewport = w.viewport_size();
        saved.dpi = w.scale_factor();
        let settled = pose.alpha == 1. && pose.zoom == 1. && pose.shift == px(0.);
        saved.group.record(w, settled, |w| self.child.paint(w, cx));
        if !settled {
            pose.draw(&saved.group, w)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Origin, Pose};
    use gpui::{Bounds, point, px, size};
    #[test]
    fn transform_preserves_anchor_and_uses_the_side_after_flipping() {
        let panel = Bounds::new(point(px(320.), px(140.)), size(px(250.), px(300.)));
        for (origin, fixed) in [
            (Origin::TopCenter, panel.top_center()),
            (Origin::Vertical(px(90.)), panel.top_center()),
            (Origin::Vertical(px(460.)), panel.bottom_center()),
            (Origin::TopRight, panel.top_right()),
            (Origin::TopLeft, panel.origin),
            (Origin::BottomLeft, panel.bottom_left()),
            (
                Origin::Beside(point(px(290.), px(205.))),
                panel.left_center(),
            ),
            (
                Origin::Beside(point(px(605.), px(205.))),
                panel.right_center(),
            ),
        ] {
            let pivot = origin.point(panel);
            assert_eq!(pivot, fixed);
            let mut target = panel;
            Pose::new(pivot, origin.initial_scale(), 0.5).target(&mut target);
            assert_eq!(target.size.width, px(245.));
            assert_eq!(target.size.height, px(294.));
            assert_eq!(origin.point(target), fixed);
        }
        let mut target = panel;
        Pose::new(panel.origin, Origin::Fade.initial_scale(), 0.5).target(&mut target);
        assert_eq!(target, panel);
        let dialog = Origin::Dialog;
        Pose::new(dialog.point(panel), dialog.initial_scale(), 0.).target(&mut target);
        assert_eq!(target.size.width, px(242.5));
        assert_eq!(target.center(), panel.center());
    }
}
