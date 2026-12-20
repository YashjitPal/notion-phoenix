use super::*;
use crate::navigation::{Section, SidebarMenu};

fn side_row(id: impl Into<ElementId>) -> Stateful<Div> {
    row()
        .id(id)
        .cursor_pointer()
        .h(px(TREE_HEIGHT))
        .text_size(px(TREE_FONT))
        .rounded(px(SIDE_ROW_RADIUS))
        .px(px(SIDE_ROW_PAD))
        .gap(px(TREE_GAP))
        .flex_shrink_0()
}

fn section_title(id: &'static str) -> Stateful<Div> {
    side_row(id)
        .hover(|e| e.bg(rgb(HOVER)))
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(MUTED))
        .child(id)
}

impl Nori {
    pub(super) fn sidebar(&mut self, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let mut list = column()
            .id("sidebar-scroll")
            .min_w_0()
            .overflow_hidden()
            .min_h_0()
            .flex_1()
            .overflow_y_scroll()
            .track_scroll(&self.list_scroll)
            .pl(px(8.))
            .pr(px(7.))
            .pt(px(5.))
            .pb(px(28.));
        let tab = self.workspace.navigation.current().clone();
        if self.panel.customize {
            return self.customize_sidebar(w, cx);
        }
        let mut marked = false;
        for (slot, kind) in tab.sections.iter().copied().enumerate() {
            let section = kind as usize;
            let label = kind.label();
            let open = !tab.collapsed.contains(&kind);
            let mut ids = self.workspace.section_ids(kind);
            if ids.is_empty() && matches!(kind, Section::Recents | Section::Favorites) {
                continue;
            }
            let limit = tab.limit(kind);
            // Keep visible targets still when switching between recent tabs.
            // Search and startup continue to use chronological history.
            if kind == Section::Recents {
                let visible = &ids[..limit.min(ids.len())];
                let order = &mut self.panel.recent_order;
                order.retain(|id| visible.contains(id));
                for id in visible {
                    if !order.contains(id) {
                        order.push(*id);
                    }
                }
                ids[..order.len()].copy_from_slice(order);
            }
            let more = ids.len() > limit;
            ids.truncate(limit);
            let menu_open = self.popup == Some(Popup::SectionMenu(kind));
            list = list.child(
                section_title(label)
                    .when(slot > 0, |el| el.mt(px(15.8)))
                    .group(label)
                    .when(kind == Section::Private, |el| {
                        el.drag_over::<PageDrag>(|style, _, _, _| style.bg(rgba(0x2383e22b)))
                            .on_drop(cx.listener(|s, drag: &PageDrag, w, cx| {
                                s.choose_destination(
                                    crate::pages::Destination::Move(drag.id),
                                    None,
                                    w,
                                    cx,
                                )
                            }))
                    })
                    .child(
                        icon(if open { "down" } else { "right" }, 12.).when(open, |el| {
                            el.opacity(0.).group_hover(label, |s| s.opacity(1.))
                        }),
                    )
                    .child(div().flex_1())
                    .when(kind != Section::Chats, |el| {
                        el.child(
                            action(("section-menu", section), "sec-more")
                                .track_scroll(&self.outliner.actions[section])
                                .when(!menu_open, |el| {
                                    el.opacity(0.).group_hover(label, |s| s.opacity(1.))
                                })
                                .when(menu_open, |el| el.bg(rgb(HOVER)))
                                .on_click(cx.listener(move |s, _, w, cx| {
                                    cx.stop_propagation();
                                    s.open_section_menu(kind, w, cx);
                                })),
                        )
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener(move |s, _, w, cx| {
                                cx.stop_propagation();
                                s.open_section_menu(kind, w, cx);
                            }),
                        )
                    })
                    .when(matches!(kind, Section::Private | Section::Notes), |el| {
                        el.child(
                            action(("add-section-page", section), "plus")
                                .opacity(0.)
                                .group_hover(label, |s| s.opacity(1.))
                                .on_click(cx.listener(move |s, _, w, cx| {
                                    cx.stop_propagation();
                                    s.workspace.navigation.current_mut().set_open(kind, true);
                                    s.create(false, w, cx);
                                    if kind == Section::Notes {
                                        s.page_mut().meeting_note = true;
                                        s.save(cx);
                                    }
                                })),
                        )
                    })
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.workspace.navigation.current_mut().set_open(kind, !open);
                        s.save(cx)
                    })),
            );
            if !open {
                continue;
            }
            if kind == Section::Upcoming {
                list = list.child(
                    side_row("connect")
                        .hover(|e| e.bg(rgba(SIDE_INTERACTIVE)))
                        .text_color(rgb(TEXT))
                        .child(
                            row()
                                .w(px(TREE_SLOT))
                                .justify_center()
                                .child(icon("block-plus", SIDE_GLYPH)),
                        )
                        .child(div().truncate().child(SETUP_CALENDAR))
                        .tracked_tip(
                            self.calendar_ui.upcoming.clone(),
                            CONNECT_HINT,
                            None,
                            TipPlacement::Right,
                            TIP_DELAY,
                        )
                        .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
                        .on_click(cx.listener(|s, _, w, cx| s.show_calendar(None, w, cx))),
                );
            }
            if kind == Section::Notes && ids.is_empty() {
                list = list.child(
                    side_row("new-note")
                        .hover(|e| e.bg(rgba(SIDE_INTERACTIVE)))
                        .child(icon("nav-add", 16.))
                        .child(SAMPLE_ROWS[1])
                        .on_click(cx.listener(|s, _, w, cx| {
                            s.create(false, w, cx);
                            s.page_mut().meeting_note = true;
                            s.save(cx);
                        })),
                );
            }
            if kind == Section::Chats {
                list = list.child(
                    div()
                        .p(px(MENU_INSET))
                        .text_size(px(CAPTION_FONT))
                        .text_color(rgb(MUTED))
                        .child("Chat is unavailable in this local workspace."),
                );
            }
            let mut stack: Vec<_> = ids.into_iter().rev().map(|id| (id, id, 0usize)).collect();
            let mut seen = std::collections::HashSet::new();
            while let Some((root, id, depth)) = stack.pop() {
                if !seen.insert((root, id)) {
                    continue;
                }
                let key = (section, root, id);
                let expanded = self.page_ui.expanded.contains(&key);
                let active = self.library_view().is_none() && self.id() == id && !marked;
                marked |= active;
                list = list.child(self.page_row(key, depth, active, w, cx));
                if expanded {
                    let mut children = self.workspace.pages[id].children().collect::<Vec<_>>();
                    for b in &self.workspace.pages[id].blocks {
                        if let Some(crate::notion::Presentation::Card { kind, remote, .. }) =
                            &b.presentation
                            && matches!(kind.as_str(), "child_page" | "child_database")
                            && let Some(child) = self.workspace.local_target(remote)
                            && (kind == "child_page"
                                || self
                                    .workspace
                                    .notion
                                    .get(&child)
                                    .and_then(|l| l.database.as_ref())
                                    .and_then(|d| d.parent.as_ref())
                                    == Some(remote))
                            && !children.contains(&child)
                        {
                            children.push(child);
                        }
                    }
                    if children.is_empty() {
                        list = list.child(
                            row()
                                .h(px(TREE_HEIGHT))
                                .flex_shrink_0()
                                .text_color(rgb(MUTED))
                                .pl(px(TREE_START
                                    + TREE_INDENT * (depth + 1) as f32
                                    + TREE_PLACEHOLDER_PAD))
                                .child(NO_SUBPAGES),
                        );
                    }
                    stack.extend(
                        children
                            .into_iter()
                            .rev()
                            .map(|child| (root, child, depth + 1)),
                    );
                }
            }
            if more {
                let showing = self.popup == Some(Popup::PageList(kind));
                list = list.child(
                    side_row(("view-all", section))
                        .track_scroll(&self.outliner.triggers[section])
                        .h(px(FLY_BUTTON))
                        .when(showing, |el| el.bg(rgb(HOVER)))
                        .hover(|e| e.bg(rgb(HOVER)))
                        .text_color(rgb(MUTED))
                        .child(icon("fly-more", SIDE_GLYPH).text_color(rgb(MUTED)))
                        .child(FLY_VIEW)
                        .on_hover(cx.listener(move |s, over: &bool, w, cx| {
                            s.flyout_trigger(kind, *over, false, w, cx)
                        }))
                        .on_click(cx.listener(move |s, _, w, cx| {
                            s.flyout_trigger(kind, true, true, w, cx)
                        })),
                );
            }
        }
        list = list.child(
            side_row("trash")
                .track_scroll(&self.trash.trigger)
                .hover(|e| e.bg(rgba(SIDE_INTERACTIVE)))
                .when(self.popup == Some(Popup::Trash), |e| e.bg(rgb(HOVER)))
                .mt(px(SIDE_TAB_Y))
                .child(icon("trash", SIDE_GLYPH))
                .child(TRASH_TITLE)
                .on_click(cx.listener(|s, _, w, cx| s.open_trash(String::new(), w, cx)))
                .drag_over::<PageDrag>(|e, _, _, _| e.bg(rgba(DROP_ONTO)))
                .on_drop(cx.listener(|s, d: &PageDrag, w, cx| {
                    if s.workspace.movable(d.id)
                        && !s.workspace.pages[d.id].locked
                        && !w.modifiers().alt
                    {
                        s.row_action(d.id, "moveToTrash", w, cx)
                    }
                })),
        );
        list = list.child(
            side_row("customize-sidebar")
                .text_color(rgb(MUTED))
                .mt(px(SIDE_TAB_Y))
                .hover(|el| el.bg(rgba(SIDE_INTERACTIVE)))
                .child(icon("nav-custom", SIDE_GLYPH))
                .child(NAV_CUSTOMIZE)
                .on_click(cx.listener(|s, _, _, cx| {
                    s.panel.customize = true;
                    cx.notify();
                })),
        );
        self.sidebar_frame(list, w, cx)
    }

    fn customize_sidebar(&mut self, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let mut list = column()
            .id("customize-scroll")
            .min_w_0()
            .overflow_hidden()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.list_scroll)
            .px(px(SIDE_TAB_START))
            .gap(px(MENU_GAP));
        let tab = self.workspace.navigation.current();
        for (index, &kind) in tab.sections.iter().enumerate() {
            list =
                list.child(
                    side_row(("edit-section", index))
                        .hover(|el| el.bg(rgba(SIDE_INTERACTIVE)))
                        .child(icon("grip", GRIP_ICON))
                        .child(icon(kind.glyph(), SIDE_GLYPH))
                        .child(div().flex_1().min_w_0().truncate().child(kind.label()))
                        .child(action(("remove-section", index), "sec-remove").on_click(
                            cx.listener(move |s, _, _, cx| {
                                cx.stop_propagation();
                                s.workspace.navigation.current_mut().remove(kind);
                                s.save(cx);
                            }),
                        ))
                        .on_drag(kind, |k, _, _, cx| {
                            cx.new(|_| DragPreview(k.label().into()))
                        })
                        .drag_over::<Section>(|el, _, _, _| el.bg(rgba(DROP_ONTO)))
                        .on_drop(cx.listener(move |s, d: &Section, _, cx| {
                            s.workspace.navigation.current_mut().reorder(*d, index);
                            s.save(cx);
                        })),
                );
        }
        if tab.sections.len() < Section::MENU.len() {
            list = list.child(
                side_row("add-section")
                    .text_color(rgb(MUTED))
                    .child(icon("nav-add", 16.))
                    .child(NAV_ADD_SECTION)
                    .hover(|el| el.bg(rgba(SIDE_INTERACTIVE)))
                    .on_click(cx.listener(|s, e: &ClickEvent, w, cx| {
                        s.menu_anchor = e.position();
                        s.sidebar_menu(SidebarMenu::AddSection, w, cx);
                    })),
            );
        }
        self.sidebar_frame(list, w, cx)
    }

    fn sidebar_frame(
        &mut self,
        list: Stateful<Div>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let show_setup = !self.panel.customize
            && !self.workspace.hide_setup
            && w.viewport_size().height >= px(620.)
            && self.panel.width >= SIDE_MIN;
        let expanded = self.panel.docked();
        let header = if expanded {
            row()
                .h(px(SIDE_TOP))
                .flex_shrink_0()
                .pr(px(SIDE_TOP_END))
                .child(self.app_button(cx))
                .child(
                    tool("panel")
                        .when(self.popup.is_none() && !cx.has_active_drag(), |el| {
                            el.tip(
                                SIDE_CLOSE_LABEL,
                                Some("Ctrl+\\"),
                                TipPlacement::Below,
                                TIP_DELAY,
                            )
                        })
                        .on_click(cx.listener(|s, _, w, cx| s.toggle_sidebar(w, cx))),
                )
                .child(spacer())
                .child(self.side_actions(cx))
        } else {
            row().h(px(0.))
        };
        let search = row()
            .id("open-search")
            .cursor_pointer()
            .gap(px(SIDE_TAB_GAP))
            .font_weight(FontWeight::NORMAL)
            .flex_1()
            .min_w_0()
            .h(px(SIDE_TAB_HEIGHT))
            .rounded(px(SIDE_SEARCH_RADIUS))
            .border_1()
            .border_color(crate::theme::border())
            .text_color(rgb(MUTED))
            .pl(px(SIDE_SEARCH_START))
            .pr(px(SIDE_SEARCH_END))
            .justify_between()
            .hover(|el| el.bg(rgba(SIDE_INTERACTIVE)))
            .child(div().truncate().min_w_0().child(SIDE_SEARCH_LABEL))
            .child(
                hint("Ctrl+K")
                    .flex_shrink_0()
                    .font_weight(FontWeight::MEDIUM),
            )
            .on_click(cx.listener(|s, _, w, cx| s.show(Popup::Search, w, cx)));
        #[cfg(test)]
        let search = search.track_scroll(&self.effects.trigger);
        let search_row = row()
            .mx(px(SIDE_SEARCH_X))
            .flex_shrink_0()
            .mt(px(if expanded {
                SIDE_SEARCH_Y
            } else {
                PEEK_SEARCH_TOP
            }))
            .mb(px(SIDE_SEARCH_Y))
            .child(search);
        let offsets = [
            -self.list_scroll.offset().y,
            self.list_scroll.max_offset().y + self.list_scroll.offset().y,
        ];
        let [top, bottom] = std::array::from_fn(|i| {
            self.panel.list_rules[i].animate(
                f32::from(offsets[i].round() > px(0.)),
                DIVIDER_MS,
                w,
                cx,
            )
        });
        column()
            .w_full()
            .h_full()
            .flex_shrink_0()
            .bg(rgb(SIDE))
            .when(!expanded, |el| {
                el.rounded_r(px(PEEK_RADIUS)).overflow_hidden()
            })
            .text_color(rgb(LABEL))
            .font_weight(FontWeight::NORMAL)
            .child(header)
            .child(search_row)
            .child(self.sidebar_tabs(w, cx))
            .child(
                row()
                    .w_full()
                    .min_w_0()
                    .flex_1()
                    .min_h_0()
                    .items_stretch()
                    .child(list)
                    .child(self.scrollbar("nav-bar", &self.list_scroll, cx))
                    .relative()
                    .when(top > 0., |el| {
                        el.child(
                            div()
                                .absolute()
                                .top_0()
                                .left_0()
                                .right_0()
                                .h(px(1.))
                                .bg(rgb(BORDER))
                                .opacity(top),
                        )
                    })
                    .when(bottom > 0., |el| {
                        el.child(
                            div()
                                .absolute()
                                .bottom_0()
                                .left_0()
                                .right_0()
                                .h(px(1.))
                                .bg(rgb(BORDER))
                                .opacity(bottom),
                        )
                    }),
            )
            .when(show_setup, |el| el.child(self.setup(cx)))
            .when(self.panel.customize, |el| {
                el.child(
                    row()
                        .id("sidebar-done")
                        .cursor_pointer()
                        .justify_center()
                        .h(px(SIDE_TAB_HEIGHT))
                        .mx(px(SIDE_SEARCH_X))
                        .mb(px(SIDE_TAB_START))
                        .rounded(px(MENU_RADIUS))
                        .bg(rgb(BLUE))
                        .text_color(rgb(0xffffff))
                        .child(NAV_DONE)
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.panel.customize = false;
                            cx.notify();
                        })),
                )
            })
            .child(
                row()
                    .h(px(WORKSPACE_HEIGHT))
                    .flex_shrink_0()
                    .border_t_1()
                    .border_color(rgb(BORDER))
                    .px(px(WORKSPACE_PAD))
                    .gap(px(WORKSPACE_GAP))
                    .child(self.workspace_button(cx))
                    .child(
                        button("help")
                            .when(self.popup == Some(Popup::Help), |el| {
                                el.bg(rgba(SIDE_INTERACTIVE))
                            })
                            .size(px(MENU_ROW))
                            .justify_center()
                            .px_0()
                            .when(self.update_available(), |el| {
                                el.rounded_full()
                                    .bg(rgb(BLUE))
                                    .child(icon("page-import", 16.).text_color(rgb(0xffffff)))
                            })
                            .when(!self.update_available(), |el| {
                                el.child(icon("help-control", SIDE_GLYPH).text_color(rgb(MUTED)))
                            })
                            .when(self.popup.is_none(), |el| {
                                el.tracked_tip(
                                    self.help.trigger.clone(),
                                    if self.update_available() {
                                        "Download update · Right-click for help"
                                    } else {
                                        HELP_TIP
                                    },
                                    None,
                                    TipPlacement::Above,
                                    TIP_DELAY,
                                )
                            })
                            .when(self.popup.is_some(), |el| {
                                el.track_scroll(&self.help.trigger)
                            })
                            .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
                            .on_mouse_down(
                                MouseButton::Right,
                                cx.listener(|s, _, w, cx| s.open_help(w, cx)),
                            )
                            .on_click(cx.listener(|s, _, w, cx| {
                                if s.update_available() {
                                    s.show_updates(w, cx)
                                } else {
                                    s.open_help(w, cx)
                                }
                            })),
                    )
                    .child(self.footer_button(cx)),
            )
    }

    pub(super) fn side_actions(&self, cx: &mut Context<Self>) -> Div {
        row()
            .gap(px(if self.panel.docked() {
                WORKSPACE_GAP
            } else {
                PEEK_ACTION_GAP
            }))
            .flex_shrink_0()
            .child(self.inbox_button(cx))
            .child(tool("compose").on_click(cx.listener(|s, _, w, cx| s.create(false, w, cx))))
    }
}

