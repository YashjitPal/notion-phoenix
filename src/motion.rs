use gpui::{App, Window};
use std::time::Instant;

// CSS ease is cubic-bezier(.25,.1,.25,1). Time is x, not the curve parameter.
fn bezier(x: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    fn cubic(t: f32, a: f32, b: f32) -> f32 {
        let u = 1. - t;
        3. * u * u * t * a + 3. * u * t * t * b + t * t * t
    }
    if x <= 0. || x >= 1. {
        return x.clamp(0., 1.);
    }
    let (mut left, mut right) = (0., 1.);
    for _ in 0..16 {
        let t = (left + right) * 0.5;
        if cubic(t, x1, x2) < x {
            left = t
        } else {
            right = t
        }
    }
    cubic((left + right) * 0.5, y1, y2)
}

fn ease(x: f32) -> f32 {
    bezier(x, 0.25, 0.1, 0.25, 1.)
}
#[derive(Clone, Default)]
pub struct Tween(Option<Transition>, Curve, u64);

#[derive(Clone, Default)]
enum Curve {
    #[default]
    Ease,
    In,
    Out,
    InOut,
}

#[derive(Clone)]
struct Transition {
    from: f32,
    to: f32,
    start: Instant,
}

impl Tween {
    pub fn ease_in_from(value: f32) -> Self {
        Self(
            Some(Transition {
                from: value,
                to: value,
                start: Instant::now(),
            }),
            Curve::In,
            0,
        )
    }
    pub fn ease_out() -> Self {
        Self(None, Curve::Out, 0)
    }
    pub fn ease_in_out() -> Self {
        Self(None, Curve::InOut, 0)
    }
    pub fn delayed(delay_ms: f32) -> Self {
        Self(None, Curve::Ease, delay_ms as u64)
    }
    fn sample(&mut self, target: f32, ms: f32, now: Instant) -> (f32, bool) {
        let state = self.0.get_or_insert(Transition {
            from: target,
            to: target,
            start: now,
        });
        let time = now.saturating_duration_since(state.start).as_secs_f32() * 1000.;
        let value = if ms <= 0. {
            target
        } else if time >= ms || state.from == state.to {
            state.to
        } else {
            state.from
                + (state.to - state.from)
                    * match self.1 {
                        Curve::In => bezier(time / ms, 0.42, 0., 1., 1.),
                        Curve::Out => bezier(time / ms, 0., 0., 0.58, 1.),
                        Curve::InOut => bezier(time / ms, 0.42, 0., 0.58, 1.),
                        Curve::Ease => ease(time / ms),
                    }
        };
        if target != state.to || ms <= 0. {
            *state = Transition {
                from: value,
                to: target,
                start: now + std::time::Duration::from_millis(self.2),
            };
        }
        (value, value != target)
    }

    pub fn animate(&mut self, target: f32, ms: f32, w: &mut Window, cx: &App) -> f32 {
        let (value, moving) = self.sample(
            target,
            if cx.reduce_motion() { 0. } else { ms },
            Instant::now(),
        );
        if moving {
            w.request_animation_frame()
        }
        value
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    #[test]
    fn selector_and_delayed_hover() {
        let now = Instant::now();
        let mut t = Tween::delayed(50.);
        t.sample(0., 150., now);
        t.sample(1., 150., now);
        assert_eq!(
            t.sample(1., 150., now + Duration::from_millis(49)),
            (0., true)
        );
        assert_eq!(
            t.sample(1., 150., now + Duration::from_millis(200)),
            (1., false)
        );
        let mut t = Tween::ease_in_out();
        t.sample(0., 100., now);
        t.sample(1., 100., now);
        assert!((t.sample(1., 100., now + Duration::from_millis(50)).0 - 0.5).abs() < 0.0001);
    }
    #[test]
    fn css_ease_and_interruption() {
        assert!((ease(0.5) - 0.8024).abs() < 0.0001);
        let mut t = Tween::default();
        let now = Instant::now();
        assert_eq!(t.sample(0., 150., now), (0., false));
        assert_eq!(t.sample(1., 150., now), (0., true));
        let mid = now + Duration::from_millis(75);
        let v = t.sample(1., 150., mid).0;
        assert!((v - 0.8024).abs() < 0.0001);
        assert_eq!(t.sample(0., 150., mid), (v, true));
        assert_eq!(
            t.sample(0., 150., mid + Duration::from_millis(150)),
            (0., false)
        );
        assert_eq!(t.sample(1., 0., mid), (1., false));
    }
}
