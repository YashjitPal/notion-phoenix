//! Desktop page permissions. The local store has one owner and no server ACL.
use super::*;

const LOCAL_ONLY: &str = "This local workspace isn’t connected to Notion.";

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum View {
    #[default]
    Share,
    Publish,
    Invite,
    Access,
}

pub(crate) struct Share {
    pub trigger: ScrollHandle,
    pub panel: ScrollHandle,
    pub tabs: [ScrollHandle; 2],
    pub prompt: ScrollHandle,
    pub access: ScrollHandle,
    pub choices: ScrollHandle,
    pub copy: ScrollHandle,
    pub query: Entity<TextInput>,
    pub view: View,
    previous: Option<FocusHandle>,
    keyboard: Option<usize>,
}
impl Share {
    pub fn new(cx: &mut Context<Nori>) -> Self {
        Self {
            trigger: Default::default(),
            panel: Default::default(),
            tabs: Default::default(),
            prompt: Default::default(),
            access: Default::default(),
            choices: Default::default(),
            copy: Default::default(),
            query: cx.new(|cx| TextInput::new(String::new(), SHARE_HINT, true, cx)),
            view: View::Share,
            previous: None,
            keyboard: None,
        }
    }
}

fn top_action(name: &'static str, glyph: &'static str) -> Stateful<Div> {
    button(name)
        .size(px(TOP_ACTION_SIZE))
        .p_0()
        .flex_shrink_0()
        .justify_center()
        .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
        .child(icon(glyph, SIDE_GLYPH).when(glyph == "top-filled", |el| {
            el.text_color(gpui::rgb(if crate::theme::is_light() {
                TOP_STAR_LIGHT
            } else {
                TOP_STAR_DARK
            }))
        }))
}

impl Nori {
    pub(super) fn share_button(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let button = button("share")
            .flex_shrink_0()
            .mr(px(MENU_PAD))
            .font_weight(FontWeight::MEDIUM)
            .h(px(TOP_ACTION_SIZE))
            .child(SHARE_BUTTON)
            // Preserve the actual editor focus until open_share records it.
            .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
            .on_click(cx.listener(|s, _, w, cx| s.open_share(w, cx)));
        if self.popup.is_none() && !cx.has_active_drag() {
            button.tracked_tip(
                self.share.trigger.clone(),
                SHARE_TIP,
                Some(SHARE_KEY),
                TipPlacement::Below,
                SHARE_DELAY,
            )
        } else {
            button
                .track_scroll(&self.share.trigger)
                .when(self.popup == Some(Popup::Share), |el| el.bg(rgb(HOVER)))
        }
    }

    pub(super) fn top_link(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        top_action("link", "top-link")
            .when(self.popup.is_none() && !cx.has_active_drag(), |el| {
                el.tip(
                    SHARE_COPY_TIP,
                    Some("Ctrl+L"),
                    TipPlacement::Below,
                    TIP_DELAY,
                )
            })
            .on_click(cx.listener(Self::copy_link))
    }

    pub(super) fn top_favorite(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let (glyph, tip) = if self.page().favorite {
            ("top-filled", SHARE_REMOVE_STAR)
        } else {
            ("top-star", SHARE_ADD_STAR)
        };
        top_action("star", glyph)
            .when(self.popup.is_none() && !cx.has_active_drag(), |el| {
                el.tip(tip, Some(FAVORITE_KEY), TipPlacement::Actions, TIP_DELAY)
            })
            .on_click(cx.listener(|s, _, _, cx| s.toggle_favorite(cx)))
    }
    pub(crate) fn toggle_favorite(&mut self, cx: &mut Context<Self>) {
        self.page_mut().favorite = !self.page().favorite;
        self.save(cx)
    }
    pub(crate) fn open_share(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.share.previous = w.focused(cx);
        self.share.view = View::Share;
        self.share.keyboard = None;
        self.show(Popup::Share, w, cx)
    }
    fn share_view(&mut self, view: View, w: &mut Window, cx: &mut Context<Self>) {
        if self.share.view == View::Invite {
            self.share
                .query
                .update(cx, |q, cx| q.set(String::new(), w, cx));
        }
        self.share.keyboard = None;
        self.share.view = view;
        if view == View::Invite {
            self.share.query.update(cx, |q, cx| q.focus_at(0, w, cx));
        } else {
            self.focus.focus(w, cx);
        }
        cx.notify()
    }
    fn close_share(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.share_view(View::Share, w, cx);
        self.popup = None;
        if let Some(previous) = self.share.previous.take() {
            previous.focus(w, cx)
        }
        cx.notify()
    }
    fn copy_share_link(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.close_share(w, cx);
        self.copy_local_link(cx);
    }

