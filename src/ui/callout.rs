//! Keep one scroll item per block. A quote or callout spans its visible descendants,
//! so the gutter, range selection, drag bounds and search still use block indexes.
use super::*;

const INSET: f32 = CALLOUT_BORDER + CALLOUT_PADDING;
pub(super) const EDGE: f32 = WRAPPER_PAD_Y + INSET;
const STEP: f32 = LIST_COLUMN + TITLE_PAD_X;

struct Frame {
    level: u16,
    index: usize,
    left: f32,
    right: f32,
    quote_ink: Option<u32>,
    icon: f32,
    fill: Option<u32>,
    icon_row: usize,
}

#[derive(Default)]
pub(super) struct Frames(Vec<Frame>);

pub(super) struct Row {
    pub indent: f32,
    pub right: f32,
    pub bottom: f32,
    pub backdrops: Vec<Div>,
    pub closing: Vec<(usize, f32)>,
    pub large: bool,
    pub grip: usize,
    icons: Vec<(usize, f32, f32)>,
}

impl Frames {
    pub fn layout(
        &mut self,
        page: &Page,
        i: usize,
        next: Option<u16>,
        gutter: f32,
        ink: Option<u32>,
        base: u16,
    ) -> Row {
        let block = &page.blocks[i];
        while self.0.last().is_some_and(|f| f.level >= block.level) {
            self.0.pop();
        }
        let (indent, right) = self.0.last().map_or(
            (STEP * f32::from(block.level.saturating_sub(base)), 0.),
            |f| {
                let nested = block.level - f.level - 1;
                if f.quote_ink.is_some() {
                    return (
                        f.left + QUOTE_BORDER + QUOTE_GAP + STEP * f32::from(nested),
                        f.right + QUOTE_GAP,
                    );
                }
                (
                    f.left + INSET + f.icon + BLOCK_PAD_X + STEP * f32::from(nested),
                    f.right + INSET + BLOCK_PAD_X,
                )
            },
        );
        if block.kind.is_frame() {
            let quote = block.kind == Kind::Quote;
            self.0.push(Frame {
                level: block.level,
                index: i,
                left: indent,
                right,
                quote_ink: quote.then_some(ink.unwrap_or(TEXT)),
                icon: if quote || block.callout_symbol().is_empty() {
                    0.
                } else {
                    CALLOUT_ICON
                },
                fill: block.color.and_then(|c| c.fill()),
                icon_row: if quote {
                    usize::MAX
                } else {
                    page.content_index(i)
                },
            });
        }
        let mut bottom = 0.;
        let mut closing = Vec::new();
        let mut grip = i;
        let mut large = false;
        let mut icons = Vec::new();
        let mut backdrops = Vec::with_capacity(self.0.len());
        for f in &self.0 {
            let start = f.index == i;
            let end = next.is_none_or(|level| level <= f.level);
            let outside = bottom;
            if end {
                bottom += if f.quote_ink.is_some() {
                    BLOCK_PAD_Y
                } else {
                    EDGE
                };
                closing.push((f.index, bottom));
            }
            if let Some(color) = f.quote_ink {
                large |= page.blocks[f.index].style == crate::list::BlockStyle::Large;
                let x = gutter + f.left - indent - BLOCK_PAD_X;
                let right_edge = f.right - right - BLOCK_PAD_X;
                if let Some(fill) = f.fill {
                    backdrops.push(
                        div()
                            .absolute()
                            .left(px(x))
                            .right(px(right_edge))
                            .top_0()
                            .bottom(px(outside))
                            .bg(rgb(fill))
                            .when(start, |d| d.rounded_t(px(GRIP_RADIUS)))
                            .when(end, |d| d.rounded_b(px(GRIP_RADIUS))),
                    );
                }
                backdrops.push(
                    div()
                        .absolute()
                        .left(px(x))
                        .top(px(if start { BLOCK_PAD_Y } else { 0. }))
                        .bottom(px(bottom))
                        .w(px(QUOTE_BORDER))
                        .bg(rgb(color)),
                );
                continue;
            }
            // Paint the icon in the first content row, after every frame slice.
            // Otherwise a child background covers its parent's icon and hit area.
            if f.icon_row == i {
                grip = grip.min(f.index);
                if f.icon > 0. {
                    let first = page.blocks.get(f.index + 1).filter(|b| b.level > f.level);
                    let y = icon_offset(first.map(|b| b.kind), page.small)
                        + if start {
                            EDGE
                        } else {
                            -page.blocks[f.index + 1..i]
                                .iter()
                                .map(|b| {
                                    if b.kind == Kind::Quote {
                                        BLOCK_PAD_Y
                                    } else {
                                        EDGE
                                    }
                                })
                                .sum::<f32>()
                        };
                    icons.push((f.index, gutter + f.left - indent + INSET, y));
                }
            }
            let border = if f.fill.is_some() {
                rgba(0)
            } else {
                crate::theme::border()
            };
            let part = div()
                .absolute()
                .left(px(f.left - indent + gutter))
                .right(px(f.right - right))
                .top(px(if start { WRAPPER_PAD_Y } else { 0. }))
                .bottom(px(if end { outside + WRAPPER_PAD_Y } else { 0. }))
                .border_l(px(CALLOUT_BORDER))
                .border_r(px(CALLOUT_BORDER))
                .border_color(border)
                .when(start, |d| {
                    d.border_t(px(CALLOUT_BORDER)).rounded_t(px(CALLOUT_RADIUS))
                })
                .when(end, |d| {
                    d.border_b(px(CALLOUT_BORDER)).rounded_b(px(CALLOUT_RADIUS))
                })
                .when_some(f.fill, |d, fill| d.bg(rgb(fill)));
            backdrops.push(part);
        }
        Row {
            indent,
            right,
            bottom,
            backdrops,
            closing,
            grip,
            large,
            icons,
        }
    }
}

