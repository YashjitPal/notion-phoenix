//! Compositing for the desktop overlay and selectable drag ghost. Only Nori's
//! last committed GPUI scene is used. No screen capture or files are involved.
use super::*;
use image::{Frame, RgbaImage, imageops};
use std::sync::Arc;

pub(crate) fn texture(mut pixels: RgbaImage) -> Arc<RenderImage> {
    for p in pixels.pixels_mut() {
        p.0.swap(0, 2);
    }
    Arc::new(RenderImage::new([Frame::new(pixels)]))
}

#[derive(Default)]
pub(crate) struct Effects {
    backdrop: Option<RgbaImage>,
    pub(crate) panel: Option<(Bounds<u32>, Arc<RenderImage>)>,
    pub(crate) ghost: Option<Arc<RenderImage>>,
    pub(super) pressed: Option<Point<Pixels>>,
    #[cfg(test)]
    pub(crate) trigger: ScrollHandle,
    pub(crate) search: ScrollHandle,
}

impl Effects {
    pub(crate) fn release(&mut self, w: &mut Window, search: bool, drag: bool) {
        if !search {
            self.backdrop = None;
            if let Some((_, frame)) = self.panel.take() {
                let _ = w.drop_image(frame);
            }
        }
        if !drag && let Some(frame) = self.ghost.take() {
            let _ = w.drop_image(frame);
        }
    }
    pub(crate) fn start_search(&mut self, w: &mut Window) {
        self.release(w, false, true);
        if let Ok(scene) = w.render_to_image() {
            // Large-radius blur is low frequency. Filter at one eighth resolution,
            // including the area around the panel, then crop as the panel resizes.
            let (width, height) = scene.dimensions();
            if width < 8 || height < 8 {
                return;
            }
            let small = RgbaImage::from_fn(width / 8, height / 8, |x, y| {
                *scene.get_pixel(x * 8 + 4, y * 8 + 4)
            });
            self.backdrop = Some(imageops::fast_blur(
                &small,
                SEARCH_BLUR * w.scale_factor() / 8.,
            ));
        }
    }
    pub(super) fn paper(
        &mut self,
        w: &mut Window,
        width: f32,
        height: f32,
        top: f32,
    ) -> Option<Arc<RenderImage>> {
        let small = self.backdrop.as_ref()?;
        let view = w.viewport_size();
        let (sw, sh) = small.dimensions();
        let ratio_x = sw as f32 / f32::from(view.width);
        let ratio_y = sh as f32 / f32::from(view.height);
        let x = ((f32::from(view.width) - width) * 0.5 * ratio_x).round() as u32;
        let y = (top * ratio_y).round() as u32;
        if x >= sw || y >= sh {
            return None;
        }
        let width = ((width * ratio_x).round() as u32).clamp(1, sw - x);
        let height = ((height * ratio_y).round() as u32).clamp(1, sh - y);
        // The same logical panel can cover different parts of the backing scene
        // after a resize or zoom. Cache by source pixels to keep the blur aligned.
        let crop = Bounds::new(point(x, y), size(width, height));
        if let Some((cached, image)) = &self.panel
            && *cached == crop
        {
            return Some(image.clone());
        }
        let frame = texture(imageops::crop_imm(small, x, y, width, height).to_image());
        if let Some((_, old)) = self.panel.replace((crop, frame.clone())) {
            let _ = w.drop_image(old);
        }
        Some(frame)
    }
}

// The enclosing frame paints behind the selectable. Skip siblings
// when walking back through the flat preorder list, including after a fold.
fn drag_backdrop(page: &Page, index: usize) -> u32 {
    let mut level = page.blocks[index].level;
    for parent in page.blocks[..index].iter().rev() {
        if level == 0 {
            break;
        }
        if parent.level < level {
            level = parent.level;
            if parent.kind.is_frame()
                && let Some(fill) = parent.color.and_then(|color| color.fill())
            {
                return fill;
            }
        }
    }
    CANVAS
}

pub(super) struct BlockGhost {
    origin: Point<Pixels>,
    size: Size<Pixels>,
    frame: Option<Arc<RenderImage>>,
}
impl BlockGhost {
    pub(super) fn start(
        s: &mut Nori,
        d: &BlockDrag,
        offset: Point<Pixels>,
        w: &mut Window,
    ) -> Self {
        let mut ghost = Self {
            origin: Point::default(),
            size: Size::default(),
            frame: None,
        };
        let Some(mut b) = s.selectable_bounds(d.index) else {
            return ghost;
        };
        b.origin += s.scroll.offset();
        let b = b.intersect(&s.scroll.bounds());
        let Ok(scene) = w.render_to_image() else {
            return ghost;
        };
        let scale = w.scale_factor();
        let pixel = |p: Pixels| (f32::from(p) * scale).round() as u32;
        let (x, y) = (pixel(b.left()), pixel(b.top()));
        let width = pixel(b.right()).min(scene.width()).saturating_sub(x);
        let height = pixel(b.bottom()).min(scene.height()).saturating_sub(y);
        if width == 0 || height == 0 {
            return ghost;
        }
        let mut pixels = imageops::crop_imm(&scene, x, y, width, height).to_image();
        let backdrop = drag_backdrop(s.page(), d.index);
        let [_, r, g, bg] = crate::theme::color(backdrop).to_be_bytes();
        for p in pixels.pixels_mut() {
            if p.0[..3] == [r, g, bg] {
                p.0 = [0; 4];
            }
        }
        let frame = texture(pixels);
        s.effects.ghost = Some(frame.clone());
        let press = s.effects.pressed.take().unwrap_or(w.mouse_position());
        ghost.origin = b.origin - press + offset;
        ghost.size = b.size;
        ghost.frame = Some(frame);
        ghost
    }
}
impl Render for BlockGhost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .relative()
            .left(self.origin.x)
            .top(self.origin.y)
            .w(self.size.width)
            .h(self.size.height)
            .opacity(DRAG_ALPHA)
            .when_some(self.frame.clone(), |el, image| {
                el.child(img(image).size_full())
            })
    }
}