#[derive(Clone)]
struct PageDrag {
    source: Option<Section>,
    id: usize,
    label: String,
}

fn action(id: impl Into<ElementId>, glyph: &str) -> Stateful<Div> {
    button(id)
        .size(px(TREE_ACTION_SIZE))
        .rounded(px(TREE_ACTION_RADIUS))
        .px_0()
        .justify_center()
        .child(icon(glyph, 16.).text_color(rgb(LABEL)))
}
impl Nori {
    pub(super) fn page_row(
        &mut self,
        key: crate::pages::RowKey,
        depth: usize,
        active: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let (section, root, id) = key;
        let manual = if depth == 0 && section == Section::Favorites as usize {
            Some(Section::Favorites)
        } else if depth == 0
            && section == Section::Private as usize
            && self.workspace.navigation.manual_private
        {
            Some(Section::Private)
        } else {
            None
        };
        let anchor = ScrollHandle::new();
        let hit = anchor.clone();
        let name = SharedString::from(format!("side-{section}-{root}-{id}"));
        let hovered = self.page_ui.hover == Some(key);
        let tips = hovered && self.popup.is_none() && !cx.has_active_drag();
        let menu_tip = if section == Section::Favorites as usize {
            TREE_FAVORITE_TIP
        } else if section == Section::Notes as usize {
            TREE_NOTES_TIP
        } else {
            TREE_MORE_TIP
        };
        let open = self.page_ui.expanded.contains(&key);
        let amount = self.page_ui.fades.entry(key).or_default().animate(
            if hovered { 1. } else { 0. },
            SIDE_ROW_MS,
            w,
            cx,
        );
        let turn = self
            .page_ui
            .turns
            .entry(key)
            .or_insert_with(Tween::ease_out)
            .animate(if open { 1. } else { 0. }, TOGGLE_MS, w, cx);
        let p = &self.workspace.pages[id];
        let caret = button((name.clone(), 1usize))
            .px_0()
            .justify_center()
            .size(px(TREE_TOGGLE))
            .rounded(px(TOGGLE_RADIUS))
            .child(
                icon("tree-caret", TREE_ARROW)
                    .text_color(rgb(MUTED))
                    .with_transformation(Transformation::rotate(radians(
                        (turn - 1.) * std::f32::consts::FRAC_PI_2,
                    ))),
            )
            .opacity(amount)
            .on_click(cx.listener(move |s, _, _, cx| {
                cx.stop_propagation();
                if !s.page_ui.expanded.remove(&key) {
                    s.page_ui.expanded.insert(key);
                }
                cx.notify()
            }));
        let slot = row()
            .w(px(TREE_SLOT))
            .h(px(TREE_ICON_HEIGHT))
            .relative()
            .justify_center()
            .flex_shrink_0()
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .opacity(1. - amount)
                    .child(page_icon(p.display_icon())),
            )
            .child(caret);
        side_row(name.clone())
            .w_full()
            .min_w_0()
            .overflow_hidden()
            .gap_0()
            .pl(px(TREE_START + TREE_INDENT * depth as f32))
            .py(px(TREE_TOP))
            .bg(rgba(SIDE_INTERACTIVE).opacity(if active { 1. } else { amount }))
            .when(active, |el| el.text_color(rgb(TEXT)))
            .on_hover(cx.listener(move |s, b: &bool, _, cx| {
                if *b {
                    s.page_ui.hover = Some(key)
                } else if s.page_ui.hover == Some(key) {
                    s.page_ui.hover = None
                }
                cx.notify()
            }))
            .child(slot.mr(px(TREE_GAP)))
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .when(!hovered && amount == 0., |el| el.truncate())
                    .child(p.name().to_owned()),
            )
            .when(amount > 0. || hovered, |el| {
                el.child(
                    row()
                        .opacity(amount)
                        .flex_shrink_0()
                        .gap(px(TREE_ACTION_GAP))
                        .pl(px(TREE_ACTION_PAD))
                        .when(!p.locked, |e| {
                            e.child(
                                action((name.clone(), 2usize), "plus")
                                    .when(tips, |el| {
                                        el.tip(TREE_ADD_TIP, None, TipPlacement::Below, TIP_DELAY)
                                    })
                                    .ml(px(TREE_ACTION_MARGIN))
                                    .on_click(cx.listener(move |s, _, w, cx| {
                                        cx.stop_propagation();
                                        s.page_ui.expanded.insert(key);
                                        s.new_child(id, None, w, cx)
                                    })),
                            )
                        })
                        .child(
                            action((name, 3usize), "more")
                                .when(tips, |el| {
                                    el.tip(menu_tip, None, TipPlacement::Below, TIP_DELAY)
                                })
                                .on_click(cx.listener(move |s, e: &ClickEvent, w, cx| {
                                    cx.stop_propagation();
                                    s.open_row(id, section == 0 && root == id, e.position(), w, cx)
                                })),
                        ),
                )
            })
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |s, e: &MouseDownEvent, w, cx| {
                    cx.stop_propagation();
                    s.open_row(id, section == 0 && root == id, e.position, w, cx)
                }),
            )
            .on_drag(
                PageDrag {
                    source: manual,
                    id,
                    label: p.name().to_owned(),
                },
                |drag, _, _, cx| cx.new(|_| DragPreview(drag.label.clone())),
            )
            .when(manual.is_some(), |el| el.track_scroll(&anchor))
            .when(!p.locked || manual.is_some(), |el| {
                let locked = p.locked;
                el.drag_over::<PageDrag>(move |s, d, w, _| {
                    if d.id == id {
                        return s;
                    }
                    if manual.is_some() && manual == d.source {
                        let r = hit.bounds();
                        let gap = if manual == Some(Section::Favorites) {
                            r.size.height * 0.5
                        } else {
                            px(DROP_ONTO_INSET)
                        };
                        let y = w.mouse_position().y;
                        if y < r.top() + gap
                            || manual == Some(Section::Favorites) && y == r.center().y
                        {
                            return s.border_t(px(DROP_LINE)).border_color(rgba(DROP_COLOR));
                        }
                        if y > r.bottom() - gap {
                            return s.border_b(px(DROP_LINE)).border_color(rgba(DROP_COLOR));
                        }
                    }
                    if !locked { s.bg(rgba(0x2383e22b)) } else { s }
                })
                .on_drop(cx.listener(move |s, d: &PageDrag, w, cx| {
                    if let Some(kind) = manual
                        && d.source == manual
                    {
                        let rect = anchor.bounds();
                        let gap = if kind == Section::Favorites {
                            rect.size.height * 0.5
                        } else {
                            px(DROP_ONTO_INSET)
                        };
                        let y = w.mouse_position().y;
                        if kind == Section::Favorites
                            || y < rect.top() + gap
                            || y > rect.bottom() - gap
                        {
                            if s.workspace
                                .reorder_section(kind, d.id, id, y > rect.center().y)
                            {
                                s.save(cx);
                            }
                            return;
                        }
                    }
                    if locked || d.id == id {
                        return;
                    }
                    s.page_ui.expanded.insert(key);
                    s.choose_destination(crate::pages::Destination::Move(d.id), Some(id), w, cx)
                }))
            })
            .on_click(
                cx.listener(move |s, e: &ClickEvent, w, cx| {
                    s.open(id, e.modifiers().control, w, cx)
                }),
            )
    }
}
