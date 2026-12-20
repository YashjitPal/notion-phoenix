//! Block equations use display math. Inline formula objects have a single UTF-8 caret stop. TeX stays in the
//! annotation so editing, history and Markdown retain the original expression.
use super::*;
use ratex_types::{color::Color, math_style::MathStyle};
use std::{cell::RefCell, collections::HashMap, sync::Arc};

const TOKEN: &str = "\u{fffc}";
type Images = HashMap<(String, u32, bool, bool), Arc<RenderImage>>;
thread_local! { static IMAGES: RefCell<Images> = RefCell::new(Images::new()); }

fn raster(formula: &str, pixels: u32, block: bool) -> Result<Arc<RenderImage>, String> {
    let key = (formula.to_owned(), pixels, crate::theme::is_light(), block);
    if let Some(image) = IMAGES.with(|c| c.borrow().get(&key).cloned()) {
        return Ok(image);
    }
    let ink = rgb(TEXT);
    let nodes = ratex_parser::parse(formula).map_err(|error| error.to_string())?;
    let layout = ratex_layout::layout(
        &nodes,
        &ratex_layout::LayoutOptions {
            style: if block {
                MathStyle::Display
            } else {
                MathStyle::Text
            },
            color: Color::rgb(ink.r, ink.g, ink.b),
            ..Default::default()
        },
    );
    ratex_layout::validate_layout(&layout)?;
    let display = ratex_layout::to_display_list(&layout);
    let png = ratex_render::render_to_png(
        &display,
        &ratex_render::RenderOptions {
            font_size: pixels as f32,
            padding: 1.,
            background_color: Color::new(0., 0., 0., 0.),
            ..Default::default()
        },
    )?;
    let image = image::load_from_memory_with_format(&png, image::ImageFormat::Png)
        .map_err(|e| e.to_string())?
        .into_rgba8();
    let size = image.as_raw().len();
    let texture = effects::texture(image);
    if size <= 512 * 1024 {
        IMAGES.with(|c| {
            let mut cache = c.borrow_mut();
            if cache.len() >= 128 {
                cache.clear();
            }
            cache.insert(key, texture.clone());
        });
    }
    Ok(texture)
}

pub(crate) struct Object {
    pub start: usize,
    pub width: Pixels,
    image: Arc<RenderImage>,
    size: Size<Pixels>,
}
impl Object {
    pub fn paint(&self, layout: &TextLayout, w: &mut Window) {
        let Some(at) = layout.position_for_index(self.start) else {
            return;
        };
        let scale = w.scale_factor();
        let origin = point(
            at.x + (self.width - self.size.width) / 2.,
            at.y + (layout.line_height() - self.size.height) / 2.,
        )
        .map(|v| px((f32::from(v) * scale).round() / scale));
        let b = Bounds::new(origin, self.size);
        if b.intersects(&w.content_mask().bounds) {
            let _ = w.paint_image(b, b, Default::default(), self.image.clone(), 0, false);
        }
    }
}
pub(crate) fn objects(marks: &crate::rich_text::Marks, text: &str, w: &Window) -> Vec<Object> {
    let scale = w.scale_factor();
    let em = w.text_style().font_size.to_pixels(w.rem_size());
    let pixels = (f32::from(em) * scale).round() as u32;
    marks
        .equations()
        .filter_map(|(start, value)| {
            if !text.get(start..)?.starts_with(TOKEN) {
                return None;
            }
            let image = raster(value, pixels, false).ok()?;
            let natural = image.size(0).map(|n| px(n.0 as f32 / scale));
            let factor = (f32::from(w.line_height()) / f32::from(natural.height)).min(1.);
            let size = natural.map(|v| v * factor);
            Some(Object {
                start,
                width: size.width + px(2.),
                image,
                size,
            })
        })
        .collect()
}

