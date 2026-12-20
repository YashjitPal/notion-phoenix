//! The desktop backlink control lives at the start of the header actions.
use super::*;
use crate::block::BlockId;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Source {
    page: usize,
    block: BlockId,
}

impl Workspace {
    fn referring_pages(&self, id: usize) -> Vec<Source> {
        if !self.live(id) {
            return Vec::new();
        }
        let url = format!("nori://local/page/{id}");
        let mut pages: Vec<_> = self
            .pages
            .iter()
            .enumerate()
            .filter(|(_, p)| !p.trashed)
            .filter_map(|(page, p)| {
                let block = p.blocks.iter().find(|b| {
                    (b.kind == Kind::PageLink && b.target == Some(id))
                        || b.marks.references_page(id, &url)
                        || b.table.as_ref().is_some_and(|t| {
                            t.rows
                                .iter()
                                .flatten()
                                .any(|cell| cell.marks.references_page(id, &url))
                        })
                })?;
                Some(Source {
                    page,
                    block: block.key,
                })
            })
            .collect();
        pages.sort_by_key(|row| std::cmp::Reverse(self.pages[row.page].edited));
        pages
    }
}

#[derive(Default)]
pub(crate) struct Backlinks {
    pub button: ScrollHandle,
    pub panel: ScrollHandle,
    pub list: ScrollHandle,
    pub more: ScrollHandle,
    pub limit: usize,
    pub selected: Option<usize>,
}

impl Backlinks {
    pub(super) fn control(
        &self,
        space: &Workspace,
        id: usize,
        cx: &mut Context<Nori>,
    ) -> Option<Stateful<Div>> {
        let count = space.referring_pages(id).len();
        if count == 0 {
            return None;
        }
        let label = if count == 1 {
            BACKLINK_ONE
        } else {
            BACKLINK_MANY
        };
        Some(
            button("backlinks-button")
                .h(px(HEADER_ACTION_H))
                .track_scroll(&self.button)
                .gap(px(MENU_PAD))
                .rounded(px(MENU_RADIUS))
                .text_size(px(MENU_FONT))
                .child(icon("backlink", ICON_SM))
                .child(format!("{count} {label}"))
                .on_click(cx.listener(|s, _, w, cx| {
                    s.header.backlinks.limit = BACKLINK_BATCH as usize;
                    s.header.backlinks.selected = None;
                    s.header.backlinks.list = ScrollHandle::new();
                    s.show(Popup::Backlinks, w, cx);
                    cx.stop_propagation();
                })),
        )
    }
}

fn ancestor_path(space: &Workspace, page: usize) -> Option<Div> {
    let parents = space.ancestors(page);
    if parents.is_empty() {
        return None;
    }
    let mut path = row()
        .min_w_0()
        .max_w(relative(BACKLINK_PATH_MAX / 100.))
        .pl(px(BACKLINK_PATH_PAD))
        .pt(px(BACKLINK_PATH_TOP * CAPTION_FONT))
        .text_size(px(CAPTION_FONT))
        .text_color(rgb(LABEL))
        .overflow_hidden();
    for (i, parent) in hover::crumbs(&parents).into_iter().enumerate() {
        if i != 0 {
            path = path.child(div().px(px(TOKEN_CRUMB_PAD)).flex_shrink_0().child("/"));
        }
        let name = parent.map_or("...", |id| space.pages[id].name());
        let mut short = name
            .chars()
            .take(BACKLINK_PATH_LEN as usize)
            .collect::<String>();
        if short.len() < name.len() {
            short.push('…')
        }
        path = path.child(div().truncate().child(short));
    }
    Some(path)
}

impl Nori {
    fn expand_backlinks(&mut self, cx: &mut Context<Self>) {
        let menu = &mut self.header.backlinks;
        menu.limit += BACKLINK_BATCH as usize;
        menu.selected = None;
        cx.notify();
    }

