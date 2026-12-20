//! Assemble nested page previews from a flat preorder outline. A parent
//! stays open until its last visible descendant has been appended.
use super::*;
struct PreviewRow {
    level: u16,
    frame: Div,
    content: Div,
    has_children: bool,
}

#[derive(Default)]
pub(super) struct PreviewTree {
    roots: Vec<Div>,
    pending: Vec<PreviewRow>,
}

impl PreviewTree {
    pub(super) fn push(&mut self, level: u16, frame: Div, content: Div) {
        self.pending.push(PreviewRow {
            level,
            frame,
            content,
            has_children: false,
        });
    }
    pub(super) fn finish(mut self) -> Vec<Div> {
        self.close_to(0);
        self.roots
    }
    pub(super) fn child_level(&self) -> u16 {
        self.pending.last().map_or(0, |f| f.level.saturating_add(1))
    }
    pub(super) fn close_to(&mut self, level: u16) {
        while self.pending.last().is_some_and(|item| item.level >= level) {
            let row = self.pending.pop().unwrap();
            self.append(row.frame.child(row.content));
        }
    }

    pub(super) fn append(&mut self, row: Div) {
        if let Some(parent) = self.pending.last_mut() {
            parent.content.extend([row.into_any_element()]);
            parent.has_children = true;
        } else {
            self.roots.push(row);
        }
    }

    pub(super) fn first_child(&self) -> bool {
        self.pending
            .last()
            .map_or(self.roots.is_empty(), |parent| !parent.has_children)
    }
}

// The viewport stays rounded as the cover scrolls under its top edge. Crop the
// texture against the full cover first, then round the visible part. The page
// icon is a sibling and can overlap the lower edge without being clipped.
pub(super) fn cover(
    page: &super::Page,
    height: f32,
    radius: f32,
    fallback: Option<gpui::Rgba>,
) -> Div {
    use gpui::{
        Corners, ImgResourceLoader, ObjectFit, ParentElement, Resource, Styled, canvas, div, px,
    };
    let file = crate::emoji::local_path(&page.cover).map(Resource::from);
    let color = u32::from_str_radix(&page.cover, 16)
        .ok()
        .map(gpui::rgb)
        .or(fallback);
    let position = page.cover_y();
    div()
        .relative()
        .w_full()
        .h(px(height))
        .flex_shrink_0()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, w, cx| {
                    let visible = bounds.intersect(&w.content_mask().bounds);
                    if visible.is_empty() {
                        return;
                    }
                    let r = px(radius)
                        .min(visible.size.height)
                        .min(visible.size.width / 2.);
                    let corners = Corners {
                        top_left: r,
                        top_right: r,
                        ..Default::default()
                    };
                    if let Some(color) = color {
                        w.paint_quad(gpui::fill(visible, color).corner_radii(corners));
                    }
                    if let Some(file) = &file
                        && let Some(Ok(image)) = w.use_asset::<ImgResourceLoader>(file, cx)
                        && image.frame_count() > 0
                    {
                        let mut crop = ObjectFit::Cover.get_bounds(bounds, image.size(0));
                        if crop.size.height > bounds.size.height {
                            crop.origin.y = bounds.origin.y
                                + (bounds.size.height - crop.size.height) * position;
                        }
                        let _ = w.paint_image(visible, crop, corners, image, 0, false);
                    }
                },
            )
            .absolute()
            .inset_0()
            .size_full(),
        )
}
