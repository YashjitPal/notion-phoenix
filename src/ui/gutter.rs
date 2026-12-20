use super::*;

// The hover overlay is anchored to the selectable block's border box.
// The title starts inside both the block wrapper and the title padding.
pub(crate) const GUTTER: f32 = INSERT_SIZE + GRIP_WIDTH + GRIP_GAP + BLOCK_PAD_X;

pub(super) struct Metrics {
    pub top: f32,
    pub bottom: f32,
    pub grip_top: f32,
    pub extra_left: f32,
    pub heading: Option<f32>,
}

fn is_list(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Bullet | Kind::Numbered | Kind::Todo(_) | Kind::Toggle(_)
    )
}
impl Metrics {
    pub fn for_block(page: &Page, i: usize) -> Self {
        let b = &page.blocks[i];
        let small = f32::from(page.small);
        let heading = match b.kind {
            Kind::Heading => Some((H1_EM, H1_TOP, H1_GRIP)),
            Kind::Subheading => Some((H2_EM, H2_TOP, H2_GRIP)),
            Kind::Heading3 => Some((H3_EM, H3_TOP, H3_GRIP)),
            Kind::Heading4 => Some((H4_EM, H4_TOP, H4_GRIP)),
            _ => None,
        };
        let parent = if b.level > 0 {
            page.blocks[..i].iter().rev().find(|p| p.level < b.level)
        } else {
            None
        };
        let extra_left = if parent.is_some_and(|p| p.kind == Kind::Quote) {
            QUOTE_BORDER + QUOTE_GAP + CAPTION_BLOCK_PAD_X
        } else {
            0.
        };
        let mut m = Self {
            top: BLOCK_PAD_Y,
            bottom: BLOCK_PAD_Y,
            grip_top: BLOCK_PAD_Y,
            extra_left,
            heading: None,
        };
        if let Some((em, top, (offset, shrink))) = heading {
            let top = if parent.is_some_and(|p| p.kind == Kind::Callout)
                && page.blocks[i - 1].level < b.level
            {
                WRAPPER_PAD_Y
            } else {
                top
            };
            m.top = top + TITLE_PAD_Y;
            m.bottom = WRAPPER_PAD_Y + TITLE_PAD_Y;
            m.grip_top = top + offset - shrink * small;
            m.heading = Some(em);
        } else if is_list(b.kind) || b.kind.is_page() {
            let related = |other: &Block| {
                other.level == b.level
                    && (is_list(b.kind) && is_list(other.kind)
                        || b.kind.is_page() && other.kind.is_page())
            };
            let prev = page.previous_sibling(i);
            let next = page.blocks.get(page.tree_end(i));
            let nested = parent.is_some_and(|p| is_list(p.kind));
            let wrapper_top = if nested && prev.is_none() {
                0.25
            } else if prev.is_some_and(|j| related(&page.blocks[j])) {
                0.125
            } else {
                0.75
            };
            let wrapper_bottom = if nested && next.is_none_or(|n| n.level < b.level) {
                0.
            } else if next.is_some_and(related) {
                0.125
            } else {
                0.75
            };
            m.top = (wrapper_top + 0.25) * BLOCK_PAD_Y;
            m.bottom = (wrapper_bottom + 0.25) * BLOCK_PAD_Y;
            m.grip_top = m.top - small * GRIP_SMALL;
        } else {
            match b.kind {
                Kind::Text => m.grip_top -= small * GRIP_SMALL,
                Kind::Table => {
                    m.top = 0.;
                    m.bottom = 0.;
                    m.grip_top = TABLE_GRIP_Y;
                }
                Kind::Divider => {
                    m.top = 0.;
                    m.bottom = 0.;
                    m.grip_top = DIVIDER_GRIP_Y;
                }
                _ => {}
            }
        }
        m
    }
}

impl Nori {
    pub(crate) fn open_block_menu(
        &mut self,
        i: usize,
        position: Point<Pixels>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(block) = self.page().blocks.get(i) else {
            return;
        };
        if self.page().locked {
            return;
        }
        let target = block.target.filter(|_| block.kind == Kind::Page);
        self.menu_anchor = position;
        if let Some(target) = target {
            self.open_row(target, false, position, w, cx)
        } else {
            self.show(Popup::Block(i + 1), w, cx)
        }
    }
    fn insert_at_gutter(&mut self, i: usize, above: bool, w: &mut Window, cx: &mut Context<Self>) {
        if self.page().locked {
            return;
        }
        let at = if above { i } else { self.page().tree_end(i) };
        let level = self.page().blocks[i].level;
        self.page_mut().blocks.insert(
            at,
            Block {
                level,
                ..Default::default()
            },
        );
        self.page_mut().mark_edited();
        self.rebuild(w, cx);
        self.focus_field(at + 1, 0, w, cx);
        self.start_add(at + 1, cx);
        cx.notify();
        self.save(cx)
    }
}

