use super::*;

#[derive(Clone, Copy)]
struct Track {
    top: f32,
    thumb: f32,
    scale: f32,
}

impl Track {
    fn new(view: f32, overflow: f32, offset: f32) -> Self {
        let length = (view - 34.).max(1.);
        let thumb = (length * view / (view + overflow).max(1.))
            .max(22.)
            .min(length);
        let scale = if overflow > 0. {
            (length - thumb) / overflow
        } else {
            0.
        };
        Self {
            top: 17. + offset.clamp(0., overflow.max(0.)) * scale,
            thumb,
            scale,
        }
    }
    fn get(scroll: &ScrollHandle) -> Self {
        Self::new(
            scroll.bounds().size.height.into(),
            scroll.max_offset().y.into(),
            (-scroll.offset().y).into(),
        )
    }
}

impl Nori {
    pub(super) fn scrollbar(
        &self,
        id: &'static str,
        scroll: &ScrollHandle,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let paint_handle = scroll.clone();
        let scroll = scroll.clone();
        div()
            .id(id)
            .w(px(15.))
            .flex_shrink_0()
            .relative()
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, w, _| {
                        let t = Track::get(&paint_handle);
                        if t.scale <= 0. {
                            return;
                        }
                        let x = bounds.left() + px(3.);
                        let ink = if crate::theme::is_light() {
                            gpui::rgb(0xc5c3c0)
                        } else {
                            gpui::rgb(0x504f4d)
                        };
                        let draw = |y, wide, high, radius, window: &mut Window| {
                            let b = Bounds::new(
                                point(x + px((9. - wide) * 0.5), bounds.top() + px(y)),
                                size(px(wide), px(high)),
                            );
                            window.paint_quad(quad(
                                b,
                                px(radius),
                                ink,
                                px(0.),
                                transparent_black(),
                                BorderStyle::default(),
                            ));
                        };
                        draw(t.top, 9., t.thumb, 4., w);
                        let h = f32::from(bounds.size.height);
                        for i in 0..6 {
                            let y = i as f32;
                            draw(5. + y, 2. + y * 1.4, 1.5, 0.6, w);
                            draw(h - 6. - y, 2. + y * 1.4, 1.5, 0.6, w);
                        }
                    },
                )
                .absolute()
                .inset_0(),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |s, e: &MouseDownEvent, _, cx| {
                    let t = Track::get(&scroll);
                    if t.scale <= 0. {
                        return;
                    }
                    let y = f32::from(e.position.y - scroll.bounds().top());
                    let height = f32::from(scroll.bounds().size.height);
                    let dy = if y < 17. {
                        40.
                    } else if y > height - 17. {
                        -40.
                    } else if y < t.top {
                        height * 0.9
                    } else if y > t.top + t.thumb {
                        -height * 0.9
                    } else {
                        s.dragging = Some((
                            scroll.clone(),
                            e.position.y.into(),
                            scroll.offset().y.into(),
                        ));
                        return;
                    };
                    scroll.set_offset(point(px(0.), scroll.offset().y + px(dy)));
                    cx.notify();
                }),
            )
    }

    pub(super) fn drag_scroll(&mut self, e: &MouseMoveEvent, cx: &mut Context<Self>) {
        if e.pressed_button != Some(MouseButton::Left) {
            self.dragging = None;
            return;
        }
        if let Some((scroll, start, offset)) = &self.dragging {
            let scale = Track::get(scroll).scale;
            if scale > 0. {
                scroll.set_offset(point(
                    px(0.),
                    px(offset - (f32::from(e.position.y) - start) / scale),
                ));
                cx.notify();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Track;
    #[test]
    fn thumb_stays_inside_its_track() {
        let top = Track::new(540., 762., 0.);
        let bottom = Track::new(540., 762., 900.);
        assert_eq!(top.top, 17.);
        assert!((bottom.top + bottom.thumb - 523.).abs() < 0.01);
        assert_eq!(Track::new(450., 0., 0.).scale, 0.);
    }
}
