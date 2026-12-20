//! The page rail and the inline table resolve links from the same heading order.
use super::*;

#[derive(Clone, Copy, Debug)]
pub(super) struct Entry {
    pub(super) index: usize,
    level: usize,
}

pub(super) fn entries(blocks: &[Block]) -> Vec<Entry> {
    let mut items = Vec::new();
    let mut parents = Vec::new();
    let mut ranks = 0u8;
    for (index, b) in blocks.iter().enumerate() {
        parents.truncate(usize::from(b.level));
        let include = parents.last().copied().unwrap_or(true);
        parents.push(include && (b.kind == Kind::Callout || b.structural()));
        if !include {
            continue;
        }
        let Some(rank) = TOC_RANKS.iter().position(|kind| *kind == b.kind) else {
            continue;
        };
        // Count distinct preceding shallower ranks. A new root starts a fresh set.
        let earlier = ranks & ((1u8 << rank) - 1);
        if earlier == 0 {
            ranks = 0;
        }
        ranks |= 1 << rank;
        items.push(Entry {
            index,
            level: earlier.count_ones() as usize,
        });
    }
    items
}

fn link(item: Entry, cx: &mut Context<Nori>) -> Stateful<Div> {
    div()
        .id(("heading-link", item.index))
        .cursor_pointer()
        .flex_shrink_0()
        .on_click(cx.listener(move |s, e: &ClickEvent, w, cx| {
            if s.trash_preview().is_some() {
                return;
            }
            let Some(b) = s.page().blocks.get(item.index) else {
                return;
            };
            if e.modifiers().control {
                s.visit_block(b.key, true, w, cx);
            } else {
                s.scroll.scroll_to_top_of_item(item.index + 2);
                cx.notify();
            }
        }))
}

fn label(p: &Page, item: Entry) -> String {
    let block = &p.blocks[item.index];
    block.marks.plain_text(&block.text).into_owned()
}

pub(super) fn inline(p: &Page, items: &[Entry], cx: &mut Context<Nori>) -> Div {
    let body = column()
        .flex_1()
        .min_w_0()
        .text_size(px(TOC_BLOCK_FONT))
        .line_height(px(TOC_BLOCK_LINE * TOC_BLOCK_FONT))
        .px(px(CAPTION_BLOCK_PAD_X));
    if items.is_empty() {
        let (before, rest) = TOC_HINT.split_once("<linktohelpbutton>").unwrap();
        let (help, after) = rest.split_once("</linktohelpbutton>").unwrap();
        return body
            .py(px(CAPTION_BLOCK_PAD_Y))
            .text_color(rgb(MUTED))
            .child(
                row()
                    .flex_wrap()
                    .child(before)
                    .child(
                        div()
                            .id("toc-help")
                            .underline()
                            .cursor_pointer()
                            .child(help)
                            .on_click(|_, _, cx| cx.open_url(TOC_HELP)),
                    )
                    .child(after),
            );
    }
    body.children(items.iter().map(|&item| {
        link(item, cx)
            .flex()
            .items_start()
            .pt(px(TOC_BLOCK_FACTOR * CAPTION_BLOCK_PAD_Y))
            .pb(px(TOC_BLOCK_FACTOR * CAPTION_BLOCK_PAD_Y - TOC_UNDERLINE))
            .ml(px(TOC_BLOCK_INDENT * item.level as f32))
            .hover(|el| el.bg(rgb(HOVER)))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .border_b(px(TOC_UNDERLINE))
                    .border_color(crate::theme::border())
                    .child(label(p, item)),
            )
    }))
}

// Interpolate translucent theme colors in premultiplied space.
pub(super) fn interpolate(from: gpui::Rgba, to: gpui::Rgba, t: f32) -> gpui::Rgba {
    let left = from.a * (1. - t);
    let right = to.a * t;
    let a = left + right;
    let channel = |x: f32, y: f32| (x * left + y * right) / a.max(f32::EPSILON);
    gpui::Rgba {
        r: channel(from.r, to.r),
        g: channel(from.g, to.g),
        b: channel(from.b, to.b),
        a,
    }
}

