//! Meeting setup and the disconnected calendar provider chooser.
//! This workspace has no account identity. Calendar providers and recording
//! permissions are never inferred from the host's Notion installation.
use super::*;
use std::{collections::HashMap, sync::Arc};

#[derive(Default)]
pub(crate) struct CalendarUi {
    pub upcoming: ScrollHandle,
    pub tasks: [ScrollHandle; 4],
    pub progress: ScrollHandle,
    pub dismiss: ScrollHandle,
    pub setup_panel: ScrollHandle,
    pub connect: ScrollHandle,
    pub provider_panel: ScrollHandle,
    pub choices: [ScrollHandle; 3],
    pub layers: [PopupLayer; 4],
    pub providers: bool,
    pub feedback: bool,
    pub selected: Option<usize>,
    pub step: Option<SetupStep>,
    previous: Option<FocusHandle>,
    progress_motion: Tween,
    logos: HashMap<(usize, i32), Arc<RenderImage>>,
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum SetupStep {
    Permissions,
    Calendar,
}

impl CalendarUi {
    fn logo(&mut self, index: usize, side: f32, w: &Window, cx: &App) -> Div {
        let pixels = (side * w.scale_factor()).ceil() as i32;
        let renderer = cx.svg_renderer();
        let image = self.logos.entry((index, pixels)).or_insert_with(|| {
            let tree = renderer
                .parse_svg(CALENDAR_LOGOS[index].as_bytes())
                .expect("validated calendar vector");
            let n = DevicePixels(pixels);
            renderer
                .render_parsed(&tree, SvgSize::ExactSize(size(n, n)))
                .expect("calendar logo raster")
        });
        div()
            .size(px(side))
            .flex_shrink_0()
            .child(img(image.clone()).size_full())
    }
}

impl Nori {
    pub(super) fn setup(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        // Desktop installation is the only completed step in a disconnected
        // local workspace. Viewing steps never grants access or changes status.
        let done = [true, false, false, false];
        let progress = done.iter().filter(|&&v| v).count() as f32 / done.len() as f32;
        column()
            .id("setup")
            .group("setup")
            .flex_shrink_0()
            .mx(px(SETUP_MARGIN + TREE_START))
            .my(px(SETUP_MARGIN))
            .p(px(SETUP_PAD))
            .gap(px(SETUP_GAP))
            .rounded(px(SETUP_RADIUS))
            .border_1()
            .border_color(rgba(SIDE_DIVIDER_COLOR))
            .bg(rgb(SIDE))
            .text_size(px(TREE_FONT))
            .line_height(px(INBOX_BODY_LINE))
            .child(
                column()
                    .child(
                        row()
                            .items_start()
                            .gap(px(SETUP_HEAD_GAP))
                            .pt(px(SETUP_TOP))
                            .px(px(SETUP_INSET))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(MUTED))
                                    .child(SETUP_TITLE),
                            )
                            .child(
                                button("hide-setup")
                                    .size(px(SETUP_DISMISS))
                                    .px_0()
                                    .justify_center()
                                    .opacity(0.)
                                    .group_hover("setup", |el| el.opacity(1.))
                                    .tracked_tip(
                                        self.calendar_ui.dismiss.clone(),
                                        SETUP_HIDE,
                                        None,
                                        TipPlacement::Above,
                                        TIP_DELAY,
                                    )
                                    .child(icon("tab-close", 16.))
                                    .on_click(cx.listener(|s, _, _, cx| {
                                        s.workspace.hide_setup = true;
                                        s.save(cx)
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .pt(px(SETUP_BAR_TOP))
                            .pb(px(SETUP_BAR_BOTTOM))
                            .px(px(SETUP_INSET))
                            .child(
                                div()
                                    .h(px(SETUP_TRACK_H))
                                    .rounded(px(SETUP_TRACK_R))
                                    .bg(rgba(SIDE_INTERACTIVE))
                                    .child(
                                        div()
                                            .id("setup-progress")
                                            .h_full()
                                            .w(relative(progress))
                                            .rounded(px(SETUP_FILL_R))
                                            .bg(rgb(SETUP_DISABLED))
                                            .track_scroll(&self.calendar_ui.progress),
                                    ),
                            ),
                    ),
            )
            .child(column().gap(px(SETUP_LIST_GAP)).children(
                SETUP_TASKS.into_iter().enumerate().map(|(i, label)| {
                    let complete = done[i];
                    row()
                        .id(("setup-task", i))
                        .track_scroll(&self.calendar_ui.tasks[i])
                        .min_h(px(SETUP_TASK_H))
                        .px(px(SETUP_INSET))
                        .gap(px(SETUP_ICON_GAP))
                        .rounded(px(SETUP_TASK_R))
                        .child(
                            icon(
                                if complete {
                                    "pill-checkmarkCircleFill"
                                } else {
                                    "setup-blank"
                                },
                                SIDE_GLYPH,
                            )
                            .text_color(rgb(MUTED)),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .when(complete, |el| {
                                    el.line_through().text_color(rgb(SETUP_DISABLED))
                                })
                                .child(label),
                        )
                        .when(!complete, |el| {
                            el.cursor_pointer()
                                .hover(|h| h.bg(rgba(SIDE_INTERACTIVE)))
                                .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
                                .on_click(cx.listener(move |s, _, w, cx| {
                                    let step = if i == 1 {
                                        SetupStep::Permissions
                                    } else {
                                        SetupStep::Calendar
                                    };
                                    s.show_calendar(Some(step), w, cx)
                                }))
                        })
                }),
            ))
    }

    pub(super) fn show_calendar(
        &mut self,
        step: Option<SetupStep>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.calendar_ui.previous = w.focused(cx);
        self.calendar_ui.step = step;
        self.calendar_ui.providers = step.is_none();
        self.calendar_ui.feedback = false;
        self.calendar_ui.selected = None;
        self.calendar_ui.progress_motion = Tween::ease_out();
        self.calendar_ui
            .progress_motion
            .animate(0., SETUP_DOT_MS, w, cx);
        self.show(Popup::Calendar, w, cx);
    }
    fn close_calendar(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let state = &mut self.calendar_ui;
        state.selected = None;
        state.feedback = false;
        if state.providers && state.step.is_some() {
            state.providers = false;
        } else {
            self.popup = None;
            state.providers = false;
            state.step = None;
            if let Some(old) = state.previous.take() {
                old.focus(w, cx);
            }
        }
        cx.notify()
    }
    fn calendar_action(&mut self, cx: &mut Context<Self>) {
        if self.calendar_ui.providers || self.calendar_ui.step == Some(SetupStep::Permissions) {
            self.calendar_ui.feedback = true;
        } else {
            self.calendar_ui.providers = true;
            self.calendar_ui.feedback = false;
            self.calendar_ui.selected = None;
        }
        cx.notify()
    }
    pub(crate) fn calendar_key(
        &mut self,
        e: &KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.popup != Some(Popup::Calendar) {
            return false;
        }
        let providers = self.calendar_ui.providers;
        let n = if providers {
            PROVIDER_LABELS.len()
        } else if self.calendar_ui.step == Some(SetupStep::Permissions) {
            SETUP_PERMISSIONS.len() + 1
        } else {
            2
        };
        let current = self.calendar_ui.selected;
        match e.keystroke.key.as_str() {
            "escape" => self.close_calendar(w, cx),
            "up" | "down" | "tab" => {
                let backwards = e.keystroke.key == "up" || e.keystroke.modifiers.shift;
                self.calendar_ui.selected = Some(if backwards {
                    current.map_or(n - 1, |i| (i + n - 1) % n)
                } else {
                    current.map_or(0, |i| (i + 1) % n)
                });
                cx.notify()
            }
            "space" | "enter" => {
                if !providers && current == Some(n - 1) {
                    self.close_calendar(w, cx)
                } else if !providers || current.is_some() {
                    self.calendar_action(cx)
                }
            }
            _ => {}
        }
        true
    }

    fn provider_content(&mut self, w: &mut Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let available = w.viewport_size();
        let state = &mut self.calendar_ui;
        let connector = row()
            .gap(px(PROVIDER_ICON_GAP))
            .child(state.logo(0, INBOX_EMPTY_ICON, w, cx))
            .child(icon("setup-link", SIDE_GLYPH))
            .child(state.logo(1, INBOX_EMPTY_ICON, w, cx));
        let mut choices = column().w_full().gap(px(PROVIDER_ICON_GAP));
        for (i, label) in PROVIDER_LABELS.into_iter().enumerate() {
            let mark = state.logo(i + 2, SIDE_GLYPH, w, cx);
            choices = choices.child(
                row()
                    .id(("calendar-provider", i))
                    .cursor_pointer()
                    .w_full()
                    .h(px(PROVIDER_H))
                    .flex_shrink_0()
                    .rounded(px(PROVIDER_R))
                    .px(px(PROVIDER_ICON_GAP))
                    .gap(px(PROVIDER_ICON_GAP))
                    .border_1()
                    .border_color(rgba(SIDE_DIVIDER_COLOR))
                    .track_scroll(&state.choices[i])
                    .hover(|h| h.bg(rgba(SIDE_INTERACTIVE)))
                    .when(state.selected == Some(i), |el| {
                        el.border_color(rgb(SETUP_BLUE))
                    })
                    .child(mark)
                    .child(
                        div()
                            .flex_1()
                            .text_center()
                            .font_weight(FontWeight::MEDIUM)
                            .child(label),
                    )
                    .on_click(cx.listener(|s, _, _, cx| {
                        cx.stop_propagation();
                        s.calendar_action(cx)
                    })),
            );
        }
        column()
            .id("calendar-providers")
            .occlude()
            .track_scroll(&state.provider_panel)
            .w(px(PROVIDER_W).min((available.width - px(SETUP_GUTTER)).max(px(1.))))
            .max_h((available.height - px(tab_height(w) + SETUP_GUTTER)).max(px(1.)))
            .overflow_y_scroll()
            .px(px(PROVIDER_X))
            .py(px(PROVIDER_Y))
            .rounded(px(DIALOG_RADIUS))
            .shadow(dialog::shadow())
            .bg(rgb(POPOVER))
            .items_center()
            .gap(px(PROVIDER_GAP))
            .text_size(px(TREE_FONT))
            .line_height(px(INBOX_BODY_LINE))
            .child(
                column()
                    .w_full()
                    .max_w(px(PROVIDER_HEAD_W))
                    .pt(px(PROVIDER_HEAD_GAP))
                    .flex_shrink_0()
                    .items_center()
                    .gap(px(PROVIDER_HEAD_GAP))
                    .child(connector)
                    .child(
                        column()
                            .w_full()
                            .gap(px(PROVIDER_COPY_GAP))
                            .text_center()
                            .child(
                                div()
                                    .text_size(px(SETUP_TITLE_FONT))
                                    .line_height(px(SETUP_TITLE_LINE))
                                    .font_weight(FontWeight::BOLD)
                                    .child(PROVIDER_TITLE),
                            )
                            .child(div().text_color(rgb(LABEL)).child(PROVIDER_SUB)),
                    ),
            )
            .child(choices.flex_shrink_0())
            .when(state.feedback, |el| {
                el.child(local_message(
                    "Calendar sign-in is unavailable in this local workspace.",
                ))
            })
            .on_click(|_, _, cx| cx.stop_propagation())
    }

    fn setup_content(
        &mut self,
        step: SetupStep,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let viewport = w.viewport_size();
        let calendar = step == SetupStep::Calendar;
        let state = &mut self.calendar_ui;
        let active = state.progress_motion.animate(1., SETUP_DOT_MS, w, cx);
        let selected = state.selected.filter(|_| !state.providers);
        let dots = row()
            .absolute()
            .top(px(SETUP_DOT_TOP))
            .left_0()
            .right_0()
            .justify_center()
            .h(px(SETUP_PROGRESS_H))
            .gap(px(SETUP_DOT_GAP))
            .children((0..3).map(|i| {
                div()
                    .size(px(SETUP_DOT))
                    .rounded_full()
                    .bg(rgb(SETUP_DISABLED))
                    .when(i == 0, |el| {
                        el.w(px(SETUP_DOT + (SETUP_ACTIVE_DOT - SETUP_DOT) * active))
                            .bg(rgb(SETUP_BLUE))
                    })
            }));
        let mut body = column()
            .flex_1()
            .min_h_0()
            .gap(px(SETUP_FEATURE_GAP))
            .id("setup-body")
            .overflow_y_scroll()
            .child(
                div()
                    .flex_shrink_0()
                    .text_size(px(SETUP_TITLE_FONT))
                    .line_height(px(SETUP_TITLE_LINE))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(if calendar {
                        SETUP_CALENDAR
                    } else {
                        SETUP_ACCESS
                    }),
            );
        if calendar {
            let icons = ["setup-calendar", "setup-notes", "setup-share"];
            body = body.child(column().flex_shrink_0().children(
                SETUP_FEATURES.into_iter().enumerate().map(|(i, label)| {
                    row()
                        .items_start()
                        .gap(px(FEATURE_GAP))
                        .flex_shrink_0()
                        .child(
                            div()
                                .mt(px((FEATURE_LINE - SAMPLE_ICON) * 0.5
                                    + if i == 0 { 0. } else { FEATURE_PAD }))
                                .child(icon(icons[i], SAMPLE_ICON)),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .pb(px(FEATURE_PAD))
                                .when(i != 0, |el| {
                                    el.pt(px(FEATURE_PAD))
                                        .border_t_1()
                                        .border_color(rgba(SIDE_DIVIDER_COLOR))
                                })
                                .child(label),
                        )
                }),
            ));
        } else {
            body = body.child(
                div()
                    .flex_shrink_0()
                    .text_color(rgb(LABEL))
                    .child(SETUP_ACCESS_DESC),
            );
            for (i, label) in SETUP_PERMISSIONS.into_iter().enumerate() {
                body = body.child(
                    row()
                        .flex_shrink_0()
                        .gap(px(PROVIDER_ICON_GAP))
                        .p(px(FEATURE_GAP))
                        .border_1()
                        .border_color(rgba(SIDE_DIVIDER_COLOR))
                        .rounded(px(SETUP_RADIUS))
                        .child(icon(["setup-mic", "setup-audio"][i], SAMPLE_ICON))
                        .child(div().flex_1().min_w_0().child(label))
                        .child(
                            button(("request-permission", i))
                                .h(px(SETUP_CTA_H))
                                .rounded(px(SETUP_CTA_R))
                                .text_size(px(TREE_FONT))
                                .border_1()
                                .border_color(rgba(SIDE_DIVIDER_COLOR))
                                .when(selected == Some(i), |el| el.border_color(rgb(SETUP_BLUE)))
                                .child(SETUP_ENABLE)
                                .on_click(cx.listener(|s, _, _, cx| {
                                    cx.stop_propagation();
                                    s.calendar_action(cx)
                                })),
                        ),
                );
            }
            if state.feedback {
                body = body.child(local_message(
                    "Audio capture is unavailable in this local workspace.",
                ));
            }
        }
        let left = column()
            .relative()
            .w(relative(0.5))
            .flex_shrink_0()
            .pt(px(SETUP_BODY_TOP))
            .pb(px(SETUP_BOTTOM))
            .px(px(SETUP_BODY_X))
            .gap(px(SETUP_BODY_GAP))
            .child(dots)
            .child(body)
            .when(calendar, |el| {
                el.child(
                    row()
                        .id("setup-connect")
                        .cursor_pointer()
                        .justify_center()
                        .track_scroll(&state.connect)
                        .h(px(SETUP_CTA_H))
                        .w_full()
                        .flex_shrink_0()
                        .rounded(px(SETUP_CTA_R))
                        .bg(rgb(SETUP_BLUE))
                        .text_color(rgb(SETUP_INK))
                        .font_weight(FontWeight::MEDIUM)
                        .text_size(px(TREE_FONT))
                        .hover(|el| el.opacity(0.9))
                        .when(selected == Some(0), |el| {
                            el.border_1().border_color(rgb(SETUP_INK))
                        })
                        .child(SETUP_CONNECT)
                        .on_click(cx.listener(|s, _, _, cx| {
                            cx.stop_propagation();
                            s.calendar_action(cx)
                        })),
                )
            });
        row()
            .id("setup-panel")
            .relative()
            .occlude()
            .items_stretch()
            .track_scroll(&state.setup_panel)
            .w(px(SETUP_WIDTH).min((viewport.width - px(SETUP_GUTTER)).max(px(1.))))
            .h(px(SETUP_HEIGHT)
                .min((viewport.height - px(tab_height(w) + SETUP_GUTTER)).max(px(1.))))
            .overflow_hidden()
            .rounded(px(SETUP_MODAL_R))
            .shadow(dialog::shadow())
            .bg(rgb(POPOVER))
            .text_size(px(DIALOG_FONT))
            .line_height(px(FEATURE_LINE))
            .child(left)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .overflow_hidden()
                    .bg(rgb(SIDE))
                    .child(if calendar {
                        sample_sidebar()
                    } else {
                        sample_transcript()
                    }),
            )
            .child(
                button("setup-close")
                    .absolute()
                    .right(px(SETUP_CLOSE_PAD))
                    .top(px(SETUP_CLOSE_PAD))
                    .size(px(SETUP_PROGRESS_H))
                    .px_0()
                    .justify_center()
                    .when(
                        selected == Some(if calendar { 1 } else { SETUP_PERMISSIONS.len() }),
                        |el| el.bg(rgb(HOVER)),
                    )
                    .tip(SETUP_CLOSE, None, TipPlacement::Above, TIP_DELAY)
                    .child(icon("sec-remove", SAMPLE_ICON))
                    .on_click(cx.listener(|s, _, w, cx| {
                        cx.stop_propagation();
                        s.close_calendar(w, cx)
                    })),
            )
            .on_click(|_, _, cx| cx.stop_propagation())
    }

    pub(super) fn calendar_overlay(
        &mut self,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let mut overlay = div().id("calendar-overlays").absolute().inset_0();
        // Keep the parent layer mounted while its provider chooser opens.
        for i in 0..2 {
            let modal = if i == 0 {
                let Some(step) = self.calendar_ui.step else {
                    continue;
                };
                self.setup_content(step, w, cx)
            } else if self.calendar_ui.providers {
                self.provider_content(w, cx)
            } else {
                continue;
            };
            let shade = &mut self.calendar_ui.layers[2 * i];
            let fade = shade.frame(Popup::Calendar, w, cx);
            let underlay = shade.wrap(
                div().absolute().inset_0().bg(rgba(DIALOG_UNDERLAY)),
                Origin::Fade,
                fade,
            );
            let body = &mut self.calendar_ui.layers[2 * i + 1];
            let zoom = body.frame(Popup::Calendar, w, cx);
            overlay = overlay.child(
                div()
                    .id(("calendar-overlay", i))
                    .absolute()
                    .inset_0()
                    .occlude()
                    .flex()
                    .pt(px(tab_height(w)))
                    .items_center()
                    .justify_center()
                    .child(underlay)
                    .child(body.wrap(modal, Origin::Dialog, zoom))
                    .on_click(cx.listener(|s, _, w, cx| {
                        cx.stop_propagation();
                        s.close_calendar(w, cx)
                    })),
            );
        }
        overlay
    }
}

fn local_message(label: &'static str) -> Div {
    div()
        .text_size(px(CAPTION_FONT))
        .line_height(px(INBOX_BODY_LINE))
        .text_color(rgb(LABEL))
        .flex_shrink_0()
        .child(label)
}

fn sample_transcript() -> Div {
    let bar = || {
        div()
            .rounded(px(VOICE_BAR_R))
            .h(px(VOICE_BAR))
            .bg(rgba(SIDE_DIVIDER_COLOR))
    };
    column()
        .absolute()
        .left(px(VOICE_X))
        .top(px(VOICE_Y))
        .w(px(VOICE_W))
        .h(px(VOICE_H))
        .pt(px(VOICE_TOP))
        .px(px(VOICE_INSET))
        .rounded(px(VOICE_R))
        .bg(rgb(POPOVER))
        .shadow(dialog::shadow())
        .child(
            row()
                .h(px(SETUP_CTA_H))
                .gap(px(SETUP_DOT_GAP))
                .text_size(px(TREE_FONT))
                .child(
                    div()
                        .px(px(PROVIDER_ICON_GAP))
                        .text_color(rgb(MUTED))
                        .child("Notes"),
                )
                .child(
                    div()
                        .px(px(PROVIDER_ICON_GAP))
                        .rounded(px(SETUP_CTA_R))
                        .bg(rgba(SIDE_INTERACTIVE))
                        .child("Transcript"),
                ),
        )
        .child(
            column()
                .mt(px(VOICE_MARGIN))
                .gap(px(VOICE_GAP))
                .children(VOICE_LEVELS.map(|level| {
                    column()
                        .relative()
                        .opacity(level)
                        .child(
                            row()
                                .pl(px(VOICE_HEAD_X))
                                .gap(px(VOICE_HEAD_GAP))
                                .h(px(VOICE_HEAD_H))
                                .child(
                                    div()
                                        .size(px(VOICE_AVATAR))
                                        .rounded_full()
                                        .bg(rgba(SIDE_DIVIDER_COLOR)),
                                )
                                .child(bar().w(px(VOICE_LABEL))),
                        )
                        .child(
                            column()
                                .h(px(VOICE_BODY_H))
                                .justify_center()
                                .pl(px(VOICE_BODY_X))
                                .child(bar()),
                        )
                        .child(
                            div()
                                .absolute()
                                .left(px(VOICE_SPINE_X))
                                .top(px(VOICE_SPINE_Y))
                                .bottom(px(VOICE_SPINE_B))
                                .w(px(VOICE_SPINE_W))
                                .rounded(px(VOICE_SPINE_R))
                                .opacity(VOICE_SPINE_ALPHA)
                                .bg(rgba(SIDE_DIVIDER_COLOR)),
                        )
                })),
        )
}

fn sample_sidebar() -> Div {
    let line = || {
        row()
            .h(px(SAMPLE_ROW))
            .min_w_0()
            .flex_shrink_0()
            .gap(px(SAMPLE_GAP))
            .px(px(SAMPLE_INSET))
    };
    let glyph = |name: &'static str| {
        row()
            .w(px(SAMPLE_ICON))
            .justify_center()
            .flex_shrink_0()
            .child(icon(name, SIDE_GLYPH))
    };
    let entry = |name, label| line().child(glyph(name)).child(label);
    let heading = |label: &'static str| {
        row()
            .h(px(SAMPLE_HEADER))
            .mt(px(SAMPLE_HEADER_TOP))
            .mb(px(SAMPLE_HEADER_BOTTOM))
            .px(px(SAMPLE_INSET))
            .text_size(px(CAPTION_FONT))
            .text_color(rgb(MUTED))
            .child(label)
    };
    column()
        .absolute()
        .left(px(SAMPLE_LEFT))
        .top(px(SAMPLE_TOP))
        .bottom(px(SAMPLE_BOTTOM))
        .w(px(SAMPLE_WIDTH))
        .pt(px(SAMPLE_PAD_TOP))
        .px(px(SAMPLE_PAD_X))
        .rounded(px(SAMPLE_RADIUS))
        .bg(rgb(SIDE))
        .shadow(dialog::shadow())
        .text_size(px(TREE_FONT))
        .line_height(px(INBOX_BODY_LINE))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(LABEL))
        .child(
            line()
                .px(px(SAMPLE_GAP))
                .rounded(px(SAMPLE_GAP))
                .border_1()
                .border_color(rgba(SIDE_DIVIDER_COLOR))
                .justify_between()
                .text_color(rgb(MUTED))
                .child(SAMPLE_ROWS[0])
                .child(hint("Ctrl+K")),
        )
        .child(
            row()
                .gap(px(SAMPLE_TAB_GAP))
                .h(px(SAMPLE_TAB_HEIGHT))
                .mt(px(SAMPLE_TAB_TOP))
                .mb(px(SAMPLE_TAB_BOTTOM))
                .children(["nav-home", "nav-chat"].map(|name| {
                    row()
                        .size(px(SAMPLE_ROW))
                        .justify_center()
                        .child(glyph(name))
                }))
                .child(
                    row()
                        .h_full()
                        .px(px(SAMPLE_GAP))
                        .gap(px(SETUP_ICON_GAP))
                        .rounded(px(SAMPLE_GAP))
                        .bg(rgba(SIDE_INTERACTIVE))
                        .child(glyph("nav-meetings"))
                        .child(NAV_MEETINGS),
                ),
        )
        .child(entry("setup-mic", SAMPLE_ROWS[1]))
        .child(heading(SAMPLE_UPCOMING))
        .children(SAMPLE_EVENTS.map(|(name, time, accepted)| {
            line()
                .child(
                    row()
                        .w(px(SAMPLE_ICON))
                        .justify_center()
                        .flex_shrink_0()
                        .child(
                            div()
                                .size(px(SAMPLE_SQUARE))
                                .rounded(px(SAMPLE_SQUARE_R))
                                .border_1()
                                .border_color(rgb(SETUP_BLUE))
                                .when(accepted, |el| el.bg(rgb(SETUP_BLUE))),
                        ),
                )
                .child(div().flex_1().min_w_0().truncate().child(name))
                .child(
                    div()
                        .flex_shrink_0()
                        .text_color(rgb(MUTED))
                        .text_size(px(CAPTION_FONT))
                        .child(time),
                )
        }))
        .child(entry("new-tab", SAMPLE_ROWS[2]))
        .child(heading(SAMPLE_DATABASES))
        .child(entry("nav-lock", SAMPLE_ROWS[3]))
        .child(entry("setup-team", SAMPLE_ROWS[4]).opacity(0.7))
        .child(entry("setup-leads", SAMPLE_ROWS[5]).opacity(0.35))
        .child(
            entry("nav-custom", SAMPLE_ROWS[6])
                .mt(px(SAMPLE_CUSTOMIZE_TOP))
                .opacity(0.15),
        )
}