    pub(crate) fn backlinks_key(
        &mut self,
        e: &KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let sources = self.workspace.referring_pages(self.id());
        let menu = &mut self.header.backlinks;
        let total = sources.len().min(menu.limit) + usize::from(sources.len() > menu.limit);
        let key = e.keystroke.key.as_str();
        match key {
            "up" | "down" | "tab" if total > 0 => {
                let reverse = key == "up" || (key == "tab" && e.keystroke.modifiers.shift);
                let next = if reverse {
                    menu.selected.map_or(total - 1, |i| (i + total - 1) % total)
                } else {
                    menu.selected.map_or(0, |i| (i + 1) % total)
                };
                menu.selected = Some(next);
                menu.list.scroll_to_item(next);
            }
            "enter" | "space" => {
                if let Some(i) = menu.selected {
                    if i == menu.limit && i < sources.len() {
                        self.expand_backlinks(cx);
                    } else if let Some(source) = sources.get(i) {
                        self.visit_block(source.block, e.keystroke.modifiers.control, w, cx)
                    }
                }
            }
            "escape" => {
                self.popup = None;
                self.focus.focus(w, cx);
            }
            _ => return,
        }
        w.prevent_default();
        cx.stop_propagation();
        cx.notify();
    }

    pub(super) fn backlinks_popup(
        &mut self,
        frame: MenuFrame,
        w: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let sources = self.workspace.referring_pages(self.id());
        let state = &self.header.backlinks;
        let bounds = state.button.bounds();
        let mut rows = column()
            .min_h_0()
            .flex_shrink(1.)
            .id("backlinks-list")
            .overflow_y_scroll()
            .track_scroll(&state.list);
        for (i, source) in sources.iter().copied().take(state.limit).enumerate() {
            let p = &self.workspace.pages[source.page];
            let item = row()
                .id(("backlink", source.page))
                .cursor_pointer()
                .flex_shrink_0()
                .mr(px(BACKLINK_ROW_END))
                .mb(px(BACKLINK_ROW_BOTTOM))
                .rounded(px(MENU_RADIUS))
                .pl(px(BACKLINK_LEFT + BACKLINK_X))
                .pr(px(BACKLINK_RIGHT + BACKLINK_X))
                .py(px(BACKLINK_Y))
                .line_height(px(MENU_FONT * BACKLINK_LINE))
                .when(state.selected == Some(i), |el| el.bg(rgb(HOVER)))
                .on_mouse_move(cx.listener(move |s, _, _, cx| {
                    if s.header.backlinks.selected != Some(i) {
                        s.header.backlinks.selected = Some(i);
                        cx.notify()
                    }
                }))
                .on_click(cx.listener(move |s, e: &ClickEvent, w, cx| {
                    cx.stop_propagation();
                    s.visit_block(source.block, e.modifiers().control, w, cx)
                }))
                .child(icon("backlink", ICON_SM).text_color(rgb(MUTED)))
                .child(
                    div()
                        .mx(px(BACKLINK_ICON_PAD))
                        .flex_shrink_0()
                        .child(icons::page_symbol(p.display_icon(), BACKLINK_ICON)),
                )
                .child(
                    row().flex_1().min_w_0().child(
                        div()
                            .truncate()
                            .font_weight(FontWeight::MEDIUM)
                            .border_b_1()
                            .border_color(crate::theme::border())
                            .child(p.name().to_owned()),
                    ),
                )
                .children(ancestor_path(&self.workspace, source.page));
            rows = rows.child(item);
        }
        if sources.len() > state.limit {
            let more = BACKLINK_MORE.replace("{count}", &(sources.len() - state.limit).to_string());
            let i = state.limit;
            rows = rows.child(
                button("backlinks-more")
                    .track_scroll(&state.more)
                    .flex_shrink_0()
                    .w_full()
                    .px(px(BACKLINK_MORE_PAD))
                    .when(state.selected == Some(i), |el| el.bg(rgb(HOVER)))
                    .on_mouse_move(cx.listener(move |s, _, _, cx| {
                        if s.header.backlinks.selected != Some(i) {
                            s.header.backlinks.selected = Some(i);
                            cx.notify()
                        }
                    }))
                    .child(icon("more", ICON_SM))
                    .child(more)
                    .on_click(cx.listener(|s, _, _, cx| s.expand_backlinks(cx))),
            );
        }
        let panel = menu()
            .p_0()
            .occlude()
            .id("backlinks-panel")
            .track_scroll(&state.panel)
            .w(px(BACKLINK_W))
            .max_w(w.viewport_size().width - px(2. * MENU_PAD))
            .max_h(w.viewport_size().height * (POPUP_VH / 100.))
            .pb(px(BACKLINK_END))
            .child(
                div()
                    .flex_shrink_0()
                    .mt(px(BACKLINK_TOP))
                    .mb(px(BACKLINK_BOTTOM))
                    .ml(px(BACKLINK_START))
                    .pl(px(BACKLINK_INSET))
                    .text_size(px(CAPTION_FONT))
                    .text_color(rgb(LABEL))
                    .child(BACKLINK_TITLE),
            )
            .child(rows);
        div()
            .absolute()
            .inset_0()
            .id("backlink-overlay")
            .child(div().absolute().inset_0().occlude().on_mouse_down(
                MouseButton::Left,
                cx.listener(|s, _, _, cx| {
                    s.popup = None;
                    cx.notify();
                    cx.stop_propagation();
                }),
            ))
            .child(
                anchored()
                    .attach(bounds, Anchor::BottomLeft)
                    .anchor(Anchor::TopLeft)
                    .snap_to_window_with_margin(px(MENU_PAD))
                    .child(self.popup_layers[0].wrap(
                        panel,
                        Origin::Vertical(bounds.center().y),
                        frame,
                    )),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::Source;
    use crate::{
        Block, Kind, Workspace,
        mention::{Mention, Target},
        table::Table,
    };

    #[test]
    fn incoming_links_are_grouped_per_live_source_and_keep_the_origin_block() {
        let mut space = Workspace::sample();
        let id = space.add_child(0, None, "Target".into());
        let a = space.add_child(0, None, "First".into());
        let b = space.add_child(0, None, "Second".into());
        let c = space.add_child(0, None, "Third".into());
        let page_link = Block {
            kind: Kind::PageLink,
            target: Some(id),
            ..Default::default()
        };
        let key = page_link.key;
        let mut mention = Block {
            text: "λ\u{fffc}".into(),
            ..Default::default()
        };
        mention.marks.apply(2..5, |style| {
            style.mention = Some(Box::new(Mention {
                label: "Target".into(),
                target: Target::Page(id),
            }))
        });
        space.pages[a].blocks = vec![Block::default(), page_link, mention];
        space.pages[a].edited = Some(20);
        let mut table = Table::default();
        let cell = &mut table.rows[0][1];
        cell.text = "abc".into();
        cell.marks
            .apply(0..3, |m| m.link = Some(format!("nori://local/page/{id}")));
        space.pages[b].blocks = vec![Block {
            kind: Kind::Table,
            table: Some(Box::new(table)),
            ..Default::default()
        }];
        space.pages[b].edited = Some(45);
        space.pages[c].blocks[0].text = format!("nori://local/page/{id}");
        assert_eq!(
            space.referring_pages(id),
            [
                Source {
                    page: b,
                    block: space.pages[b].blocks[0].key
                },
                Source {
                    page: a,
                    block: key
                }
            ]
        );
        space.pages[b].trashed = true;
        space.pages[a].blocks.remove(1);
        space.pages[id].title = "Renamed".into();
        assert_eq!(
            space.referring_pages(id),
            [Source {
                page: a,
                block: space.pages[a].blocks[1].key
            }]
        );
        space.pages[a].blocks.clear();
        assert!(space.referring_pages(id).is_empty());
    }
}