pub(super) fn controls(
    page: usize,
    i: usize,
    metrics: &Metrics,
    amount: f32,
    cx: &mut Context<Nori>,
) -> Div {
    let owner = cx.weak_entity();
    let grip = ScrollHandle::new();
    let right_click = grip.clone();
    let control = |id: &'static str, button_width, name: &'static str| {
        row()
            .id((id, i))
            .justify_center()
            .w(px(button_width))
            .h(px(GRIP_HEIGHT))
            .rounded(px(GRIP_RADIUS))
            .cursor_pointer()
            .hover(|s| s.bg(rgb(HOVER)))
            .when(id == "grip", |el| el.track_scroll(&grip))
            .when(amount > 0. && !cx.has_active_drag(), |el| {
                let (label, hint) = if id == "insert" {
                    (INSERT_BELOW, INSERT_ABOVE)
                } else {
                    (GRIP_MOVE, GRIP_OPEN)
                };
                if id == "grip" {
                    el.tracked_tip(
                        grip.clone(),
                        label,
                        Some(hint),
                        TipPlacement::Below,
                        GRIP_TIP_MS,
                    )
                } else {
                    el.tip(label, Some(hint), TipPlacement::Below, GRIP_TIP_MS)
                }
            })
            .when(amount > 0., |el| {
                el.child(icon(name, GRIP_ICON).text_color(rgb(GRIP_COLOR)))
            })
    };
    row()
        .absolute()
        .left_0()
        .top(px(metrics.grip_top))
        .opacity(amount)
        .child(
            control("insert", INSERT_SIZE, "block-plus").on_click(cx.listener(
                move |s, e: &ClickEvent, w, cx| {
                    cx.stop_propagation();
                    s.insert_at_gutter(i, e.modifiers().alt, w, cx)
                },
            )),
        )
        .child(
            control("grip", GRIP_WIDTH, "grip")
                .cursor(CursorStyle::OpenHand)
                .on_drag(
                    BlockDrag { page, index: i },
                    move |d: &BlockDrag, offset, w, cx| {
                        let ghost = owner
                            .upgrade()
                            .unwrap()
                            .update(cx, |s, _| effects::BlockGhost::start(s, d, offset, w));
                        cx.new(|_| ghost)
                    },
                )
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|s, e: &MouseDownEvent, _, _| {
                        s.effects.pressed = Some(e.position);
                    }),
                )
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |s, e: &MouseDownEvent, w, cx| {
                        cx.stop_propagation();
                        s.open_block_menu(i, e.position, w, cx);
                        s.page_actions.grip = Some(right_click.bounds());
                    }),
                )
                .on_click(cx.listener(move |s, e: &ClickEvent, w, cx| {
                    cx.stop_propagation();
                    s.open_block_menu(i, e.position(), w, cx);
                    s.page_actions.grip = Some(grip.bounds());
                })),
        )
}

#[cfg(test)]
mod tests {
    use super::{Block, GRIP_HEIGHT, GRIP_WIDTH, GUTTER, INSERT_SIZE, Kind, Metrics, Page};
    #[test]
    fn extracted_gutter_geometry() {
        assert_eq!(GUTTER - INSERT_SIZE - GRIP_WIDTH * 0.5, 27.);
        assert_eq!(GUTTER - INSERT_SIZE * 0.5, 48.);
        for (kind, normal, small) in [
            (Kind::Text, 8., 6.5),
            (Kind::Heading, 39.5, 37.),
            (Kind::Subheading, 31.5, 29.5),
            (Kind::Heading3, 25., 23.5),
            (Kind::Heading4, 19.5, 18.5),
        ] {
            for (small_mode, expected) in [(false, normal), (true, small)] {
                let page = Page {
                    small: small_mode,
                    blocks: vec![Block {
                        kind,
                        ..Default::default()
                    }]
                    .into(),
                    ..Default::default()
                };
                let m = Metrics::for_block(&page, 0);
                assert_eq!(m.grip_top, expected);
                let line =
                    m.heading.map_or(1.5, |em| em * 1.3) * if small_mode { 14. } else { 16. };
                assert!((m.grip_top + GRIP_HEIGHT / 2. - m.top - line / 2.).abs() < 0.7);
            }
        }
    }
}
