//! Desktop inline links and page previews. Keep typing focus in the document.
use super::*;
use crate::{mention::Target, rich_text::Marks};
use std::{ops::Range, time::Duration};

#[derive(Clone, PartialEq)]
enum Destination {
    Page(Target),
    Link(String),
}

#[derive(Clone, PartialEq)]
struct Token {
    destination: Destination,
    anchor: Bounds<Pixels>,
    span: Range<usize>,
    tab: Option<usize>,
    field: Option<Entity<TextInput>>,
}

#[derive(Default)]
pub(crate) struct Hover {
    ink: Tween,
    intensity: f32,
    pending: Option<Token>,
    shown: Option<Token>,
    opening: Option<Task<()>>,
    closing: Option<Task<()>>,
    pub panel: ScrollHandle,
    pub copy: ScrollHandle,
    pub edit: ScrollHandle,
}

pub(super) fn crumbs(parents: &[usize]) -> Vec<Option<usize>> {
    let limit = TOKEN_CRUMB_LIMIT as usize;
    if parents.len() <= limit {
        return parents.iter().copied().map(Some).collect();
    }
    parents[..limit.div_ceil(2)]
        .iter()
        .copied()
        .map(Some)
        .chain([None])
        .chain(
            parents[parents.len() - limit / 2..]
                .iter()
                .copied()
                .map(Some),
        )
        .collect()
}

fn preview_rows(blocks: &[Block], from_heading: bool) -> impl Iterator<Item = &Block> {
    let mut closed = None;
    // Only transclusion containers are exempt from the visible row limit.
    blocks
        .iter()
        .filter(move |block| {
            if closed.is_some_and(|level| block.level > level) {
                return false;
            }
            closed = (!from_heading && block.toggle_open().is_some()).then_some(block.level);
            true
        })
        .take(TOKEN_SCAN.min(TOKEN_LIMIT) as usize)
}

fn hit(
    layout: &TextLayout,
    marks: &Marks,
    position: Point<Pixels>,
    field: Option<Entity<TextInput>>,
) -> Option<Token> {
    let index = layout.index_for_position(position).ok()?;
    let (span, destination) = if let Some((span, url)) = marks.link_at(index) {
        (span, Destination::Link(url))
    } else {
        let target = marks.style_at(index).mention?.target;
        if !matches!(target, Target::Page(_) | Target::Heading(_)) {
            return None;
        }
        (
            index..index + '\u{fffc}'.len_utf8(),
            Destination::Page(target),
        )
    };
    let start = layout.position_for_index(span.start)?;
    let end = layout.position_for_index(span.end)?;
    let line = layout.line_height();
    let anchor = if start.y == end.y {
        Bounds::new(start, size(end.x - start.x, line))
    } else {
        // A wrapped token's DOM rectangle spans all of its line fragments.
        Bounds::new(
            point(layout.bounds().left(), start.y),
            size(layout.bounds().size.width, end.y - start.y + line),
        )
    };
    anchor.contains(&position).then_some(Token {
        destination,
        anchor,
        span,
        tab: None,
        field,
    })
}

pub(crate) fn watch(
    body: Div,
    layout: TextLayout,
    marks: &Marks,
    field: Option<Entity<TextInput>>,
) -> Div {
    if !marks.has_destinations() {
        return body;
    }
    let marks = marks.clone();
    let body = if field.is_none() {
        let layout = layout.clone();
        let marks = marks.clone();
        let cursor_layout = layout.clone();
        let cursor_marks = marks.clone();
        let cursor = canvas(
            move |_, w, _| {
                let token = hit(&cursor_layout, &cursor_marks, w.mouse_position(), None)?;
                Some(w.insert_hitbox(token.anchor, HitboxBehavior::Normal))
            },
            |_, hit, w, _| {
                if let Some(hit) = hit {
                    w.set_cursor_style(CursorStyle::PointingHand, &hit);
                }
            },
        )
        .absolute()
        .inset_0();
        body.child(cursor)
            .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                if e.modifiers.shift {
                    return;
                }
                if let Some(token) = hit(&layout, &marks, e.position, None)
                    && let Some(owner) = w.root::<Nori>().flatten()
                {
                    owner.update(cx, |s, cx| match token.destination {
                        Destination::Page(target) => {
                            s.follow_mention(target, e.modifiers.control, 0, 0, w, cx)
                        }
                        Destination::Link(url) => s.follow_link(&url, w, cx),
                    });
                    cx.stop_propagation();
                }
            })
    } else {
        body
    };
    body.on_mouse_move(move |e, w, cx| {
        if e.pressed_button.is_some() {
            return;
        }
        if let Some(owner) = w.root::<Nori>().flatten() {
            let token = hit(&layout, &marks, e.position, field.clone());
            owner.update(cx, |s, cx| s.track_token(token, cx));
        }
    })
}

