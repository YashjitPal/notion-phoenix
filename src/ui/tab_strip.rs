use super::*;
use crate::tabs::Command;

fn tab_width(available: f32, count: usize, pinned: usize) -> f32 {
    if pinned == count {
        return TAB_PIN;
    }
    ((available - pinned as f32 * TAB_PIN) / (count - pinned) as f32).clamp(TAB_MIN, TAB_MAX)
}

fn tab_background(active: bool, hovered: bool) -> Hsla {
    let mut bg = Hsla::from(if active {
        gpui::rgb(if crate::theme::is_light() {
            0xeeeeec
        } else {
            0x262626
        })
    } else {
        rgb(CANVAS)
    });
    if !active && hovered {
        let change = TAB_HOVER_LIGHTNESS / 100.;
        bg.l += if crate::theme::is_light() {
            -change
        } else {
            change
        };
    }
    bg
}

fn fade(color: Hsla, width: f32) -> Div {
    div()
        .absolute()
        .right_0()
        .top_0()
        .bottom(px(TAB_RULE))
        .w(px(width))
        .bg(linear_gradient(
            90.,
            linear_color_stop(color.opacity(0.), 0.),
            linear_color_stop(color, 1.),
        ))
}

// Windows GPUI gives discrete wheels in lines, while the desktop tab view
// receives pixel deltas. Keep horizontal scrolling native on precision devices.
fn vertical_wheel(delta: ScrollDelta) -> f32 {
    let dy = match delta {
        ScrollDelta::Lines(v) => v.y * 40.,
        ScrollDelta::Pixels(v) => f32::from(v.y),
    };
    if dy.abs() > TAB_WHEEL_THRESHOLD {
        dy
    } else {
        0.
    }
}