pub(crate) struct Equation {
    pub field: Option<usize>,
    pub input: Entity<TextInput>,
    pub panel: ScrollHandle,
    pub done: ScrollHandle,
    pub layer: PopupLayer<usize>,
    pub error: Option<String>,
    origin: Bounds<Pixels>,
    editing: bool,
    pub(crate) block: bool,
}
impl Equation {
    pub fn new(w: &mut Window, cx: &mut Context<Nori>) -> Self {
        let input = cx.new(|cx| TextInput::new(String::new(), EQ_HINT, true, cx));
        cx.subscribe_in(&input, w, |s, _, event, w, cx| {
            if s.equation.field.is_none() {
                return;
            }
            match event {
                Edit::Change => {
                    s.validate_equation(w, cx);
                    if s.equation.block {
                        s.sync_equation_block(w, cx);
                    }
                }
                Edit::Submit => s.finish_equation(true, w, cx),
                _ => {}
            }
        })
        .detach();
        Self {
            field: None,
            input,
            panel: Default::default(),
            done: Default::default(),
            layer: Default::default(),
            error: None,
            origin: Bounds::default(),
            editing: false,
            block: false,
        }
    }
}
impl Nori {
    pub(crate) fn open_equation(
        &mut self,
        i: usize,
        start: Option<usize>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_inline_at(i, start, None, w, cx);
    }
    pub(super) fn open_inline_at(
        &mut self,
        i: usize,
        start: Option<usize>,
        origin: Option<Bounds<Pixels>>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if i == 0
            || i >= self.fields.len()
            || self.page().locked
            || self.editor_state.multi.is_some()
        {
            return;
        }
        let field = self.format_field(i).clone();
        if let Some(at) = start {
            field.update(cx, |q, cx| q.select(at..at + TOKEN.len(), w, cx));
        }
        let q = field.read(cx);
        let span = q.selected_range.clone();
        let text = &q.content[span.clone()];
        let existing = (text == TOKEN)
            .then(|| q.marks.style_at(span.start).equation)
            .flatten();
        if existing.is_none() && text.contains(TOKEN) {
            return;
        }
        self.equation.editing = existing.is_some();
        let value = existing.unwrap_or_else(|| text.to_owned());
        let Some(anchor) = q.command_bounds(span.start).or(origin) else {
            return;
        };
        let end = q.comment_origin().unwrap_or(anchor.bottom_center());
        self.equation.origin = Bounds::new(
            point(end.x, anchor.top()),
            size(px(0.), end.y - anchor.top()),
        );
        self.start_equation(i, value, false, w, cx);
    }
    pub(super) fn open_block_equation(&mut self, i: usize, w: &mut Window, cx: &mut Context<Self>) {
        if self.page().locked
            || i == 0
            || self
                .page()
                .blocks
                .get(i - 1)
                .is_none_or(|b| b.kind != Kind::Equation)
        {
            return;
        }
        let value = self.page().blocks[i - 1].text.clone();
        self.equation.editing = true;
        self.start_equation(i, value, true, w, cx);
        cx.on_next_frame(w, |_, _, cx| cx.notify());
    }
    fn start_equation(
        &mut self,
        i: usize,
        value: String,
        block: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.editor_state.bar.hide();
        self.equation.block = block;
        self.equation.field = Some(i);
        self.equation.input.update(cx, |input, cx| {
            input.composer = true;
            input.newline_on_enter = false;
            input.placeholder(if block { EQ_BLOCK_HINT } else { EQ_HINT });
            input.set(value, w, cx);
            input.select(0..input.content.len(), w, cx);
        });
        self.validate_equation(w, cx);
    }
    fn sync_equation_block(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(i) = self.equation.field else {
            return;
        };
        if self.page().locked
            || self
                .page()
                .blocks
                .get(i - 1)
                .is_none_or(|b| b.kind != Kind::Equation)
        {
            return;
        }
        let value = self.equation.input.read(cx).content.to_string();
        if self.page().blocks[i - 1].text == value {
            return;
        }
        self.fields[i].update(cx, |q, cx| q.set(value.clone(), w, cx));
        self.page_mut().blocks[i - 1].text = value;
        self.page_mut().mark_edited();
        self.save(cx);
    }
    pub(super) fn equation_block(
        &self,
        i: usize,
        b: &Block,
        font: f32,
        editable: bool,
        w: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let el = row()
            .id(("equation-block", i))
            .flex_1()
            .min_w_0()
            .rounded(px(TEX_RADIUS))
            .when(editable, |el| {
                el.cursor_pointer()
                    .hover(|el| el.bg(rgb(HOVER)))
                    .on_click(cx.listener(move |s, _, w, cx| s.open_block_equation(i + 1, w, cx)))
            });
        let formula = b.text.trim();
        if formula.is_empty() {
            return el
                .p(px(TEX_EMPTY_PAD))
                .pr(px(TEX_EMPTY_END))
                .text_size(px(TEX_EMPTY_FONT))
                .text_color(rgb(LABEL))
                .bg(gpui::rgba(if crate::theme::is_light() {
                    TEX_LIGHT_BG
                } else {
                    TEX_DARK_BG
                }))
                .gap(px(TEX_GAP))
                .child(icon("tex-empty", TEX_ICON))
                .child(TEX_HINT);
        }
        let scale = w.scale_factor();
        let el = el.px(px(TEX_X)).py(px(TEX_Y)).overflow_x_scroll();
        match raster(formula, (font * scale).round() as u32, true) {
            Ok(image) => {
                let size = image.size(0).map(|n| px(n.0 as f32 / scale));
                el.child(div().flex_1())
                    .child(img(image).w(size.width).h(size.height).flex_shrink_0())
                    .child(div().flex_1())
            }
            Err(_) => el
                .text_color(gpui::rgba(0xeb5757cc))
                .child(formula.to_owned()),
        }
    }
    fn validate_equation(&mut self, w: &Window, cx: &mut Context<Self>) {
        let q = self.equation.input.read(cx).content.trim();
        self.equation.error = if q.is_empty() {
            None
        } else {
            raster(
                q,
                (EQ_FONT * w.scale_factor()).round() as u32,
                self.equation.block,
            )
            .err()
        };
        cx.notify();
    }
    pub(crate) fn finish_equation(&mut self, submit: bool, w: &mut Window, cx: &mut Context<Self>) {
        if submit && self.equation.error.is_some() {
            return;
        }
        let Some(i) = self.equation.field.take() else {
            return;
        };
        if i >= self.fields.len() {
            return;
        }
        if self.equation.block {
            self.equation.block = false;
            if submit && self.page().blocks.get(i).is_some_and(|b| b.kind.editable()) {
                self.focus_field(i + 1, 0, w, cx);
            } else {
                w.blur(cx);
            }
            cx.notify();
            return;
        }
        let field = self.format_field(i).clone();
        let value = self.equation.input.read(cx).content.trim().to_owned();
        if submit && !self.page().locked && (!value.is_empty() || self.equation.editing) {
            let text = if value.is_empty() { "" } else { TOKEN };
            let before = field.read(cx).selected_range.clone();
            field.update(cx, |q, cx| {
                q.replace_object(text, (!value.is_empty()).then_some(value), w, cx);
                let end = q.selected_range.end;
                q.select(end..end, w, cx);
            });
            if let Some(at) = self.tables.rich.filter(|at| at.block + 1 == i) {
                self.sync_cell(at, false, cx);
            } else {
                self.editor_state.previous = Some((i, before));
                let block = &mut self.page_mut().blocks[i - 1];
                block.text = field.read(cx).content.to_string();
                block.marks = field.read(cx).marks.clone();
                self.page_mut().mark_edited();
                self.save(cx);
            }
        } else {
            field.read(cx).focus_handle(cx).focus(w, cx);
            self.selection_changed(i, w, cx);
        }
        cx.notify();
    }
    pub(super) fn equation_popup(&mut self, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let eq = &mut self.equation;
        if eq.block
            && let Some(mut anchor) = self.scroll.bounds_for_item(eq.field.unwrap() + 1)
        {
            anchor.origin += self.scroll.offset();
            eq.origin = anchor;
        }
        let frame = eq.layer.frame(eq.field.unwrap(), w, cx);
        let done = button("submit-equation")
            .track_scroll(&eq.done)
            .bg(rgb(BLUE))
            .text_color(gpui::rgb(0xffffff))
            .child(EQ_DONE)
            .child(icon("wrap", ICON_SM).text_color(gpui::rgb(0xffffff)))
            .when(eq.error.is_some(), |el| {
                el.opacity(0.5).cursor(CursorStyle::OperationNotAllowed)
            })
            .on_click(cx.listener(|s, _, w, cx| s.finish_equation(true, w, cx)));
        let panel = menu()
            .id("equation-panel")
            .occlude()
            .track_scroll(&eq.panel)
            .w(px(EQ_WIDTH))
            .max_w(w.viewport_size().width - px(2. * MENU_PAD))
            .p_0()
            .overflow_hidden()
            .child(
                row()
                    .items_start()
                    .gap(px(EQ_GAP))
                    .px(px(EQ_PAD_X))
                    .py(px(EQ_PAD_Y))
                    .child(
                        div()
                            .id("tex-input")
                            .flex_1()
                            .min_w_0()
                            .font_family("Consolas")
                            .text_size(px(EQ_FONT))
                            .line_height(px(EQ_FONT * 1.5))
                            .when(eq.block, |el| el.min_h(px(EQ_BLOCK_MIN)))
                            .max_h(w.viewport_size().height * (EQ_VH / 100.))
                            .overflow_y_scroll()
                            .child(eq.input.clone()),
                    )
                    .child(done),
            )
            .when_some(eq.error.clone(), |el, error| {
                el.child(
                    column()
                        .border_t_1()
                        .border_color(crate::theme::border())
                        .py(px(EQ_PAD_Y))
                        .px(px(EQ_PAD_X))
                        .text_size(px(EQ_ERROR_FONT))
                        .text_color(gpui::rgba(0xeb5757cc))
                        .child(format!("{EQ_INVALID} {error}"))
                        .child(
                            div()
                                .id("math-help")
                                .underline()
                                .cursor_pointer()
                                .child(EQ_HELP)
                                .on_click(|_, _, cx| cx.open_url(EQ_HELP_URL)),
                        ),
                )
            });
        div()
            .absolute()
            .inset_0()
            .child(
                div()
                    .id("dismiss-equation")
                    .absolute()
                    .inset_0()
                    .occlude()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|s, _, w, cx| s.finish_equation(false, w, cx)),
                    ),
            )
            .child(
                anchored()
                    .attach(eq.origin, Anchor::BottomCenter)
                    .anchor(Anchor::TopCenter)
                    .offset(point(px(0.), px(EQ_ORIGIN_GAP)))
                    .snap_to_window_with_margin(px(MENU_PAD))
                    .child(
                        eq.layer
                            .wrap(panel, Origin::Vertical(eq.origin.center().y), frame),
                    ),
            )
    }
}