impl Hover {
    pub(crate) fn link_ink(&self, field: &Entity<TextInput>) -> Option<(&str, Hsla)> {
        let token = self.shown.as_ref()?;
        let Destination::Link(url) = &token.destination else {
            return None;
        };
        (token.field.as_ref() == Some(field)).then(|| {
            (
                url.as_str(),
                contents::interpolate(rgb(LABEL), rgb(TEXT), self.intensity).into(),
            )
        })
    }
}

impl Nori {
    pub(super) fn hover_tab(&mut self, i: usize, cx: &mut Context<Self>) {
        if !TAB_PREVIEWS || self.tab_drag.is_some() || i == self.active {
            return;
        }
        let Some(tab) = self.tabs.get(i).filter(|t| t.library.is_none()) else {
            return;
        };
        let anchor = tab.ui.bounds.bounds();
        if anchor.size.width <= px(0.) {
            return;
        }
        self.track_token(
            Some(Token {
                anchor,
                span: 0..0,
                tab: Some(i),
                field: None,
                destination: Destination::Page(Target::Page(tab.id)),
            }),
            cx,
        )
    }
    fn can_preview(&self, cx: &App) -> bool {
        self.popup.is_none()
            && self.editor_state.link_field.is_none()
            && self.equation.field.is_none()
            && !self.editor_state.bar.visible
            && !cx.has_active_drag()
            && self.presentation.is_none()
            && self.tab_drag.is_none()
    }

    pub(super) fn dismiss_token(&mut self, cx: &mut Context<Self>) {
        if self.hover.shown.is_some() || self.hover.pending.is_some() {
            self.hover = Hover::default();
            cx.notify();
        }
    }