    pub(crate) fn share_key(
        &mut self,
        e: &KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = e.keystroke.key.as_str();
        let m = e.keystroke.modifiers;
        let view = self.share.view;
        match key {
            _ if crate::editor::editor_command(key, m) == Some("openShareMenu") => {
                self.close_share(w, cx)
            }
            "escape" if matches!(view, View::Access | View::Invite) => {
                self.share_view(View::Share, w, cx)
            }
            "escape" => self.close_share(w, cx),
            "l" if m.control && !m.shift && !m.alt => self.copy_share_link(w, cx),
            "enter" | "tab" if view == View::Invite => return true,
            _ if view == View::Invite => return false,
            "enter" | "space" if view == View::Access => self.share_view(View::Share, w, cx),
            _ if view == View::Access => return true,
            "left" | "right" => self.share_view(
                if view == View::Publish {
                    View::Share
                } else {
                    View::Publish
                },
                w,
                cx,
            ),
            "tab" | "up" | "down" if view == View::Share => {
                let reverse = key == "up" || m.shift;
                self.share.keyboard = Some(match self.share.keyboard {
                    Some(i) => (i + if reverse { 2 } else { 1 }) % 3,
                    None if reverse => 2,
                    None => 0,
                });
                cx.notify()
            }
            "enter" | "space" if view == View::Share => match self.share.keyboard {
                Some(1) => self.share_view(View::Access, w, cx),
                Some(2) => self.copy_share_link(w, cx),
                _ => self.share_view(View::Invite, w, cx),
            },
            _ => {}
        }
        true
    }