fn icon_offset(first: Option<Kind>, small: bool) -> f32 {
    let pair = match first {
        Some(Kind::Heading) => (CALLOUT_H1, CALLOUT_H1_SMALL),
        Some(Kind::Subheading) => (CALLOUT_H2, CALLOUT_H2_SMALL),
        Some(Kind::Heading3) => (CALLOUT_H3, CALLOUT_H3_SMALL),
        _ => (CALLOUT_Y, CALLOUT_Y_SMALL),
    };
    if small { pair.1 } else { pair.0 }
}

impl Row {
    pub fn paint_icons(
        &self,
        page: &Page,
        handles: &mut std::collections::HashMap<crate::block::BlockId, ScrollHandle>,
        cx: &mut Context<Nori>,
    ) -> Vec<Stateful<Div>> {
        self.icons
            .iter()
            .map(|&(i, x, y)| {
                let block = &page.blocks[i];
                let key = block.key;
                let slot = handles.entry(key).or_default().clone();
                row()
                    .id(("callout-icon", i))
                    .absolute()
                    .top(px(y))
                    .left(px(x))
                    .size(px(CALLOUT_ICON))
                    .justify_center()
                    .track_scroll(&slot)
                    .child(icons::page_symbol(block.callout_symbol(), CALLOUT_ICON))
                    .when(!page.locked, |d| {
                        d.cursor_pointer()
                            .on_mouse_down(MouseButton::Left, |_, w, cx| {
                                w.prevent_default();
                                cx.stop_propagation();
                            })
                            .on_click(cx.listener(move |s, _, w, cx| {
                                cx.stop_propagation();
                                s.pick_callout_icon(key, slot.bounds(), false, w, cx);
                            }))
                    })
            })
            .collect()
    }
}

pub(super) fn content(page: &Page, i: usize, field: Div) -> Div {
    if page.hidden_title(i) {
        return div().h(px(0.));
    }
    if page.blocks[i].kind == Kind::Quote {
        return field.pl(px(QUOTE_BORDER + QUOTE_GAP)).pr(px(QUOTE_GAP));
    }
    let icon = if page.blocks[i].callout_symbol().is_empty() {
        0.
    } else {
        CALLOUT_ICON
    };
    div()
        .flex_1()
        .min_w_0()
        .mx(px(INSET))
        .pl(px(icon))
        .min_h(px(CALLOUT_MIN))
        .child(field.px(px(BLOCK_PAD_X)).py(px(BLOCK_PAD_Y)))
}