#[derive(Default)]
pub(crate) struct Outline {
    pub(crate) rail: ScrollHandle,
    pub(crate) panel: ScrollHandle,
    pub(crate) active: Option<usize>,
    pub(crate) expanded: bool,
    pub(super) selection: Option<crate::selection::Selection>,
    transition: Tween,
    ticks: Vec<Tween>,
    names: Vec<Tween>,
    marker: ScrollHandle,
}

impl Outline {
    pub(super) fn render(
        &mut self,
        items: &[Entry],
        p: &Page,
        scroll: &ScrollHandle,
        w: &mut Window,
        cx: &mut Context<Nori>,
    ) -> Stateful<Div> {
        let viewport = scroll.bounds();
        if viewport.size.height == px(0.) {
            w.request_animation_frame();
        }
        // The outline belongs to the viewport. Only its active heading follows the page.
        let height = f32::from(viewport.size.height);
        let y = if height > 0. {
            {
                let cover = if p.cover.is_empty() {
                    0.
                } else {
                    ((f32::from(w.viewport_size().height) - tab_height(w)) * PAGE_COVER_VH / 100.)
                        .max(PAGE_EMOJI)
                        + super::header::page_icon_metrics(&p.icon).0
                        + 14.
                };
                (height / TOC_TARGET_DIVISOR)
                    .clamp(TOC_OFFSET, TOC_MIN_TOP)
                    .max(cover.min(height * 0.6))
            }
        } else {
            TOC_FALLBACK
        };
        let available = (height - y - TOC_BOTTOM.min(height / TOC_TARGET_DIVISOR)).max(0.);
        let target = viewport.top() + viewport.size.height / TOC_TARGET_DIVISOR;
        let offset = scroll.offset().y;
        let selected = self.selection.and_then(|selection| {
            let ((a, _), (b, _)) = selection.ordered();
            items.iter().position(|item| {
                (a..=b).contains(&(item.index + 1))
                    && scroll
                        .bounds_for_item(item.index + 2)
                        .is_some_and(|mut rect| {
                            rect.origin += scroll.offset();
                            rect.intersects(&viewport)
                        })
            })
        });
        let active = selected.or_else(|| {
            items
                .iter()
                .enumerate()
                .filter_map(|(pos, item)| {
                    let bounds = scroll.bounds_for_item(item.index + 2)?;
                    Some((pos, f32::from(bounds.center().y + offset - target).abs()))
                })
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(i, _)| i)
        });
        if active != self.active {
            self.active = active;
            if let Some(i) = active {
                self.marker.scroll_to_item(i);
                if !self.expanded {
                    self.panel.scroll_to_item(i);
                }
            }
        }
        let t = self
            .transition
            .animate(if self.expanded { 1. } else { 0. }, TOC_MS, w, cx);
        let light = crate::theme::is_light();
        let accent = gpui::rgb(if light {
            TOC_LIGHT_ACTIVE
        } else {
            TOC_DARK_ACTIVE
        });
        let dim = gpui::rgba(if light { TOC_LIGHT_BG } else { TOC_DARK_BG });
        let hover = gpui::rgba(if light {
            TAB_LIGHT_HOVER
        } else {
            TAB_DARK_HOVER
        });
        self.ticks.resize_with(items.len(), Tween::default);
        self.names.resize_with(items.len(), Tween::default);
        let mut host = column()
            .absolute()
            .id("page-outline")
            .right_0()
            .top(px(y))
            .items_end()
            .occlude()
            .on_hover(cx.listener(|s, over: &bool, _, cx| {
                if s.outline.expanded != *over {
                    s.outline.expanded = *over;
                    if *over && let Some(i) = s.outline.active {
                        s.outline.panel.scroll_to_item(i);
                    }
                    cx.notify();
                }
            }));
        let height =
            (items.len() as f32 * (TOC_LINE_H + TOC_GAP) - TOC_GAP + TOC_PAD + TOC_RAIL_BOTTOM)
                .min(available.min(TOC_MAX));
        let rail = column()
            .id("outline-rail")
            .track_scroll(&self.rail)
            .w(px(TOC_RAIL))
            .h(px(height))
            .pr(px(TOC_END))
            .pb(px(TOC_RAIL_BOTTOM))
            .opacity(1. - t)
            .items_center()
            .child(
                column()
                    .id("outline-ticks")
                    .track_scroll(&self.marker)
                    .overflow_y_scroll()
                    .min_h_0()
                    .pl(px(TOC_START))
                    .pb(px(TOC_PAD))
                    .gap(px(TOC_GAP))
                    .children(items.iter().enumerate().map(|(i, item)| {
                        let amount = self.ticks[i].animate(
                            if active == Some(i) { 1. } else { 0. },
                            TOC_MARK_MS,
                            w,
                            cx,
                        );
                        let pad = item.level as f32 * TOC_STEP;
                        div()
                            .flex_shrink_0()
                            .h(px(TOC_LINE_H))
                            .w(px(TOC_LINE_W - pad))
                            .ml(px(pad))
                            .rounded(px(TOC_MARK_RADIUS))
                            .bg(interpolate(dim, accent, amount))
                            .when(!light && amount > 0., |el| {
                                el.shadow(vec![BoxShadow {
                                    offset: point(px(0.), px(0.)),
                                    blur_radius: px(TOC_GLOW * amount),
                                    spread_radius: px(0.),
                                    color: Hsla::from(accent).opacity(amount),
                                    inset: false,
                                }])
                            })
                    })),
            );
        if t <= 0. {
            return host.child(rail);
        }
        let panel = column()
            .id("outline-links")
            .track_scroll(&self.panel)
            .w(px(TOC_WIDTH))
            .max_h(px(available))
            .overflow_y_scroll()
            .rounded(px(TOC_RADIUS))
            .bg(rgb(CANVAS))
            .shadow(popup_shadow())
            .p(px(TOC_INSET))
            .text_size(px(TOC_FONT))
            .line_height(px(TOC_FONT * TOC_LINE))
            .children(items.iter().enumerate().map(|(i, &item)| {
                let selected = active == Some(i);
                let color =
                    self.names[i].animate(if selected { 1. } else { 0. }, TOC_COLOR_MS, w, cx);
                link(item, cx)
                    .p(px(TOC_ITEM_PAD))
                    .rounded(px(TOC_HOVER_RADIUS))
                    .text_color(interpolate(rgb(LABEL), rgb(FONT_SELECTED), color))
                    .hover(move |el| {
                        el.bg(hover)
                            .text_color(rgb(if selected { FONT_SELECTED } else { TEXT }))
                    })
                    .child(
                        div()
                            .ml(px(TOC_INDENT * item.level as f32))
                            .line_clamp(TOC_LINES as usize)
                            .child(label(p, item)),
                    )
            }));
        host = host.child(div().absolute().top(px(-TOC_TOP)).right_0().child(rail));
        host.mt(px(TOC_TOP))
            .w(px(TOC_REGION))
            .pr(px(TOC_MARGIN - (1. - t) * TOC_SHIFT))
            .child(panel.opacity(t))
    }
}

#[cfg(test)]
mod tests {
    use super::{Block, Kind, entries};
    #[test]
    fn heading_levels_follow_the_ranks_in_the_current_section() {
        use Kind::*;
        let blocks = [
            Heading3, Heading3, Heading4, Heading, Heading3, Heading4, Subheading, Heading4,
        ]
        .map(|kind| Block {
            kind,
            ..Default::default()
        });
        assert_eq!(
            entries(&blocks).iter().map(|h| h.level).collect::<Vec<_>>(),
            [0, 0, 1, 0, 1, 2, 1, 3]
        );
    }
    #[test]
    fn traversal_includes_callouts_but_skips_list_descendants() {
        use Kind::*;
        let blocks = [
            (Callout, 0),
            (Heading, 1),
            (Bullet, 1),
            (Heading, 2),
            (Subheading, 1),
            (Heading, 0),
        ]
        .map(|(kind, level)| Block {
            kind,
            level,
            ..Default::default()
        });
        assert_eq!(
            entries(&blocks)
                .iter()
                .map(|h| (h.index, h.level))
                .collect::<Vec<_>>(),
            [(1, 0), (4, 1), (5, 0)]
        );
    }
}
