//! Nori's local GPUI extension for short-lived, same-window popup animations.
//! Record ordinary GPUI draw operations, including layer boundaries. Replay
//! goes through the normal bounds tree and batching after mapping geometry.
use super::{Hitbox, Scene, SpriteAnimationId, Window};
use crate::{Primitive, scene::PaintOperation};

/// Drawing commands for a static group. Never share between windows or retain
/// after freeing its source textures. Timed sprites and native views aren't
/// supported in such groups.
#[derive(Default)]
pub struct PaintGroup {
    scene: Scene,
    images: Vec<super::RenderImageParams>,
}

impl PaintGroup {
    /// Run the element's paint only once. Its listeners are registered with
    /// the window as usual. Geometry is either displayed now at full size or
    /// isolated for a subsequent call to replay.
    pub fn record(&mut self, window: &mut Window, display: bool, paint: impl FnOnce(&mut Window)) {
        window.invalidator.debug_assert_paint();
        self.scene.clear();
        let first_image = window.next_frame.painted_images.len();
        if display {
            let start = window.next_frame.scene.len();
            paint(window);
            self.scene.paint_operations.extend(
                window.next_frame.scene.paint_operations[start..]
                    .iter()
                    .map(|op| match op {
                        PaintOperation::StartLayer => PaintOperation::StartLayer,
                        PaintOperation::EndLayer => PaintOperation::EndLayer,
                        PaintOperation::Primitive(p) => PaintOperation::Primitive(p.clone()),
                    }),
            );
        } else {
            std::mem::swap(&mut self.scene, &mut window.next_frame.scene);
            paint(window);
            std::mem::swap(&mut self.scene, &mut window.next_frame.scene);
        }
        self.images.clear();
        self.images
            .extend_from_slice(&window.next_frame.painted_images[first_image..]);
    }

    /// Keep backing atlas tiles active when drawing a dismissed group.
    pub fn retain_images(&self, window: &mut Window) {
        window
            .next_frame
            .painted_images
            .extend_from_slice(&self.images);
    }

    /// Replay without restoring obsolete input listeners or focus targets.
    pub fn replay(&self, window: &mut Window, map: impl Fn(&mut Primitive)) {
        window.invalidator.debug_assert_paint();
        let dest = &mut window.next_frame.scene;
        for op in &self.scene.paint_operations {
            match op {
                PaintOperation::StartLayer => dest.push_layer(),
                PaintOperation::EndLayer => dest.pop_layer(),
                PaintOperation::Primitive(primitive) => {
                    let mut p = primitive.clone();
                    if let Primitive::MonochromeSprite(sprite) = &mut p {
                        sprite.animation = SpriteAnimationId::NONE;
                    }
                    map(&mut p);
                    dest.insert_primitive(p);
                }
            }
        }
    }
}

impl Window {
    /// Inspect composited geometry and hit targets in desktop integration tests.
    #[cfg(feature = "test-support")]
    pub fn painted_frame(&self) -> (&Scene, &[Hitbox]) {
        (&self.rendered_frame.scene, &self.rendered_frame.hitboxes)
    }

    /// Map hit targets added by a prepaint pass, leaving layout and siblings alone.
    pub fn map_group_hitboxes(
        &mut self,
        prepaint: impl FnOnce(&mut Self),
        map: impl Fn(&mut Hitbox),
    ) {
        self.invalidator.debug_assert_prepaint();
        let start = self.next_frame.hitboxes.len();
        prepaint(self);
        for hitbox in &mut self.next_frame.hitboxes[start..] {
            map(hitbox);
        }
    }
}