impl Nori {
    pub(super) fn tab_strip(
        &mut self,
        available: f32,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let count = self.tabs.len();
        let pinned = self.pin_count();
        let normal = tab_width(available, count, pinned);
        let mut tabs = row()
            .id("tabs")
            .track_scroll(&self.tab_scroll)
            .min_w_0()
            .h_full()
            .overflow_x_scroll()
            .restrict_scroll_to_axis()
            .on_scroll(cx.listener(|s, event: &ScrollEvent, _, cx| {
                let dx = vertical_wheel(event.delta);
                let limit = s.tab_scroll.max_offset().x;
                if limit <= px(0.) {
                    return;
                }
                if dx != 0. {
                    let x = (s.tab_scroll.offset().x + px(dx)).clamp(-limit, px(0.));
                    s.tab_scroll.set_offset(point(x, px(0.)));
                    cx.notify();
                }
                if dx != 0. || event.delta.pixel_delta(px(TAB_LINE)).x != px(0.) {
                    s.dismiss_token(cx);
                }
            }));
        let (dim, close_hover) = if crate::theme::is_light() {
            (TAB_LIGHT_DIM, TAB_LIGHT_HOVER)
        } else {
            (TAB_DARK_DIM, TAB_DARK_HOVER)
        };
        let mut offset = 0.;
        let mut layout = 0.;
        let slide = DEFAULT_SLIDE || std::env::var_os("NORI_TAB_SLIDE").is_some();
        for (i, tab) in self.tabs.iter_mut().enumerate() {
            let target = if tab.pinned { TAB_PIN } else { normal };
            let ms = if slide { SLIDE_MS } else { 0. };
            let x = tab.ui.offset.animate(offset, ms, w, cx);
            let width = tab.ui.width.animate(target, ms, w, cx);
            let active = i == self.active;
            let hover = tab.ui.hovered && self.tab_drag.is_none();
            let p = &self.workspace.pages[tab.id];
            let bg = tab_background(active, hover);
            let pad = (width * PAD_PERCENT / 100.).clamp(PAD_MIN, PAD_MAX);
            // Pinned pages without a custom icon keep their short title.
            let show_icon = tab.library.is_some()
                || !p.icon.is_empty()
                || (!tab.pinned && !p.display_icon().is_empty());
            let icon_only = tab.pinned && show_icon;
            let closable = !tab.pinned && (active || width > CLOSE_THRESHOLD);
            let alpha =
                tab.ui
                    .close
                    .animate(if hover && closable { 1. } else { 0. }, CLOSE_MS, w, cx);
            let edge = self
                .tab_drag
                .filter(|(from, edge)| *edge != *from && *edge != *from + 1)
                .map(|(_, edge)| edge);
            let mut item = row()
                .id(("tab", i))
                .track_scroll(&tab.ui.bounds)
                .relative()
                .left(px(x - layout))
                .h_full()
                .w(px(width))
                .flex_shrink_0()
                .overflow_hidden()
                .text_color(rgb(if active || hover { TEXT } else { LABEL }))
                .font_weight(if active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight(TAB_WEIGHT)
                })
                .line_height(px(TAB_LINE))
                // Keep the full-height drag target while painting a floating tab.
                .child(
                    div()
                        .absolute()
                        .left(px(2.))
                        .right(px(2.))
                        .top(px(6.))
                        .bottom(px(6.))
                        .rounded(px(6.))
                        .bg(bg),
                )
                .child(
                    row()
                        .relative()
                        .flex_1()
                        .min_w_0()
                        .h(px(28.))
                        .mx(px(pad))
                        .when(icon_only, |e| e.justify_center())
                        .when(show_icon, |e| {
                            let glyph = if tab.library.is_some() {
                                row().justify_center().child(icon("library", TAB_FAVICON))
                            } else {
                                icons::page_symbol(p.display_icon(), TAB_FAVICON)
                            };
                            e.child(
                                glyph
                                    .size(px(TAB_FAVICON))
                                    .flex_shrink_0()
                                    .when(!icon_only, |d| d.mr(px(ICON_GAP)))
                                    .opacity(if active || hover { 1. } else { ICON_DIM / 100. }),
                            )
                        })
                        .when(!icon_only, |e| {
                            let name = if tab.library.is_some() {
                                LIBRARY
                            } else {
                                p.name()
                            };
                            e.child(
                                div()
                                    .min_w_0()
                                    .whitespace_nowrap()
                                    .overflow_hidden()
                                    .when(active, |el| el.truncate())
                                    .child(name.to_owned()),
                            )
                            .when(!active, |el| el.child(fade(bg, TITLE_FADE)))
                        }),
                )
                .on_hover(cx.listener(move |s, over: &bool, _, cx| {
                    if let Some(tab) = s.tabs.get_mut(i) {
                        tab.ui.hovered = *over;
                        cx.notify()
                    }
                }))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |s, _, w, cx| {
                        s.select_tab(i, w, cx);
                        s.tab_drag = Some((i, i));
                        cx.notify()
                    }),
                )
                .on_mouse_down(
                    MouseButton::Middle,
                    cx.listener(move |s, _, w, cx| {
                        cx.stop_propagation();
                        s.close_tab(i, w, cx)
                    }),
                )
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |s, e: &MouseDownEvent, w, cx| {
                        cx.stop_propagation();
                        s.menu_anchor = e.position;
                        s.menu_selection = None;
                        s.show(Popup::TabMenu(i), w, cx)
                    }),
                )
                .on_mouse_move(cx.listener(move |s, e: &MouseMoveEvent, _, cx| {
                    if e.pressed_button.is_none() {
                        s.hover_tab(i, cx);
                    }
                    if let Some((from, old)) = s.tab_drag
                        && e.pressed_button == Some(MouseButton::Left)
                        && let Some(bounds) = s.tab_scroll.bounds_for_item(i)
                    {
                        let right = e.position.x > bounds.center().x + s.tab_scroll.offset().x;
                        let dest = if from < pinned {
                            (i + usize::from(right)).min(pinned)
                        } else {
                            (i + usize::from(right)).max(pinned)
                        };
                        if dest != old {
                            s.tab_drag = Some((from, dest));
                            cx.notify()
                        }
                    }
                }));
            if closable {
                item = item.child(
                    row()
                        .absolute()
                        .top(px((TAB_HEIGHT - CLOSE_AREA) / 2.))
                        .right(px(TAB_CLOSE_INSET))
                        .size(px(CLOSE_AREA))
                        .justify_center()
                        .rounded(px(5.))
                        .bg(bg)
                        .opacity(alpha)
                        .when(width > CLOSE_THRESHOLD, |el| {
                            el.child(fade(bg, CLOSE_FADE).right(px(CLOSE_AREA)))
                        })
                        .child(
                            row()
                                .id(("close", i))
                                .cursor_pointer()
                                .rounded(px(CLOSE_RADIUS))
                                .p(px(CLOSE_PAD))
                                .hover(move |el| el.bg(gpui::rgba(close_hover)))
                                .child(icon("tab-close", CLOSE_SIZE).text_color(gpui::rgb(dim)))
                                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                                .on_click(cx.listener(move |s, _, w, cx| {
                                    cx.stop_propagation();
                                    s.close_tab(i, w, cx)
                                })),
                        ),
                );
            }
            // Each item clips its children. Paint the two halves on either
            // side of a shared boundary and the full stripe at an outer edge.
            if edge == Some(i) || edge == Some(i + 1) {
                let outside = edge == Some(0) || edge == Some(count);
                item = item.child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .w(px(if outside { TAB_DROP_W } else { TAB_DROP_HALF }))
                        .bg(gpui::rgba(TAB_DROP_COLOR))
                        .when(edge == Some(i), |e| e.left_0())
                        .when(edge != Some(i), |e| e.right_0()),
                );
            }
            tabs = tabs.child(item);
            offset += target;
            layout += width;
        }
        tabs
    }

    pub(super) fn history_popup(
        &self,
        forward: bool,
        frame: MenuFrame,
        w: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let viewport = w.viewport_size();
        let anchor = point(
            px(self.panel.reserved + TAB_HISTORY_X),
            px(tab_height(w) + TAB_HISTORY_Y),
        );
        let mut panel = frame
            .panel()
            .id("tab-history")
            .min_w(px(TAB_HISTORY_MIN))
            .max_w((viewport.width - anchor.x - px(MENU_PAD)).max(px(TAB_HISTORY_MIN)))
            .max_h(viewport.height * (TAB_HISTORY_HEIGHT / 100.))
            .overflow_y_scroll()
            .track_scroll(&self.results_scroll)
            .occlude()
            .on_mouse_down_out(cx.listener(|s, _, _, cx| {
                s.popup = None;
                cx.notify()
            }));
        for (index, location) in self.history_entries(forward).enumerate() {
            let (text, symbol) = match location {
                Location::Page(id) => {
                    let p = &self.workspace.pages[id];
                    (p.name(), Some(p.icon.as_str()))
                }
                Location::Library(view) => (view.label(), None),
            };
            panel = panel.child(
                frame
                    .item(("history-row", index))
                    .when(self.menu_selection == Some(index), |el| el.bg(rgb(HOVER)))
                    .when_some(symbol, |el, symbol| {
                        el.child(icons::page_symbol(symbol, TAB_HISTORY_ICON))
                    })
                    .child(div().min_w_0().truncate().child(text.to_owned()))
                    .on_mouse_move(cx.listener(move |s, _, _, cx| {
                        if s.menu_selection != Some(index) {
                            s.menu_selection = Some(index);
                            cx.notify()
                        }
                    }))
                    .on_click(cx.listener(move |s, e: &ClickEvent, w, cx| {
                        cx.stop_propagation();
                        s.follow_history(forward, index, e.modifiers().control, w, cx)
                    })),
            );
        }
        div().absolute().inset_0().id("history-overlay").child(
            anchored()
                .position(anchor)
                .anchor(Anchor::TopLeft)
                .snap_to_window_with_margin(px(MENU_PAD))
                .child(self.popup_layers[0].wrap(panel, Origin::TopLeft, frame)),
        )
    }

    pub(super) fn tab_menu(&self, i: usize, w: &Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let rows = self.tab_commands(i);
        let groups = self.popup == Some(Popup::Groups);
        let height = (rows
            .iter()
            .map(|r| if r.action.is_some() { GROUP_ROW } else { 9. })
            .sum::<f32>()
            + 12.)
            .min(f32::from(w.viewport_size().height) * GROUP_MAX_HEIGHT / 100.);
        let left = f32::from(self.menu_anchor.x)
            .min(f32::from(w.viewport_size().width) - GROUP_WIDTH - 6.)
            .max(6.);
        let top = if groups {
            tab_height(w)
        } else {
            f32::from(self.menu_anchor.y)
        }
        .min(f32::from(w.viewport_size().height) - height - 5.)
        .max(5.);
        let mut panel = menu()
            .id("tab-popup")
            .occlude()
            .absolute()
            .top(px(top))
            .left(px(left))
            .w(px(GROUP_WIDTH))
            .max_h(px(height))
            .overflow_y_scroll()
            .text_size(px(GROUP_FONT))
            .on_click(|_, _, cx| cx.stop_propagation());
        for (j, r) in rows.into_iter().enumerate() {
            let Some(cmd) = r.action else {
                panel = panel.child(
                    div()
                        .h(px(1.))
                        .flex_shrink_0()
                        .my(px(4.))
                        .bg(crate::theme::border()),
                );
                continue;
            };
            panel = panel.child(
                row()
                    .id(("tab-command", j))
                    .h(px(GROUP_ROW))
                    .flex_shrink_0()
                    .px(px(10.))
                    .gap(px(8.))
                    .rounded(px(5.))
                    .child(div().flex_1().truncate().child(r.label))
                    .when(cmd == Command::Move, |e| e.child(icon("right", 15.)))
                    .when(cmd == Command::Switch(self.group), |e| {
                        e.child(icon("check", 16.))
                    })
                    .when(!r.enabled, |e| e.text_color(rgb(MUTED)))
                    .when(r.enabled, |e| {
                        e.cursor_pointer()
                            .when(self.menu_selection == Some(j), |e| e.bg(rgb(HOVER)))
                            .on_hover(cx.listener(move |s, over: &bool, _, cx| {
                                if *over {
                                    s.menu_selection = Some(j);
                                    cx.notify()
                                }
                            }))
                            .on_click(cx.listener(move |s, _, w, cx| {
                                cx.stop_propagation();
                                s.run_tab_command(i, cmd, w, cx)
                            }))
                    }),
            );
        }
        self.tab_overlay(panel, cx)
    }

    pub(super) fn group_prompt(&self, w: &Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let left = f32::from(self.menu_anchor.x)
            .min(f32::from(w.viewport_size().width) - GROUP_WIDTH - 6.)
            .max(6.);
        let panel = menu()
            .id("group-name")
            .occlude()
            .absolute()
            .top(px(tab_height(w)))
            .left(px(left))
            .w(px(GROUP_WIDTH))
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(div().p(px(6.)).text_color(rgb(LABEL)).child(
                if self.popup == Some(Popup::NameGroup(None)) {
                    "Rename tab group"
                } else {
                    "Create new tab group"
                },
            ))
            .child(
                row()
                    .h(px(32.))
                    .px(px(6.))
                    .rounded(px(6.))
                    .border_1()
                    .border_color(rgb(BLUE))
                    .child(div().min_w_0().flex_1().child(self.group_input.clone()))
                    .child(
                        tool("check").on_click(cx.listener(|s, _, w, cx| s.commit_group(w, cx))),
                    ),
            );
        self.tab_overlay(panel, cx)
    }
    fn tab_overlay(&self, panel: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        div()
            .id("tab-dismiss")
            .absolute()
            .inset_0()
            .occlude()
            .child(panel)
            .on_click(cx.listener(|s, _, w, cx| {
                s.popup = None;
                s.focus.focus(w, cx);
                cx.notify()
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::tab_width;
    #[test]
    fn widths_reserve_pins_and_allow_overflow() {
        assert_eq!(tab_width(500., 4, 1), (500. - 36.) / 3.);
        assert_eq!(tab_width(300., 2, 2), 36.);
        assert_eq!(tab_width(34., 10, 1), 36.);
        assert_eq!(tab_width(1200., 3, 0), 200.);
    }
}
