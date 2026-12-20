use super::*;
use crate::discussion::Prompt;
use crate::navigation::SidebarMenu;
pub(super) fn shadow() -> Vec<BoxShadow> {
    if crate::theme::is_light() {
        return shadow_layers(LIGHT_DIALOG_SHADOWS);
    }
    vec![
        BoxShadow {
            offset: point(px(0.), px(SEARCH_Y1)),
            blur_radius: px(SEARCH_BLUR1),
            spread_radius: px(0.),
            color: gpui::Hsla::from(rgb(CANVAS)).opacity(SEARCH_ALPHA1),
            inset: false,
        },
        BoxShadow {
            offset: point(px(0.), px(SEARCH_Y2)),
            blur_radius: px(SEARCH_BLUR2),
            spread_radius: px(0.),
            color: gpui::Hsla::from(rgb(CANVAS)).opacity(SEARCH_ALPHA2),
            inset: false,
        },
        BoxShadow {
            offset: Point::default(),
            blur_radius: px(0.),
            spread_radius: px(1.),
            color: rgb(0x383836).into(),
            inset: false,
        },
    ]
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Confirmation {
    Purge(usize),
    RemoveTab(usize),
    DeletePost(usize),
    Discard,
    SaveSettings,
}

#[derive(Default)]
pub(crate) struct DialogState {
    pub(super) layers: [PopupLayer; 2],
    pub accept: ScrollHandle,
    pub panel: ScrollHandle,
    current: Option<Confirmation>,
    cancel: bool,
    keyboard: bool,
}

impl Nori {
    fn confirmation(&self) -> Option<Confirmation> {
        match self.popup? {
            Popup::Settings if self.confirm_settings() => Some(Confirmation::SaveSettings),
            Popup::Trash => self.trash.confirm.map(Confirmation::Purge),
            Popup::Sidebar(SidebarMenu::Delete(i)) => Some(Confirmation::RemoveTab(i)),
            Popup::Thread => match self.discussion.prompt {
                Prompt::Delete(index) => Some(Confirmation::DeletePost(index)),
                Prompt::Discard => Some(Confirmation::Discard),
                _ => None,
            },
            _ => None,
        }
    }

    fn finish_dialog(
        &mut self,
        which: Confirmation,
        accept: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.confirmation() != Some(which) {
            return;
        }
        match (which, accept) {
            (Confirmation::Purge(i), true) => self.trash_accept(i, w, cx),
            (Confirmation::Purge(_), false) => self.trash_back(w, cx),
            (Confirmation::RemoveTab(i), true) => self.nav_submit(SidebarMenu::Delete(i), w, cx),
            (Confirmation::RemoveTab(_), false) => {
                self.popup = None;
                self.focus.focus(w, cx);
            }
            (Confirmation::DeletePost(i), true) => self.delete_post(i, w, cx),
            (Confirmation::Discard, true) => self.discard_thread(w, cx),
            (Confirmation::SaveSettings, decision) => {
                self.resolve_workspace_change(decision, w, cx)
            }
            (_, false) => self.close_thread(w, cx),
        }
        cx.notify();
    }

    pub(crate) fn dialog_key(
        &mut self,
        e: &KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(which) = self.confirmation() else {
            return false;
        };
        match e.keystroke.key.as_str() {
            "escape" => self.finish_dialog(which, false, w, cx),
            "tab" => {
                self.dialog.keyboard = true;
                self.dialog.cancel = !self.dialog.cancel;
                cx.notify()
            }
            "enter" | "space" if !e.is_held && self.dialog.current == Some(which) => {
                self.finish_dialog(which, !self.dialog.cancel, w, cx)
            }
            _ => {}
        }
        true
    }
    pub(super) fn render_confirmation(
        &mut self,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        let which = self.confirmation();
        if self.dialog.current != which {
            self.dialog.current = which;
            self.dialog.cancel = false;
            self.dialog.keyboard = false;
        }
        let which = which?;
        let mut description = None;
        let mut cancel = DIALOG_CANCEL;
        let mut solid = true;
        let (title, action) = match which {
            Confirmation::SaveSettings => {
                cancel = PREF_NO;
                (PREF_CONFIRM.to_owned(), PREF_YES)
            }
            Confirmation::Purge(_) => {
                solid = false;
                (TRASH_CONFIRM.to_owned(), TRASH_CLEAR)
            }
            Confirmation::RemoveTab(i) => {
                let tab = self.workspace.navigation.tabs.get(i)?;
                let count = tab.sections.len();
                description = Some(
                    (if count == 1 {
                        DIALOG_SECTION
                    } else {
                        DIALOG_SECTIONS
                    })
                    .replace('#', &count.to_string()),
                );
                (NAV_CONFIRM.replace("{tabName}", &tab.name), NAV_DELETE)
            }
            Confirmation::DeletePost(_) => (THREAD_CONFIRM.to_owned(), THREAD_DELETE),
            Confirmation::Discard => {
                let prompt = if self.discussion.edit.is_some() {
                    THREAD_EDIT_PROMPT
                } else if self.discussion.id.is_some() {
                    THREAD_REPLY_PROMPT
                } else {
                    solid = false;
                    cancel = THREAD_RETURN;
                    THREAD_DRAFT_PROMPT
                };
                (prompt.to_owned(), THREAD_DISCARD)
            }
        };
        let size = w.viewport_size();
        let mut modal = column()
            .id("confirmation")
            .occlude()
            .track_scroll(&self.dialog.panel)
            .w(px(DIALOG_WIDTH).min((size.width - px(DIALOG_MARGIN)).max(px(1.))))
            .max_h((size.height - px(tab_height(w) + DIALOG_MARGIN)).max(px(1.)))
            .overflow_y_scroll()
            .p(px(DIALOG_PAD))
            .rounded(px(DIALOG_RADIUS))
            .shadow(shadow())
            .bg(rgb(POPOVER))
            .text_size(px(DIALOG_FONT))
            .line_height(px(DIALOG_FONT * 1.5))
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .text_center()
                    .font_weight(FontWeight::SEMIBOLD)
                    .flex_shrink_0()
                    .child(title),
            )
            .when_some(description, |e, d| {
                e.child(
                    div()
                        .text_center()
                        .text_color(rgb(LABEL))
                        .py(px(DIALOG_DESCRIPTION_PAD))
                        .flex_shrink_0()
                        .child(d),
                )
            });
        for (accept, label) in [(true, action), (false, cancel)] {
            let focused = self.dialog.keyboard && self.dialog.cancel != accept;
            let fill = accept && solid;
            let mut control = row()
                .id(("dialog-choice", usize::from(accept)))
                .cursor_pointer()
                .w_full()
                .flex_shrink_0()
                .justify_center()
                .mt(px(
                    DIALOG_BUTTON_TOP + if accept { 0. } else { DIALOG_BUTTON_GAP }
                ))
                .rounded(px(DIALOG_BUTTON_RADIUS))
                .h(px(SEARCH_BTN))
                .text_size(px(MENU_FONT))
                .font_weight(FontWeight::MEDIUM)
                .when(fill, |e| {
                    if which == Confirmation::SaveSettings {
                        e.bg(rgb(SETUP_BLUE)).text_color(rgb(SETUP_INK))
                    } else {
                        e.bg(rgb(DIALOG_RED_FILL)).text_color(rgb(DIALOG_RED_INK))
                    }
                })
                .when(!fill, |e| {
                    e.border_1()
                        .border_color(rgba(if accept {
                            DIALOG_RED_BORDER
                        } else {
                            SIDE_DIVIDER_COLOR
                        }))
                        .text_color(rgb(if accept { DIALOG_RED } else { TEXT }))
                })
                .hover(move |h| {
                    if fill {
                        h.opacity(0.9)
                    } else {
                        h.bg(rgba(if accept {
                            DIALOG_RED_HOVER
                        } else {
                            SIDE_INTERACTIVE
                        }))
                    }
                })
                .when(focused, |e| e.border_2().border_color(rgb(BLUE)))
                .child(label)
                .on_click(cx.listener(move |s, _, w, cx| {
                    cx.stop_propagation();
                    s.finish_dialog(which, accept, w, cx)
                }));
            if accept {
                control = control.track_scroll(&self.dialog.accept);
            }
            modal = modal.child(control);
        }
        let key = self.popup?;
        let [shade, body] = &mut self.dialog.layers;
        let fade = shade.frame(key, w, cx);
        let zoom = body.frame(key, w, cx);
        Some(
            div()
                .id("dialog-overlay")
                .absolute()
                .inset_0()
                .occlude()
                .flex()
                .pt(px(tab_height(w)))
                .items_center()
                .justify_center()
                .child(shade.wrap(
                    div().absolute().inset_0().bg(rgba(DIALOG_UNDERLAY)),
                    Origin::Fade,
                    fade,
                ))
                .child(body.wrap(modal, Origin::Dialog, zoom))
                .on_click(cx.listener(move |s, _, w, cx| {
                    cx.stop_propagation();
                    s.finish_dialog(which, false, w, cx)
                })),
        )
    }
}