    fn share_tabs(&self, cx: &mut Context<Self>) -> Div {
        let publishing = self.share.view == View::Publish;
        let mut bar = row()
            .flex_shrink_0()
            .border_b_1()
            .border_color(rgb(PRIMARY_BORDER))
            .mb(px(SHARE_HEADER_MB))
            .pl(px(SHARE_HEADER_START))
            .pr(px(SHARE_HELP_MR));
        for (i, (label, view)) in [(SHARE_TAB, View::Share), (SHARE_PUBLISH_TAB, View::Publish)]
            .into_iter()
            .enumerate()
        {
            let selected = publishing == (i == 1);
            bar = bar.child(
                column()
                    .pt(px(SHARE_TAB_PT))
                    .pb(px(SHARE_TAB_PB - SHARE_RULE))
                    .border_b(px(SHARE_RULE))
                    .border_color(if selected { rgb(TEXT) } else { rgba(0) })
                    .child(
                        button(label)
                            .track_scroll(&self.share.tabs[i])
                            .h(px(TOP_ACTION_SIZE))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(if selected { TEXT } else { MUTED }))
                            .child(label)
                            .on_click(cx.listener(move |s, _, w, cx| s.share_view(view, w, cx))),
                    ),
            );
        }
        bar.child(div().flex_1()).child(share_help(false))
    }

    fn share_body(&self, cx: &mut Context<Self>) -> Div {
        let keyboard = self.share.keyboard;
        let prompt = button("invite-prompt")
            .track_scroll(&self.share.prompt)
            .min_w_0()
            .flex_1()
            .h(px(SHARE_FIELD_H))
            .rounded(px(MENU_RADIUS))
            .px(px(MENU_INSET))
            .border_1()
            .border_color(rgb(if keyboard == Some(0) {
                BLUE
            } else {
                PRIMARY_BORDER
            }))
            .text_color(rgb(MUTED))
            .child(SHARE_PROMPT)
            .on_click(cx.listener(|s, _, w, cx| s.share_view(View::Invite, w, cx)));
        let owner = row()
            .px(px(ACCESS_PX))
            .gap(px(MENU_ICON_GAP))
            .h(px(SHARE_FIELD_H))
            .child(
                row()
                    .size(px(SIDE_GLYPH))
                    .rounded_full()
                    .bg(rgb(HOVER))
                    .justify_center()
                    .text_size(px(12.))
                    .child("Y"),
            )
            .child("You")
            .child(div().flex_1())
            .child(div().text_color(rgb(LABEL)).child("Full access"));
        let access = column()
            .pt(px(ACCESS_PT))
            .px(px(ACCESS_PX))
            .pb(px(ACCESS_PB))
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(LABEL))
                    .font_weight(FontWeight::MEDIUM)
                    .child(SHARE_GENERAL),
            )
            .child(
                row().child(
                    button("access")
                        .track_scroll(&self.share.access)
                        .ml(px(-ACCESS_PAD))
                        .px(px(ACCESS_PAD))
                        .h(px(ACCESS_LOCK + 2. * ACCESS_PAD))
                        .gap(px(ACCESS_GAP))
                        .when(
                            keyboard == Some(1) || self.share.view == View::Access,
                            |el| el.bg(rgb(HOVER)),
                        )
                        .child(icon("page-lock", ACCESS_LOCK))
                        .child(SHARE_RESTRICTED)
                        .child(icon("access-down", 16.))
                        .on_click(cx.listener(|s, _, w, cx| s.share_view(View::Access, w, cx))),
                ),
            );
        let footer = row()
            .justify_end()
            .flex_shrink_0()
            .p(px(SHARE_FOOTER_PAD))
            .border_t_1()
            .border_color(rgb(PRIMARY_BORDER))
            .child(
                button("local-link")
                    .border_1()
                    .border_color(rgb(if keyboard == Some(2) {
                        BLUE
                    } else {
                        PRIMARY_BORDER
                    }))
                    .px(px(MENU_INSET))
                    .child(icon("top-link", 16.))
                    .child(SHARE_COPY)
                    .tracked_tip(
                        self.share.copy.clone(),
                        SHARE_COPY_PRIVATE,
                        None,
                        TipPlacement::Wrapped,
                        SHARE_COPY_DELAY,
                    )
                    .on_click(cx.listener(|s, _, w, cx| s.copy_share_link(w, cx))),
            );
        column()
            .min_h_0()
            .child(
                column()
                    .min_h_0()
                    .id("share-contents")
                    .overflow_y_scroll()
                    .px(px(SHARE_PAD))
                    .pb(px(SHARE_PB))
                    .child(
                        row()
                            .flex_shrink_0()
                            .gap(px(SHARE_ROW_GAP))
                            .mb(px(SHARE_INVITE_MB))
                            .child(prompt)
                            .child(blue_button(SHARE_INVITE).cursor_pointer().on_click(
                                cx.listener(|s, _, w, cx| s.share_view(View::Invite, w, cx)),
                            )),
                    )
                    .child(owner.flex_shrink_0())
                    .child(access.flex_shrink_0()),
            )
            .child(footer)
    }

    fn invite_body(&self, cx: &mut Context<Self>) -> Div {
        column()
            .p(px(SHARE_PAD))
            .gap(px(SHARE_ROW_GAP))
            .child(
                row()
                    .gap(px(MENU_ICON_GAP))
                    .child(
                        top_action("invite-back", "left")
                            .on_click(cx.listener(|s, _, w, cx| s.share_view(View::Share, w, cx))),
                    )
                    .child(
                        row()
                            .h(px(SHARE_FIELD_H))
                            .px(px(MENU_INSET))
                            .min_w_0()
                            .flex_1()
                            .rounded(px(MENU_RADIUS))
                            .border_1()
                            .border_color(rgb(BLUE))
                            .child(self.share.query.clone()),
                    )
                    .child(disabled_action(SHARE_INVITE)),
            )
            .child(local_notice())
    }

    fn access_choices(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let prefs = &self.workspace.preferences;
        let label = SHARE_WORKSPACE.replace("{workspaceName}", &prefs.name);
        let item = |id| MenuFrame::OPAQUE.item(id).h(px(SHARE_FIELD_H));
        MenuFrame::OPAQUE
            .panel()
            .id("permissions")
            .rounded(px(ACCESS_RADIUS))
            .track_scroll(&self.share.choices)
            .occlude()
            .child(
                item("private-access")
                    .child(icon("page-lock", ACCESS_LOCK))
                    .child(SHARE_RESTRICTED)
                    .child(div().flex_1())
                    .child(icon("access-check", 16.).text_color(rgb(MENU_SELECTED_ICON)))
                    .on_click(cx.listener(|s, _, w, cx| s.share_view(View::Share, w, cx))),
            )
            .child(
                item("workspace-access")
                    .cursor_not_allowed()
                    .text_color(rgb(MUTED))
                    .child(footer::workspace_image(prefs, SIDE_GLYPH, false))
                    .child(div().max_w(px(SHARE_WIDTH / 2.)).truncate().child(label))
                    .tip(LOCAL_ONLY, None, TipPlacement::Wrapped, TIP_DELAY),
            )
            .child(
                item("web-access")
                    .cursor_not_allowed()
                    .text_color(rgb(MUTED))
                    .child(icon("access-web", SIDE_GLYPH))
                    .child(SHARE_WEB)
                    .tip(LOCAL_ONLY, None, TipPlacement::Wrapped, TIP_DELAY),
            )
            .on_click(|_, _, cx| cx.stop_propagation())
    }
    pub(super) fn share_popup(
        &mut self,
        frame: MenuFrame,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let panel = menu()
            .id("share-panel")
            .track_scroll(&self.share.panel)
            .occlude()
            .overflow_hidden()
            .p_0()
            .w(px(SHARE_WIDTH))
            .max_w(w.viewport_size().width - px(2. * MENU_PAD))
            .max_h(w.viewport_size().height * (SHARE_VH / 100.))
            .rounded(px(SHARE_RADIUS))
            .when(self.share.view != View::Invite, |el| {
                el.child(self.share_tabs(cx))
            })
            .child(match self.share.view {
                View::Share | View::Access => self.share_body(cx),
                View::Invite => self.invite_body(cx),
                View::Publish => publish_body(),
            })
            .on_click(|_, _, cx| cx.stop_propagation());
        let mut overlay = div()
            .absolute()
            .inset_0()
            .id("share-overlay")
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .id("dismiss-share")
                    .occlude()
                    .on_click(cx.listener(|s, _, w, cx| s.close_share(w, cx))),
            )
            .child(
                anchored()
                    .attach(self.share.trigger.bounds(), Anchor::BottomRight)
                    .anchor(Anchor::TopRight)
                    .offset(point(px(0.), px(SHARE_GAP)))
                    .snap_to_window_with_margin(px(MENU_PAD))
                    .child(self.popup_layers[0].wrap(panel, Origin::TopRight, frame)),
            );
        if self.share.view == View::Access {
            let frame = self.popup_layers[1].frame(Popup::Share, w, cx);
            overlay = overlay
                .child(
                    div()
                        .id("dismiss-access")
                        .absolute()
                        .inset_0()
                        .occlude()
                        .on_click(cx.listener(|s, _, w, cx| s.share_view(View::Share, w, cx))),
                )
                .child(
                    anchored()
                        .attach(self.share.access.bounds(), Anchor::BottomLeft)
                        .anchor(Anchor::TopLeft)
                        .offset(point(px(0.), px(MENU_PAD)))
                        .snap_to_window_with_margin(px(MENU_PAD))
                        .child(self.popup_layers[1].wrap(
                            self.access_choices(cx),
                            Origin::TopLeft,
                            frame,
                        )),
                );
        }
        overlay
    }
}