    fn leave_token(&mut self, cx: &mut Context<Self>) {
        self.hover.opening = None;
        if self.hover.pending.take().is_some() {
            cx.notify();
        }
        if self.hover.shown.is_some() && self.hover.closing.is_none() {
            cx.notify();
            self.hover.closing = Some(cx.spawn(async move |owner, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(TOKEN_CLOSE_MS as u64))
                    .await;
                let _ = owner.update(cx, |s, cx| {
                    s.hover.shown = None;
                    s.hover.closing = None;
                    cx.notify();
                });
            }));
        }
    }

    fn track_token(&mut self, token: Option<Token>, cx: &mut Context<Self>) {
        if !self.can_preview(cx)
            || (self.trash_preview().is_some() && token.as_ref().is_some_and(|t| t.tab.is_none()))
        {
            return self.dismiss_token(cx);
        }
        let Some(token) = token else {
            return self.leave_token(cx);
        };
        if self.hover.shown.as_ref() == Some(&token) {
            self.hover.opening = None;
            self.hover.pending = None;
            self.hover.closing = None;
            return;
        }
        if self.hover.pending.as_ref() == Some(&token) {
            return;
        }
        self.leave_token(cx);
        if matches!(token.destination, Destination::Link(_)) {
            self.hover.closing = None;
            self.hover.ink = Tween::ease_in_from(0.);
            self.hover.shown = Some(token);
        } else {
            self.hover.pending = Some(token);
            self.hover.opening = Some(cx.spawn(async move |owner, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(TOKEN_OPEN_MS as u64))
                    .await;
                let _ = owner.update(cx, |s, cx| {
                    s.hover.shown = s.hover.pending.take();
                    s.hover.opening = None;
                    cx.notify();
                });
            }));
        }
        cx.notify();
    }

    fn edit_token(&mut self, token: &Token, w: &mut Window, cx: &mut Context<Self>) {
        let Some(field) = &token.field else { return };
        let Destination::Link(url) = &token.destination else {
            return;
        };
        if self.page().locked
            || !field
                .read(cx)
                .marks
                .link_at(token.span.start)
                .is_some_and(|(span, link)| span == token.span && &link == url)
        {
            return;
        }
        let mut index = self.fields.iter().position(|item| item == field);
        let mut cell = None;
        if index.is_none() {
            for (&block, grid) in &self.tables.grids {
                for (row, items) in grid.fields.iter().enumerate() {
                    if let Some(col) = items.iter().position(|item| item == field) {
                        cell = Some(crate::table::Coord { block, row, col });
                        index = Some(block + 1);
                        break;
                    }
                }
                if index.is_some() {
                    break;
                }
            }
        }
        self.dismiss_token(cx);
        if let Some(index) = index {
            self.tables.rich = cell;
            field.update(cx, |f, cx| f.select(token.span.clone(), w, cx));
            self.edit_link(index, w, cx);
            self.links.title.read(cx).focus_handle(cx).focus(w, cx);
        }
    }

    fn link_actions(&self, token: Token, url: String, cx: &mut Context<Self>) -> Div {
        let local = links::ResultRow::resolve(&self.workspace, &url);
        let dest = local
            .as_ref()
            .map_or_else(|| url.clone(), |r| r.title.clone());
        let glyph = if let Some(page) = local.and_then(|r| r.page) {
            icons::page_symbol(self.workspace.pages[page].display_icon(), ICON_SM)
                .into_any_element()
        } else {
            icon("token-globe", ICON_SM).into_any_element()
        };
        let can_edit = token.field.is_some() && !self.page().locked;
        let control = |id| {
            button(id)
                .h(px(TRASH_BTN))
                .flex_shrink_0()
                .justify_center()
                .text_color(rgb(TEXT))
        };
        row()
            .py(px(TOKEN_LINK_Y))
            .pl(px(TOKEN_LINK_X))
            .text_size(px(CAPTION_FONT))
            .text_color(rgb(LABEL))
            .child(
                div()
                    .mr(px(TOKEN_ICON_EM * LINK_FONT))
                    .flex_shrink_0()
                    .child(glyph),
            )
            .child(
                div()
                    .min_w_0()
                    .max_w(px(TOKEN_DEST_MAX))
                    .pr(px(TOKEN_LINK_END))
                    .truncate()
                    .child(dest),
            )
            .child(
                control("token-copy")
                    .w(px(TRASH_BTN))
                    .px_0()
                    .tracked_tip(
                        self.hover.copy.clone(),
                        TOKEN_COPY,
                        None,
                        TipPlacement::Below,
                        TIP_DELAY,
                    )
                    .on_click(cx.listener(move |s, _, _, cx| {
                        crate::clipboard::write(cx, ClipboardItem::new_string(url.clone()));
                        s.toasts.post(CARD_COPIED);
                        s.dismiss_token(cx);
                        cx.stop_propagation();
                    }))
                    .child(icon("token-copy", ICON_SM)),
            )
            .when(can_edit, |el| {
                el.child(
                    control("token-edit")
                        .mr(px(TOKEN_BUTTON_END))
                        .track_scroll(&self.hover.edit)
                        .on_click(cx.listener(move |s, _, w, cx| {
                            cx.stop_propagation();
                            s.edit_token(&token, w, cx)
                        }))
                        .child(TOKEN_EDIT),
                )
            })
    }

    fn page_card(&self, target: Target) -> Option<Div> {
        let (id, index) = match target {
            Target::Page(id) => (id, 0),
            Target::Heading(key) => self.workspace.locate(key)?,
            _ => return None,
        };
        let page = self.workspace.pages.get(id)?;
        if page.trashed {
            return Some(
                row()
                    .px(px(TOKEN_INSET))
                    .py(px(TOKEN_GUTTER))
                    .text_color(rgb(LABEL))
                    .child(TRASH_IN),
            );
        }
        let cover = preview_tree::cover(page, TOKEN_COVER, POPUP_RADIUS, None);
        let parents = self.workspace.ancestors(id);
        let head = column()
            .gap(px(TOKEN_TITLE_GAP))
            .when(!parents.is_empty(), |el| {
                let mut path = row()
                    .text_color(rgb(MUTED))
                    .text_size(px(TOKEN_PATH))
                    .line_height(px(TOKEN_PATH * TOKEN_LINE))
                    .mb(px(TOKEN_PATH_B))
                    .overflow_hidden();
                for (i, parent) in crumbs(&parents).into_iter().enumerate() {
                    if i != 0 {
                        path = path.child(div().px(px(TOKEN_CRUMB_PAD)).flex_shrink_0().child("/"));
                    }
                    let name = parent.map_or("...", |p| self.workspace.pages[p].name());
                    path = path.child(div().truncate().child(name.to_owned()));
                }
                el.child(path)
            })
            .child(
                div()
                    .text_size(px(TOKEN_TITLE))
                    .line_height(px(TOKEN_TITLE * TOKEN_TITLE_LINE))
                    .font_weight(FontWeight::SEMIBOLD)
                    .line_clamp(TOKEN_TITLE_ROWS as usize)
                    .child(page.name().to_owned()),
            );
        let width = (TOKEN_CARD_W - 2. * TOKEN_INSET) * TOKEN_PERCENT / 100.;
        let body_width = width * TOKEN_SCALE;
        let mut tree = PreviewTree::default();
        let body = column()
            .opacity(TOKEN_OPACITY)
            .absolute()
            .w(px(body_width))
            .left(px(TOKEN_X + (width - body_width) / 2.))
            .top(px(TOKEN_Y + TOKEN_CONTENT * (1. - TOKEN_SCALE) / 2.))
            .text_size(px(TOKEN_RENDERER * TOKEN_SCALE))
            .line_height(px(TOKEN_LINE * TOKEN_RENDERER * TOKEN_SCALE));
        let mut empty = true;
        let mut lists = crate::list::Lists::default();
        for (n, block) in
            preview_rows(&page.blocks[index..], matches!(target, Target::Heading(_))).enumerate()
        {
            let remaining = TOKEN_LIMIT as usize - n;
            let marker = lists.advance(block);
            let text = self.workspace.visible_text(block);
            if !text.is_empty() || block.kind == Kind::Divider {
                empty = false
            }
            tree.close_to(block.level);
            let depth = block.level.saturating_sub(tree.child_level());
            let mut line = row()
                .items_start()
                .min_w_0()
                .flex_shrink_0()
                .ml(px(f32::from(depth) * TOKEN_RENDERER * TOKEN_SCALE))
                .gap(px(TOKEN_GUTTER));
            if let Some(target) = block.target.and_then(|v| self.workspace.pages.get(v)) {
                line = line.child(icons::page_symbol(&target.icon, TOKEN_BODY * TOKEN_SCALE));
            } else if block.kind == Kind::Divider {
                line = line.child(div().w_full().h(px(1.)).bg(crate::theme::border()));
            } else if matches!(
                block.kind,
                Kind::Heading | Kind::Subheading | Kind::Heading3 | Kind::Heading4
            ) {
                line = line
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(TOKEN_TITLE * TOKEN_SCALE));
            } else if matches!(block.kind, Kind::Bullet | Kind::Numbered) {
                line = line.child(marker.map_or_else(|| "•".to_owned(), |m| m.text));
            } else if let Kind::Todo(done) = block.kind {
                let side = TOKEN_RENDERER * TOKEN_SCALE;
                line = line.child(
                    div()
                        .size(px(side))
                        .rounded(px(TODO_RADIUS * side / TODO_SIZE))
                        .justify_center()
                        .items_center()
                        .flex()
                        .when(!done, |el| el.border_1().border_color(rgb(MUTED)))
                        .when(done, |el| {
                            el.bg(rgb(SWITCH_ON)).child(
                                icon("todo-check", side * TODO_TICK / TODO_SIZE)
                                    .text_color(gpui::rgb(0xffffff)),
                            )
                        }),
                );
            } else if block.kind == Kind::Quote {
                line = line
                    .border_l(px(1.))
                    .border_color(rgb(block
                        .color
                        .and_then(|c| c.foreground())
                        .unwrap_or(TEXT)))
                    .pl(px(TOKEN_GUTTER))
                    .when(block.style == crate::list::BlockStyle::Large, |el| {
                        el.text_size(px(TOKEN_RENDERER * TOKEN_SCALE * QUOTE_LARGE_EM))
                    });
            } else if block.kind == Kind::Callout {
                let symbol = block.callout_symbol();
                line = line
                    .p(px(TOKEN_GUTTER))
                    .rounded(px(TOKEN_GUTTER))
                    .when(!symbol.is_empty(), |el| {
                        el.child(icons::page_symbol(symbol, TOKEN_BODY * TOKEN_SCALE))
                    })
                    .when(block.color.and_then(|c| c.fill()).is_none(), |el| {
                        el.border_1().border_color(crate::theme::border())
                    });
            }
            let label = div()
                .min_w_0()
                .line_clamp(remaining)
                .when(block.kind == Kind::Todo(true), |el| {
                    el.line_through().opacity(TODO_OPACITY)
                });
            if block.kind.is_frame() {
                let content = column().flex_1().min_w_0().when(!text.is_empty(), |el| {
                    el.child(label.child(text.into_owned()))
                });
                line = line
                    .when_some(block.color.and_then(|c| c.fill()), |el, tint| {
                        el.bg(rgb(tint))
                    })
                    .when_some(block.color.and_then(|c| c.foreground()), |el, ink| {
                        el.text_color(rgb(ink))
                    });
                tree.push(block.level, line, content);
            } else if block.kind == Kind::Divider {
                tree.append(line);
            } else {
                let value = if text.is_empty() {
                    " ".into()
                } else {
                    text.into_owned()
                };
                tree.append(line.child(label.flex_1().child(value)));
            }
        }
        let body = body.children(tree.finish());
        let content =
            if empty {
                div().h(px(TOKEN_EMPTY))
            } else {
                div()
                    .relative()
                    .w_full()
                    .h(px(TOKEN_CONTENT))
                    .overflow_hidden()
                    .child(body)
                    .child(div().absolute().bottom_0().w_full().h(px(TOKEN_FADE)).bg(
                        linear_gradient(
                            180.,
                            linear_color_stop(rgb(POPOVER).opacity(0.), 0.),
                            linear_color_stop(rgb(POPOVER), 1.),
                        ),
                    ))
            };
        Some(
            column()
                .w(px(TOKEN_CARD_W))
                .child(cover)
                .child(
                    div()
                        .ml(px(TOKEN_ICON_X))
                        .mt(px(TOKEN_ICON_Y))
                        .mb(px(TOKEN_ICON_B))
                        .child(icons::page_symbol(page.display_icon(), TOKEN_ICON)),
                )
                .child(
                    column()
                        .px(px(TOKEN_INSET))
                        .gap(px(TOKEN_GUTTER))
                        .child(head)
                        .child(content),
                ),
        )
    }

    fn pointer_over_token(&mut self, e: &MouseMoveEvent, cx: &mut Context<Self>) {
        if self
            .hover
            .shown
            .as_ref()
            .is_some_and(|t| matches!(t.destination, Destination::Link(_)))
            && self.hover.panel.bounds().contains(&e.position)
        {
            if self.hover.closing.take().is_some() {
                cx.notify();
            }
            self.hover.pending = None;
            self.hover.opening = None;
            return;
        }
        if e.pressed_button.is_some() {
            return self.dismiss_token(cx);
        }
        if !self
            .hover
            .pending
            .as_ref()
            .or(self.hover.shown.as_ref())
            .is_some_and(|t| t.anchor.contains(&e.position))
        {
            self.leave_token(cx)
        }
    }

    pub(super) fn token_overlay(&mut self, w: &mut Window, cx: &mut Context<Self>) -> Option<Div> {
        let current = self.hover.pending.as_ref().or(self.hover.shown.as_ref())?;
        if !self.can_preview(cx)
            || current.tab.is_some_and(|i| {
                i == self.active
                    || self.tabs.get(i).is_none_or(|t| {
                        t.library.is_some()
                            || current.destination != Destination::Page(Target::Page(t.id))
                    })
            })
        {
            self.hover = Hover::default();
            return None;
        }
        if matches!(current.destination, Destination::Link(_)) {
            self.hover.intensity = self.hover.ink.animate(
                if self.hover.closing.is_none() { 1. } else { 0. },
                TOKEN_INK_MS,
                w,
                cx,
            );
        }
        let root = cx.weak_entity();
        let events = canvas(
            |_, _, _| (),
            move |_, _, w, _| {
                let listener = root.clone();
                w.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture {
                        let _ = listener.update(cx, |s, cx| s.pointer_over_token(e, cx));
                    }
                });
                let listener = root.clone();
                w.on_mouse_event(move |_: &ScrollEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture {
                        let _ = listener.update(cx, |s, cx| s.dismiss_token(cx));
                    }
                });
                let listener = root.clone();
                w.on_mouse_event(move |_: &MouseExitEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture {
                        let _ = listener.update(cx, |s, cx| s.leave_token(cx));
                    }
                });
                w.on_mouse_event(move |e: &MouseDownEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture {
                        let _ = root.update(cx, |s, cx| {
                            if s.hover.shown.is_none()
                                || !s.hover.panel.bounds().contains(&e.position)
                            {
                                s.dismiss_token(cx)
                            }
                        });
                    }
                });
            },
        )
        .absolute()
        .inset_0();
        let host = div().absolute().inset_0().child(events);
        let Some(token) = self.hover.shown.clone() else {
            return Some(host);
        };
        let anchor = token.anchor;
        let mut panel = menu()
            .p_0()
            .id("token-hover")
            .track_scroll(&self.hover.panel)
            .overflow_hidden()
            .max_w(w.viewport_size().width - px(2. * MENU_PAD));
        panel = match token.destination.clone() {
            Destination::Page(target) => panel.child(self.page_card(target)?),
            Destination::Link(url) => panel
                .occlude()
                .on_mouse_down(MouseButton::Left, |_, w, cx| {
                    w.prevent_default();
                    cx.stop_propagation()
                })
                .child(self.link_actions(token, url, cx)),
        };
        Some(
            host.child(
                anchored()
                    .attach(anchor, Anchor::BottomLeft)
                    .anchor(Anchor::TopLeft)
                    .offset(point(px(0.), px(TOKEN_GAP)))
                    .snap_to_window_with_margin(px(MENU_PAD))
                    .child(panel),
            ),
        )
    }
}

#[cfg(test)]
impl Hover {
    pub fn visible(&self) -> bool {
        self.shown.is_some()
    }
    pub fn waiting(&self) -> bool {
        self.pending.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::{Block, Kind, crumbs, preview_rows};
    #[test]
    fn short_paths_omit_empty_slots_and_collapse_only_inner_ancestors() {
        assert_eq!(crumbs(&[]), vec![]);
        assert_eq!(crumbs(&[9]), [Some(9)]);
        assert_eq!(crumbs(&[1, 4]), [Some(1), Some(4)]);
        assert_eq!(crumbs(&[4, 5, 6, 7]), [Some(4), None, Some(7)]);
    }
    #[test]
    fn page_preview_omits_nested_toggle_content_but_heading_targets_allow_it() {
        let mut blocks: Vec<_> = (0..10).map(|_| Block::default()).collect();
        blocks[0].kind = Kind::Toggle(true);
        blocks[1].level = 1;
        assert_eq!(
            preview_rows(&blocks, false).nth(1).unwrap().key,
            blocks[2].key
        );
        assert_eq!(
            preview_rows(&blocks, true).nth(1).unwrap().key,
            blocks[1].key
        );
        assert_eq!(preview_rows(&blocks, true).count(), 6);
    }
}
