//! Image controls and non-destructive, device-local display settings.
use super::*;
use crate::{
    block::BlockId,
    notion::media::Picture,
    workspace::{Alignment, ImageLayout},
};
use Alignment::*;
use std::{path::PathBuf, sync::atomic::AtomicU8, time::Instant};

#[derive(Clone, Copy, PartialEq)]
enum Panel {
    Align,
    More,
    Crop,
    Expand,
}
#[derive(Clone, Copy)]
enum Drag {
    Size(BlockId, f32, f32, f32, f32),
    Crop(Point<Pixels>, [f32; 4], f32, f32, i8, i8),
}
#[derive(Default)]
pub(crate) struct State {
    pub(crate) hover: Option<BlockId>,
    #[cfg(test)]
    pub(crate) frame: std::rc::Rc<std::cell::Cell<Option<Bounds<Pixels>>>>,
    caption: Option<BlockId>,
    panel: Option<(BlockId, Panel, Point<Pixels>)>,
    drag: Option<Drag>,
    crop: [f32; 4],
    zoom: bool,
}
#[cfg(test)]
impl State {
    pub(crate) fn alignment_visible(&self) -> bool {
        matches!(self.panel, Some((_, Panel::Align, _)))
    }
    pub(crate) fn menu_visible(&self) -> bool {
        matches!(self.panel, Some((_, Panel::More, _)))
    }
}
const FULL: [f32; 4] = [0., 0., 1., 1.];
fn region(l: ImageLayout) -> [f32; 4] {
    l.crop
        .filter(|&[x, y, r, b]| {
            x >= 0. && y >= 0. && r <= 1. && b <= 1. && r - x >= 0.01 && b - y >= 0.01
        })
        .unwrap_or(FULL)
}
fn geometry(pic: &Picture, l: ImageLayout, max: f32, nested: bool) -> (f32, f32, Alignment) {
    let [x, y, r, b] = region(l);
    let source = pic.width.max(1) as f32 * (r - x);
    let ratio = pic.height.max(1) as f32 * (b - y) / source;
    let width = l
        .width
        .unwrap_or(source.min((if nested { 1100. } else { 720. }) / ratio))
        .clamp(1., max.max(1.));
    (
        width,
        (width * ratio).max(1.),
        l.align.unwrap_or(if nested { Left } else { Center }),
    )
}
// Inline pictures are normalized to still images at import. Decode only
// visible rows, otherwise a long document would churn the cache every frame.
fn photo(
    media: &Entity<crate::residency::Media>,
    path: PathBuf,
    width: f32,
    height: f32,
    [x, y, r, b]: [f32; 4],
) -> Div {
    let (sw, sh) = (width / (r - x), height / (b - y));
    let cache = media.clone();
    let source = gpui::Resource::Path(path.into());
    div().w(px(width)).h(px(height)).overflow_hidden().child(
        canvas(
            |_, _, _| (),
            move |bounds, _, w, cx| {
                if !bounds.intersects(&w.content_mask().bounds) {
                    return;
                }
                if let Some(Ok(image)) = cache.update(cx, |media, cx| {
                    gpui::ImageCache::load(media, &source, w, cx)
                }) {
                    let origin = bounds.origin - point(px(sw * x), px(sh * y));
                    let rect = Bounds::new(origin, size(px(sw), px(sh)));
                    let _ = w.paint_image(bounds, rect, Default::default(), image, 0, false);
                }
            },
        )
        .size_full(),
    )
}
fn smooth(old: f32, target: f32) -> f32 {
    if (target - old).abs() < 0.5 {
        target
    } else {
        old * 0.98 + target * 0.02
    }
}
fn meter(
    key: BlockId,
    progress: Option<&AtomicU8>,
    warning: Option<&'static str>,
    w: &mut Window,
    cx: &mut Context<Nori>,
) -> Div {
    let badge = row()
        .absolute()
        .bottom(px(4.))
        .right(px(4.))
        .rounded(px(6.))
        .px(px(8.))
        .py(px(4.))
        .h(px(30.))
        .gap(px(4.))
        .bg(gpui::rgba(0x00000099))
        .text_color(gpui::rgba(0xffffffcc))
        .text_size(px(13.))
        .line_height(px(18.))
        .font_weight(FontWeight::NORMAL);
    if let Some(message) = warning {
        return badge.child(message);
    }
    let state = w.use_keyed_state(format!("image-progress-{}", key.link()), cx, |_, _| {
        (Instant::now(), std::cell::Cell::new(0f32))
    });
    let (start, last) = state.read(cx);
    let target = progress.map_or(0, |p| p.load(std::sync::atomic::Ordering::Relaxed));
    let next = smooth(last.get(), target as f32);
    last.set(next);
    let angle = start.elapsed().as_secs_f32() * std::f32::consts::TAU / 1.2;
    w.request_animation_frame();
    badge.child(div().relative().size(px(16.))
        .child(svg().absolute().size_full().text_color(gpui::rgb(0xada9a3)).data(br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 14 14"><circle cx="7" cy="7" r="6.25" fill="none" stroke="black" stroke-width="1.5"/></svg>"#.as_slice()))
        .child(svg().absolute().size_full().text_color(gpui::rgb(0xf0efed)).data(br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 14 14"><path d="M7 .75 A6.25 6.25 0 0 1 12.48 10" fill="none" stroke="black" stroke-linecap="round" stroke-width="1.5"/></svg>"#.as_slice()).with_transformation(Transformation::rotate(radians(angle)))))
        .child(row().justify_end().min_w(px(30.)).child(format!("{}%",next.round().min(99.) as u8)))
}

pub(super) fn glyph(action: &'static str) -> AnyElement {
    let d = match action {
        "Align" | "Center" => "M2 3h12M4 6.5h8M2 10h12M4 13.5h8",
        "Left" => "M2 3h12M2 6.5h8M2 10h12M2 13.5h8",
        "Right" => "M2 3h12M6 6.5h8M2 10h12M6 13.5h8",
        "Crop" => "M4 1v11h11M1 4h11v11",
        "Caption" => "M2 2.5h12V10H2zM4 13.5h8",
        "View original" | "Open in Notion" => "M4 12 12 4M4 4h8v8",
        "Replace" => "M2 5h12l-3-3M14 11H2l3 3",
        "Expand" => "M9.5 2H14v4.5M14 2 9 7M6.5 14H2V9.5M2 14l5-5",
        "Download" => "M8 1.5V10m-3.5-3.5L8 10l3.5-3.5M2 10v3.5h12V10",
        "Close" => "M3 3l10 10M3 13L13 3",
        "Comment" => {
            "M8 2c-4 0-6.5 2.5-6.5 5.4 0 2 .9 3 2.3 4L3 14l3.8-1.3 1.2.1c4 0 6.5-2.5 6.5-5.4S12 2 8 2Z"
        }
        "More" => "M3 8h.4M7.8 8h.4M12.6 8h.4",
        "Copy image" => "M5 2h9v9H5zM2 5v9h9",
        "Reset image" => "M2 3v4h4M2 7a6 6 0 1 1 1 5",
        _ => {
            return icon(
                match action {
                    "Copy link to block" | "Copy source URL" => "link",
                    "Delete" => "trash",
                    "Duplicate" => "duplicate",
                    "Show in folder" => "page-import",
                    _ => "more",
                },
                16.,
            )
            .text_color(rgb(LABEL))
            .into_any_element();
        }
    };
    let weight = if action == "More" { 2.4 } else { 1.35 };
    let data = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path d="{d}" fill="none" stroke="black" stroke-linecap="round" stroke-linejoin="round" stroke-width="{weight}"/></svg>"#
    );
    svg()
        .size(px(16.))
        .flex_none()
        .text_color(rgb(LABEL))
        .data(data.as_bytes())
        .into_any_element()
}
pub(super) fn strip() -> Div {
    row()
        .p(px(2.))
        .rounded(px(6.))
        .bg(rgb(POPOVER))
        .shadow(popup_shadow())
        .text_color(rgb(TEXT))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
}
fn actions(
    key: BlockId,
    items: &[&'static str],
    selected: Option<Alignment>,
    cx: &mut Context<Nori>,
) -> Div {
    let mut bar = strip();
    for &name in items {
        if name == "|" {
            bar = bar.child(
                div()
                    .w(px(1.))
                    .h(px(16.))
                    .mx(px(2.))
                    .bg(rgb(PRIMARY_BORDER)),
            );
            continue;
        }
        let active = matches!(
            (selected, name),
            (Some(Left), "Left") | (Some(Right), "Right") | (Some(Center), "Center")
        );
        bar = bar.child(
            button(format!("{}-{name}", key.link()))
                .size(px(24.))
                .px_0()
                .justify_center()
                .rounded(px(4.))
                .when(active, |b| b.bg(rgb(HOVER)).text_color(rgb(BLUE)))
                .child(glyph(name))
                .tip(name, None, TipPlacement::Below, 0.)
                .on_click(cx.listener(move |s, e: &ClickEvent, w, cx| {
                    cx.stop_propagation();
                    s.picture_action(key, name, e.position(), w, cx)
                })),
        );
    }
    bar
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render(
    media: &Entity<crate::residency::Media>,
    state: &State,
    b: &Block,
    pic: &Picture,
    path: PathBuf,
    i: usize,
    max: f32,
    nested: bool,
    locked: bool,
    preview: bool,
    content: Div,
    progress: Option<&std::sync::Arc<AtomicU8>>,
    queued: bool,
    warning: Option<&'static str>,
    w: &mut Window,
    cx: &mut Context<Nori>,
) -> Div {
    let key = b.key;
    let layout = b.image_layout.unwrap_or_default();
    let (width, height, align) = geometry(pic, layout, max, nested);
    let hot = !preview
        && (state.hover == Some(key) || matches!(state.drag,Some(Drag::Size(k,..)) if k==key));
    let mut frame = div()
        .id(("image-frame", i))
        .relative()
        .w(px(width))
        .h(px(height))
        .flex_none()
        .child(photo(media, path, width, height, region(layout)))
        .when(!preview, |el| {
            el.on_hover(cx.listener(move |s, over: &bool, _, cx| {
                if *over {
                    s.pictures.hover = Some(key)
                } else if s.pictures.hover == Some(key) {
                    s.pictures.hover = None;
                }
                cx.notify()
            }))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |s, e: &ClickEvent, w, cx| {
                cx.stop_propagation();
                if e.click_count() == 2 {
                    s.picture_action(key, "Expand", e.position(), w, cx);
                }
            }))
        });
    if hot && state.drag.is_none() {
        let items: &[_] = if width < 106. {
            &["More"]
        } else if locked || width < 213. {
            &["Expand", "Download", "More"]
        } else {
            &[
                "Comment", "|", "Align", "Caption", "Crop", "|", "Expand", "Download", "More",
            ]
        };
        frame = frame.child(
            actions(key, items, None, cx)
                .absolute()
                .top(px(4.))
                .right(px(4.)),
        );
    }
    if hot && !locked && height > 38. {
        for side in [-1, 1] {
            let scale = side as f32 * if align == Center { 2. } else { 1. };
            frame = frame.child(
                row()
                    .id(format!("grip-{side}-{i}"))
                    .absolute()
                    .top(px((height - 38.) / 2.))
                    .w(px(16.))
                    .h(px(38.))
                    .justify_center()
                    .when(side < 0, |e| e.left(px(0.)))
                    .when(side > 0, |e| e.right(px(0.)))
                    .cursor(CursorStyle::ResizeLeftRight)
                    .child(
                        div()
                            .w(px(6.))
                            .h(px(32.))
                            .rounded_full()
                            .border_1()
                            .border_color(gpui::rgba(0xffffffcd))
                            .bg(gpui::rgba(0x00000099)),
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |s, e: &MouseDownEvent, _, cx| {
                            s.pictures.drag =
                                Some(Drag::Size(key, e.position.x.into(), width, scale, max));
                            cx.stop_propagation();
                            cx.notify();
                        }),
                    )
                    .on_click(|_, _, cx| cx.stop_propagation()),
            );
        }
    }
    if !preview && (progress.is_some() || queued) {
        frame = frame.child(meter(key, progress.map(|v| v.as_ref()), warning, w, cx));
    }
    let container = column().w(px(width)).min_w_0().gap(px(5.)).child(frame);
    #[cfg(test)]
    let container = container.on_children_prepainted({
        let measured = state.frame.clone();
        move |children, _, _| measured.set(children.first().copied())
    });
    row()
        .min_w_0()
        .flex_1()
        .when(align == Center, |e| e.justify_center())
        .when(align == Right, |e| e.justify_end())
        .child(
            container.when(!b.text.is_empty() || state.caption == Some(key), |e| {
                e.child(
                    div()
                        .text_size(px(13.))
                        .text_color(rgb(MUTED))
                        .child(content),
                )
            }),
        )
}

fn adjust([x, y, r, b]: [f32; 4], dx: f32, dy: f32, h: i8, v: i8) -> [f32; 4] {
    if h == 0 && v == 0 {
        let dx = dx.clamp(-x, 1. - r);
        let dy = dy.clamp(-y, 1. - b);
        return [x + dx, y + dy, r + dx, b + dy];
    }
    let mut result = [x, y, r, b];
    if h < 0 {
        result[0] = (x + dx).clamp(0., (r - 0.02).max(0.));
    }
    if h > 0 {
        result[2] = (r + dx).clamp((x + 0.02).min(1.), 1.);
    }
    if v < 0 {
        result[1] = (y + dy).clamp(0., (b - 0.02).max(0.));
    }
    if v > 0 {
        result[3] = (b + dy).clamp((y + 0.02).min(1.), 1.);
    }
    result
}
impl Nori {
    fn image_index(&self, key: BlockId) -> Option<usize> {
        self.page()
            .blocks
            .iter()
            .position(|b| b.key == key && b.image.is_some())
    }
    pub(crate) fn picture_key(
        &mut self,
        e: &KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some((key, mode, pos)) = self.pictures.panel else {
            return false;
        };
        match e.keystroke.key.as_str() {
            "escape" => {
                self.pictures.panel = None;
                self.pictures.drag = None;
                cx.notify();
            }
            "enter" if mode == Panel::Crop => self.picture_action(key, "Done", pos, w, cx),
            _ => {}
        }
        true
    }
    pub(super) fn finish_picture_drag(&mut self, cx: &mut Context<Self>) {
        if let Some(drag) = self.pictures.drag.take() {
            if matches!(drag, Drag::Size(..)) {
                self.save(cx);
            }
            cx.notify();
        }
    }
    pub(super) fn picture_move(&mut self, e: &MouseMoveEvent, cx: &mut Context<Self>) -> bool {
        let Some(drag) = self.pictures.drag else {
            return false;
        };
        if e.pressed_button != Some(MouseButton::Left) {
            self.finish_picture_drag(cx);
            return true;
        }
        match drag {
            Drag::Size(key, origin, width, factor, max) => {
                if let Some(i) = self.image_index(key)
                    && !self.page().locked
                {
                    let next = (width + (f32::from(e.position.x) - origin) * factor)
                        .max(48.)
                        .min(max.max(1.));
                    self.page_mut().blocks[i]
                        .image_layout
                        .get_or_insert_default()
                        .width = Some(next);
                }
            }
            Drag::Crop(origin, start, width, height, h, v) => {
                self.pictures.crop = adjust(
                    start,
                    f32::from(e.position.x - origin.x) / width,
                    f32::from(e.position.y - origin.y) / height,
                    h,
                    v,
                );
            }
        }
        cx.notify();
        true
    }
    fn replace_picture(&mut self, key: BlockId, w: &mut Window, cx: &mut Context<Self>) {
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Replace image".into()),
        });
        let file = self.file.clone();
        let page = self.id();
        cx.spawn_in(w, async move |weak, cx| {
            let Ok(Ok(Some(paths))) = picker.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let workspace = file.clone();
            let pic = cx
                .background_spawn(async move {
                    use std::io::Read;
                    let mut data = Vec::new();
                    std::fs::File::open(path)
                        .ok()?
                        .take(96 * 1024 * 1024 + 1)
                        .read_to_end(&mut data)
                        .ok()?;
                    crate::notion::media::paste(&workspace, &data).ok()
                })
                .await;
            let _ = weak.update(cx, |s, cx| {
                if s.file != file
                    || s.id() != page
                    || s.page().locked
                    || s.workspace.notion.contains_key(&page)
                {
                    return;
                }
                if let Some(i) = s.image_index(key) {
                    if let Some(image) = pic {
                        let block = &mut s.page_mut().blocks[i];
                        block.image = Some(image);
                        if let Some(layout) = block.image_layout.as_mut() {
                            layout.crop = None;
                        }
                        s.save(cx);
                    } else {
                        s.toasts.post("Could not read this image");
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(crate) fn picture_action(
        &mut self,
        key: BlockId,
        name: &'static str,
        pos: Point<Pixels>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.pictures.panel = None;
        self.pictures.drag = None;
        cx.notify();
        let Some(i) = self.image_index(key) else {
            return;
        };
        let b = &self.page().blocks[i];
        let Some(path) = crate::emoji::local_path(&b.image.as_ref().unwrap().path) else {
            return;
        };
        let layout = b.image_layout.unwrap_or_default();
        if self.page().locked
            && !matches!(
                name,
                "More"
                    | "Expand"
                    | "Download"
                    | "Copy image"
                    | "Copy link to block"
                    | "Show in folder"
                    | "Zoom"
            )
        {
            return;
        }
        match name {
            "Align" | "More" | "Expand" | "Crop" => {
                self.pictures.zoom = false;
                self.pictures.crop = region(layout);
                let mode = match name {
                    "Align" => Panel::Align,
                    "More" => Panel::More,
                    "Crop" => Panel::Crop,
                    _ => Panel::Expand,
                };
                self.pictures.panel = Some((key, mode, pos));
                self.focus.focus(w, cx);
            }
            "Comment" => self.start_thread(i + 1, true, w, cx),
            "Caption" => {
                self.pictures.caption = Some(key);
                self.fields[i + 1].update(cx, |input, cx| {
                    input.placeholder("Write a caption…");
                    input.focus_at(usize::MAX, w, cx)
                });
            }
            "Left" | "Center" | "Right" | "Done" | "Reset image" => {
                let mut l = layout;
                match name {
                    "Done" => l.crop = (self.pictures.crop != FULL).then_some(self.pictures.crop),
                    "Reset image" => l = Default::default(),
                    _ => {
                        l.align = Some(match name {
                            "Left" => Left,
                            "Right" => Right,
                            _ => Center,
                        })
                    }
                }
                self.page_mut().blocks[i].image_layout = (l != ImageLayout::default()).then_some(l);
                self.save(cx);
            }
            "Copy link to block" => {
                let link = self
                    .workspace
                    .notion
                    .get(&self.id())
                    .and_then(|link| link.block_url(key))
                    .unwrap_or_else(|| key.link());
                crate::clipboard::write(cx, ClipboardItem::new_string(link));
                self.toasts.post("Link copied");
            }
            "Copy image" => match std::fs::read(path) {
                Ok(data) => {
                    let image = gpui::Image::from_bytes(gpui::ImageFormat::Png, data);
                    crate::clipboard::write(cx, ClipboardItem::new_image(&image));
                    self.toasts.post("Image copied");
                }
                Err(_) => {
                    self.toasts.post("Could not read image");
                }
            },
            "Replace" if !self.workspace.notion.contains_key(&self.id()) => {
                self.replace_picture(key, w, cx);
            }
            "Show in folder" => cx.reveal_path(&path),
            "Download" => {
                let picker = cx.prompt_for_new_path(
                    &std::env::home_dir().unwrap_or_default(),
                    Some("image.png"),
                );
                cx.spawn_in(w, async move |this, cx| {
                    let Ok(result) = picker.await else {
                        return;
                    };
                    let Some(result) = result.transpose() else {
                        return;
                    };
                    let saved = result.and_then(|dest| {
                        let mut from = std::fs::File::open(path)?;
                        let mut to = std::fs::File::create_new(dest)?;
                        std::io::copy(&mut from, &mut to)?;
                        Ok(())
                    });
                    let _ = this.update(cx, |s, cx| {
                        s.toasts.post(if saved.is_ok() {
                            "Image downloaded"
                        } else {
                            "Could not save image. Choose a new file name."
                        });
                        cx.notify();
                    });
                })
                .detach();
            }
            "Block actions" => self.open_block_menu(i, pos, w, cx),
            "Delete" | "Duplicate" => self.apply_block_action(i + 1, name, w, cx),
            _ => {}
        }
    }
    pub(super) fn picture_overlay(&self, w: &Window, cx: &mut Context<Self>) -> Option<Div> {
        let (key, mode, pos) = self.pictures.panel?;
        let i = self.image_index(key)?;
        let b = &self.page().blocks[i];
        let pic = b.image.as_ref()?;
        let path = crate::emoji::local_path(&pic.path)?;
        let layout = b.image_layout.unwrap_or_default();
        let vw = f32::from(w.viewport_size().width);
        let vh = f32::from(w.viewport_size().height);
        let layer = div().absolute().inset_0().occlude().child(
            div().absolute().inset_0().occlude().on_mouse_down(
                MouseButton::Left,
                cx.listener(|s, _, _, cx| {
                    s.pictures.panel = None;
                    s.pictures.drag = None;
                    cx.stop_propagation();
                    cx.notify()
                }),
            ),
        );
        if matches!(mode, Panel::More | Panel::Align) {
            let (content, width, height) = if mode == Panel::Align {
                let selected = layout
                    .align
                    .unwrap_or(if b.level > 0 { Left } else { Center });
                (
                    actions(
                        key,
                        &["Left", "|", "Center", "|", "Right"],
                        Some(selected),
                        cx,
                    ),
                    86.,
                    28.,
                )
            } else {
                let mut options = vec![
                    "Expand",
                    "Download",
                    "Copy image",
                    "Copy link to block",
                    "Show in folder",
                ];
                if !self.page().locked {
                    options.extend([
                        "",
                        "Comment",
                        "Align",
                        "Caption",
                        "Crop",
                        "Reset image",
                        "",
                        "Block actions",
                    ]);
                    if !self.workspace.notion.contains_key(&self.id()) {
                        options.extend(["Replace", "Duplicate", "Delete"]);
                    }
                }
                let mut height = 8.;
                let mut list = menu().occlude().text_color(rgb(TEXT));
                for name in options {
                    if name.is_empty() {
                        list = list.child(div().my(px(4.)).h(px(1.)).bg(rgb(PRIMARY_BORDER)));
                        height += 9.;
                        continue;
                    }
                    height += 28.;
                    list = list.child(
                        button(format!("picture-{name}"))
                            .flex_none()
                            .child(glyph(name))
                            .child(name)
                            .when(name == "Delete", |e| e.text_color(rgb(0xeb5757)))
                            .on_click(cx.listener(move |s, e: &ClickEvent, w, cx| {
                                cx.stop_propagation();
                                s.picture_action(key, name, e.position(), w, cx)
                            })),
                    );
                }
                (
                    div()
                        .shadow(popup_shadow())
                        .rounded(px(POPUP_RADIUS))
                        .child(
                            div()
                                .id("picture-more-scroll")
                                .occlude()
                                .max_h(px((vh - 16.).max(32.)))
                                .overflow_y_scroll()
                                .child(list),
                        ),
                    215.,
                    height,
                )
            };
            let x = (f32::from(pos.x)
                - if mode == Panel::Align {
                    width / 2.
                } else {
                    width - 16.
                })
            .clamp(6., (vw - width - 6.).max(6.));
            let y = f32::from(pos.y);
            let y = if y + 20. + height > vh - 6. {
                y - 20. - height
            } else {
                y + 20.
            };
            return Some(
                layer.child(
                    content
                        .occlude()
                        .absolute()
                        .w(px(width))
                        .left(px(x))
                        .top(px(y.max(6.))),
                ),
            );
        }
        let sw = pic.width.max(1) as f32;
        let sh = pic.height.max(1) as f32;
        let scale = ((vw - 84.).max(1.) / sw).min((vh - 146.).max(1.) / sh);
        let (width, height) = (sw * scale, sh * scale);
        let mut layer = layer.bg(gpui::rgba(0x000000ce));
        if mode == Panel::Expand {
            let z = if self.pictures.zoom { 2. } else { 1. };
            let mut picture = img(path)
                .object_fit(ObjectFit::Contain)
                .w(px(width * z))
                .h(px(height * z))
                .flex_none();
            picture = picture.cursor_pointer();
            let view = div()
                .absolute()
                .inset(px(38.))
                .id("expanded-picture")
                .overflow_scroll()
                .child(
                    row()
                        .min_w_full()
                        .min_h_full()
                        .w(px(width * z))
                        .h(px(height * z))
                        .justify_center()
                        .child(
                            div()
                                .id("zoom-image")
                                .occlude()
                                .on_click(cx.listener(|s, _, _, cx| {
                                    s.pictures.zoom = !s.pictures.zoom;
                                    cx.notify()
                                }))
                                .child(picture),
                        ),
                );
            return Some(
                layer.child(view).child(
                    strip()
                        .occlude()
                        .absolute()
                        .right(px(12.))
                        .top(px(10.))
                        .child(
                            button("zoom")
                                .child(if self.pictures.zoom {
                                    "Zoom out"
                                } else {
                                    "Zoom in"
                                })
                                .on_click(cx.listener(|s, _, _, cx| {
                                    s.pictures.zoom = !s.pictures.zoom;
                                    cx.notify()
                                })),
                        )
                        .child(button("save-original").child(glyph("Download")).on_click(
                            cx.listener(move |s, _, w, cx| {
                                s.picture_action(key, "Download", pos, w, cx)
                            }),
                        ))
                        .child(button("close-picture").child(glyph("Close")).on_click(
                            cx.listener(|s, _, _, cx| {
                                s.pictures.panel = None;
                                cx.notify();
                            }),
                        )),
                ),
            );
        }
        let [x, y, r, bottom] = self.pictures.crop;
        let mut frame = div()
            .absolute()
            .left(px((vw - width) * 0.5))
            .top(px((vh - height) * 0.5 - 22.))
            .w(px(width))
            .h(px(height))
            .occlude()
            .child(photo(&self.media, path, width, height, FULL));
        for (a, b, c, d) in [
            (0., 0., 1., y),
            (0., bottom, 1., 1.),
            (0., y, x, bottom),
            (r, y, 1., bottom),
        ] {
            frame = frame.child(
                div()
                    .absolute()
                    .left(px(a * width))
                    .top(px(b * height))
                    .w(px((c - a) * width))
                    .h(px((d - b) * height))
                    .bg(gpui::rgba(0x00000099)),
            );
        }
        let mut selection = div()
            .absolute()
            .left(px(x * width))
            .top(px(y * height))
            .w(px((r - x) * width))
            .h(px((bottom - y) * height))
            .border_1()
            .border_color(gpui::rgb(0xffffff))
            .cursor(CursorStyle::OpenHand)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |s, e: &MouseDownEvent, _, cx| {
                    s.pictures.drag =
                        Some(Drag::Crop(e.position, s.pictures.crop, width, height, 0, 0));
                    cx.stop_propagation();
                }),
            );
        for f in [0.33333, 0.66667] {
            selection = selection
                .child(
                    div()
                        .absolute()
                        .top(relative(f))
                        .w_full()
                        .h(px(1.))
                        .bg(gpui::rgba(0xffffff66)),
                )
                .child(
                    div()
                        .absolute()
                        .left(relative(f))
                        .h_full()
                        .w(px(1.))
                        .bg(gpui::rgba(0xffffff66)),
                );
        }
        frame = frame.child(selection);
        for (h, a) in [(-1, x), (0, (x + r) / 2.), (1, r)] {
            for (v, b) in [(-1, y), (0, (y + bottom) / 2.), (1, bottom)] {
                if h == 0 && v == 0 {
                    continue;
                }
                frame = frame.child(
                    div()
                        .absolute()
                        .occlude()
                        .size(px(12.))
                        .rounded(px(3.))
                        .shadow_sm()
                        .bg(gpui::rgb(0xffffff))
                        .left(px(a * width - 6.))
                        .top(px(b * height - 6.))
                        .cursor(if h == 0 {
                            CursorStyle::ResizeUpDown
                        } else if v == 0 {
                            CursorStyle::ResizeLeftRight
                        } else {
                            CursorStyle::Crosshair
                        })
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |s, e: &MouseDownEvent, _, cx| {
                                s.pictures.drag = Some(Drag::Crop(
                                    e.position,
                                    s.pictures.crop,
                                    width,
                                    height,
                                    h,
                                    v,
                                ));
                                cx.stop_propagation();
                            }),
                        ),
                );
            }
        }
        layer = layer.child(frame);
        Some(
            layer.child(
                strip()
                    .occlude()
                    .absolute()
                    .bottom(px(22.))
                    .left(px((vw - 204.) / 2.))
                    .gap(px(6.))
                    .child(
                        button("reset")
                            .child("Reset")
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.pictures.crop = FULL;
                                cx.notify()
                            })),
                    )
                    .child(
                        button("cancel")
                            .child("Cancel")
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.pictures.panel = None;
                                cx.notify()
                            })),
                    )
                    .child(
                        button("done")
                            .bg(rgb(BLUE))
                            .text_color(gpui::rgb(0xffffff))
                            .child("Done")
                            .on_click(cx.listener(move |s, _, w, cx| {
                                s.picture_action(key, "Done", pos, w, cx)
                            })),
                    ),
            ),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[core::prelude::v1::test]
    fn size_and_position_respect_parent_and_crop() {
        let p = Picture {
            path: String::new(),
            width: 400,
            height: 200,
        };
        let mut layout = ImageLayout::default();
        assert!(matches!(
            geometry(&p, layout, 700., false),
            (400., 200., Center)
        ));
        assert!(matches!(
            geometry(&p, layout, 240., true),
            (240., 120., Left)
        ));
        layout.align = Some(Right);
        layout.crop = Some([0.25, 0., 0.75, 1.]);
        layout.width = Some(500.);
        assert!(matches!(
            geometry(&p, layout, 150., true),
            (150., 150., Right)
        ));
    }
    #[core::prelude::v1::test]
    fn crop_cannot_flip_or_leave_picture() {
        let r = adjust(FULL, 3., -3., -1, 1);
        assert_eq!(r, [0.98, 0., 1., 0.02]);
        assert_eq!(
            adjust([0.25, 0.25, 0.75, 0.75], -2., 2., 0, 0),
            [0., 0.5, 0.5, 1.]
        );
    }
    #[core::prelude::v1::test]
    fn progress_eases_without_inventing_bytes() {
        assert_eq!(smooth(0., 0.), 0.);
        assert_eq!(smooth(0., 100.), 2.);
        assert_eq!(smooth(99.8, 100.), 100.);
    }
}