fn share_help(publish: bool) -> Stateful<Div> {
    let (label, url) = if publish {
        (
            SHARE_PUBLISH_HELP,
            "https://www.notion.com/help/public-pages-and-web-publishing",
        )
    } else {
        (
            SHARE_HELP,
            "https://www.notion.com/help/sharing-and-permissions",
        )
    };
    button(label)
        .size(px(TOP_ACTION_SIZE))
        .p_0()
        .justify_center()
        .child(icon("help-control", 16.))
        .tip(label, None, TipPlacement::Below, TIP_DELAY)
        .on_click(move |_, _, cx| cx.open_url(url))
}
fn blue_button(label: &'static str) -> Stateful<Div> {
    row()
        .id(label)
        .h(px(SHARE_FIELD_H))
        .min_w(px(SHARE_BUTTON_MIN))
        .justify_center()
        .rounded(px(MENU_RADIUS))
        .bg(rgb(SETUP_BLUE))
        .text_color(gpui::rgb(0xffffff))
        .font_weight(FontWeight::MEDIUM)
        .child(label)
}
fn disabled_action(label: &'static str) -> Stateful<Div> {
    blue_button(label).opacity(0.52).cursor_not_allowed().tip(
        LOCAL_ONLY,
        None,
        TipPlacement::Wrapped,
        TIP_DELAY,
    )
}
fn local_notice() -> Div {
    div()
        .text_color(rgb(LABEL))
        .text_size(px(TAB_FONT))
        .child(LOCAL_ONLY)
}
fn publish_body() -> Div {
    column()
        .items_center()
        .pt(px(PUBLISH_PT))
        .pb(px(PUBLISH_PB))
        .px(px(PUBLISH_PX))
        .gap(px(PUBLISH_GAP))
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(PREF_SECTION_FONT))
                .child(SHARE_PUBLISH_TITLE),
        )
        .child(
            row()
                .mx(px(PUBLISH_INSET))
                .text_color(rgb(LABEL))
                .child(SHARE_PUBLISH_CAPTION)
                .child(share_help(true)),
        )
        .child(disabled_action(SHARE_PUBLISH).w_full())
        .child(local_notice())
}
