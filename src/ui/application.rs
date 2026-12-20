//! The Windows title bar's application menu is separate from workspace Help.
use super::*;

#[derive(Default)]
pub(crate) struct ApplicationMenu {
    pub trigger: ScrollHandle,
    pub arrows: [ScrollHandle; 2],
    pub beta: ScrollHandle,
    pub beta_close: ScrollHandle,
    pub menu: ScrollHandle,
    pub branch: ScrollHandle,
    pub group: Option<usize>,
    pub selected: Option<usize>,
    pub expanded: bool,
    prior: Option<FocusHandle>,
    last: Option<Point<Pixels>>,
    pending: Option<(usize, Task<()>)>,
}

impl Nori {
    pub(super) fn app_button(&self, cx: &mut Context<Self>) -> Div {
        row()
            .w(px(WINDOWS_APP_SLOT))
            .flex_shrink_0()
            .justify_center()
            .child(
                button("app-menu-button")
                    .size(px(APP_BUTTON))
                    .px_0()
                    .justify_center()
                    .child(phoenix_logo(APP_ICON + 4.))
                    .when(self.popup.is_none(), |el| {
                        el.tracked_tip(
                            self.app_menu.trigger.clone(),
                            APP_LABEL,
                            None,
                            TipPlacement::Below,
                            TIP_DELAY,
                        )
                    })
                    .when(self.popup.is_some(), |el| {
                        el.track_scroll(&self.app_menu.trigger)
                    })
                    .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
                    .on_click(cx.listener(|s, _, w, cx| s.open_app_menu(w, cx))),
            )
    }

    fn open_app_menu(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.app_menu = ApplicationMenu {
            trigger: self.app_menu.trigger.clone(),
            prior: w.focused(cx),
            ..Default::default()
        };
        self.show(Popup::AppMenu, w, cx)
    }
    fn close_app_menu(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.app_menu.pending = None;
        self.popup = None;
        if let Some(prior) = self.app_menu.prior.take() {
            prior.focus(w, cx)
        }
        cx.notify()
    }
    fn app_enabled(&self, key: &str) -> bool {
        if self.library_view().is_some()
            && matches!(
                key,
                "undo" | "redo" | "copyLinkToCurrentPage" | "copyLinkToCurrentPageBlockTitle"
            )
        {
            return false;
        }
        match key {
            "reopenLastClosedTab" => !self.closed.is_empty(),
            "historyBack" => !self.tabs[self.active].back.is_empty(),
            "historyForward" => !self.tabs[self.active].forward.is_empty(),
            "newTab"
            | "newWindow"
            | "closeTab"
            | "quit"
            | "undo"
            | "redo"
            | "cut"
            | "copy"
            | "paste"
            | "selectAll"
            | "copyLinkToCurrentPage"
            | "copyLinkToCurrentPageBlockTitle"
            | "reload"
            | "showHideSidebar"
            | "togglefullscreen"
            | "minimize"
            | "zoomIn"
            | "zoomOut"
            | "actualSize"
            | "maximize"
            | "showPreviousTab"
            | "showNextTab"
            | "about"
            | "help"
            | "whatsNewWindowsTitle" => true,
            _ => false,
        }
    }
    fn run_app_item(&mut self, key: &str, w: &mut Window, cx: &mut Context<Self>) {
        if !self.app_enabled(key) {
            return;
        }
        self.close_app_menu(w, cx);
        match key {
            "newTab" => self.show(Popup::NewTab, w, cx),
            "newWindow" => open_desktop(
                self.shared.clone(),
                self.file.clone(),
                Some(Tab::default_page(&self.workspace)),
                cx,
            )
            .detach_and_log_err(cx),
            "reopenLastClosedTab" => self.reopen(w, cx),
            "closeTab" => self.close_tab(self.active, w, cx),
            "quit" => cx.quit(),
            "undo" | "redo" => self.history_step(key == "redo", w, cx),
            "cut" => w.dispatch_action(Box::new(input::Cut), cx),
            "copy" => w.dispatch_action(Box::new(input::Copy), cx),
            "paste" => w.dispatch_action(Box::new(input::Paste), cx),
            "selectAll" => w.dispatch_action(Box::new(input::SelectAll), cx),
            "copyLinkToCurrentPage" => self.copy_local_link(cx),
            "copyLinkToCurrentPageBlockTitle" => {
                crate::clipboard::write(cx, ClipboardItem::new_string(self.page().name().into()))
            }
            "reload" => self.activate(w, cx),
            "showHideSidebar" => self.toggle_sidebar(w, cx),
            "togglefullscreen" => w.toggle_fullscreen(),
            "minimize" => w.minimize_window(),
            "maximize" => w.zoom_window(),
            "zoomIn" | "zoomOut" | "actualSize" => self.zoom_action(key, w, cx),
            "historyBack" | "historyForward" => self.navigate(key == "historyForward", w, cx),
            "showNextTab" | "showPreviousTab" => {
                let n = self.tabs.len();
                self.select_tab(
                    (self.active + if key == "showNextTab" { 1 } else { n - 1 }) % n,
                    w,
                    cx,
                )
            }
            "about" => self.show(Popup::Desktop, w, cx),
            "help" => cx.open_url(HELP_GUIDE_URL),
            "whatsNewWindowsTitle" => self.show_updates(w, cx),
            _ => {}
        }
    }
    fn app_step(&mut self, backwards: bool) {
        let Some(group) = self.app_menu.group else {
            return;
        };
        let rows = APP_MENU[group].1;
        let mut i = self
            .app_menu
            .selected
            .unwrap_or(if backwards { 0 } else { rows.len() - 1 });
        for _ in rows {
            i = (i + if backwards { rows.len() - 1 } else { 1 }) % rows.len();
            if self.app_enabled(rows[i].0) {
                self.app_menu.selected = Some(i);
                self.app_menu.branch.scroll_to_item(i);
                return;
            }
        }
    }
    pub(crate) fn app_menu_key(
        &mut self,
        e: &KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = e.keystroke.key.as_str();
        let mods = e.keystroke.modifiers;
        if self.popup.is_none() && self.presentation.is_none() {
            if key == "f10" && !mods.shift {
                self.open_app_menu(w, cx);
                self.app_menu.group = Some(0);
                return true;
            }
            if key == "f11" {
                w.toggle_fullscreen();
                return true;
            }
            if mods.control && !mods.alt && !mods.shift && matches!(key, "[" | "]") {
                self.navigate(key == "]", w, cx);
                return true;
            }
            if mods.control
                && mods.alt
                && key == "l"
                && self.app_enabled("copyLinkToCurrentPageBlockTitle")
            {
                crate::clipboard::write(cx, ClipboardItem::new_string(self.page().name().into()));
                return true;
            }
        }
        if self.popup != Some(Popup::AppMenu) {
            return false;
        }
        let state = &mut self.app_menu;
        state.pending = None;
        match key {
            "escape" | "left" if state.expanded => {
                state.expanded = false;
                state.selected = None
            }
            "escape" => self.close_app_menu(w, cx),
            "down" | "up" if state.expanded => self.app_step(key == "up"),
            "down" | "up" => {
                let n = APP_MENU.len();
                state.group = Some(if key == "up" {
                    (state.group.unwrap_or(0) + n - 1) % n
                } else {
                    (state.group.unwrap_or(n - 1) + 1) % n
                });
            }
            "enter" | "space" if state.expanded => {
                if let (Some(group), Some(i)) = (state.group, state.selected) {
                    self.run_app_item(APP_MENU[group].1[i].0, w, cx)
                }
            }
            "right" | "enter" | "space" if !state.expanded => {
                state.group.get_or_insert(0);
                state.expanded = true;
                state.branch = Default::default();
                self.app_step(false);
            }
            _ => {}
        }
        cx.notify();
        true
    }
    fn app_hover(&mut self, i: usize, pos: Point<Pixels>, cx: &mut Context<Self>) {
        let m = &mut self.app_menu;
        let last = m.last.replace(pos);
        if m.group == Some(i) && m.expanded {
            m.pending = None;
            return;
        }
        if m.pending.as_ref().is_some_and(|(n, _)| *n == i) {
            return;
        }
        let aiming =
            m.expanded && last.is_some_and(|p| actions::on_path(p, pos, m.branch.bounds()));
        if !aiming {
            m.group = Some(i);
            m.expanded = false;
            m.selected = None;
            cx.notify()
        }
        let delay = if aiming {
            EXTENSION_AIM_MS
        } else {
            EXTENSION_OPEN_MS
        };
        let timer = cx
            .background_executor()
            .timer(std::time::Duration::from_millis(delay as u64));
        m.pending = Some((
            i,
            cx.spawn(async move |weak, cx| {
                timer.await;
                let _ = weak.update(cx, |s, cx| {
                    if s.popup != Some(Popup::AppMenu) {
                        return;
                    }
                    s.app_menu.pending = None;
                    s.app_menu.group = Some(i);
                    s.app_menu.expanded = true;
                    s.app_menu.selected = None;
                    s.app_menu.branch = Default::default();
                    cx.notify()
                });
            }),
        ));
    }
    pub(super) fn app_menu_popup(
        &mut self,
        frame: MenuFrame,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let m = &self.app_menu;
        let menu = MenuFrame::OPAQUE
            .panel()
            .id("app-menu")
            .occlude()
            .min_w(px(HELP_MIN))
            .track_scroll(&m.menu)
            .children(APP_MENU.iter().enumerate().map(|(i, (name, _))| {
                MenuFrame::OPAQUE
                    .item(("app-section", i))
                    .when(m.group == Some(i), |el| el.bg(rgb(HOVER)))
                    .child(*name)
                    .child(div().flex_1())
                    .child(icon("right", CAPTION_FONT))
                    .on_mouse_move(cx.listener(move |s, e: &MouseMoveEvent, _, cx| {
                        s.app_hover(i, e.position, cx)
                    }))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        cx.stop_propagation();
                        let m = &mut s.app_menu;
                        m.pending = None;
                        m.group = Some(i);
                        m.selected = None;
                        m.expanded = true;
                        m.branch = Default::default();
                        cx.notify()
                    }))
            }));
        let mut overlay = div()
            .id("application-layer")
            .absolute()
            .inset_0()
            .child(
                div()
                    .id("app-dismiss")
                    .absolute()
                    .inset_0()
                    .occlude()
                    .on_click(cx.listener(|s, _, w, cx| s.close_app_menu(w, cx))),
            )
            .child(
                div()
                    .absolute()
                    .left(px(APP_X))
                    .top(px(tab_height(w) + APP_BELOW))
                    .child(self.popup_layers[0].wrap(menu, Origin::Fade, frame)),
            );
        if let Some(group) = m.group.filter(|_| m.expanded)
            && let Some(bounds) = m.menu.bounds_for_item(group)
        {
            let mut panel = MenuFrame::OPAQUE
                .panel()
                .id("application-items")
                .occlude()
                .track_scroll(&m.branch)
                .min_w(px(HELP_MIN))
                .max_h(w.viewport_size().height - px(tab_height(w) + MENU_PAD * 2.))
                .overflow_y_scroll()
                .on_mouse_move(cx.listener(|s, _, _, _| s.app_menu.pending = None));
            for (i, &(id, label, binding)) in APP_MENU[group].1.iter().enumerate() {
                if id.is_empty() {
                    panel = panel.child(
                        div()
                            .h(px(1.))
                            .flex_shrink_0()
                            .my(px(MENU_PAD))
                            .bg(crate::theme::border()),
                    );
                    continue;
                }
                let enabled = self.app_enabled(id);
                panel = panel.child(
                    MenuFrame::OPAQUE
                        .item(("app-action", i))
                        .gap(px(KEY_INSET))
                        .when(m.selected == Some(i), |el| el.bg(rgb(HOVER)))
                        .child(label)
                        .child(div().flex_1())
                        .when(!binding.is_empty(), |el| {
                            el.child(div().text_color(rgb(MUTED)).child(binding))
                        })
                        .when(!enabled, |el| el.cursor_default().text_color(rgb(MUTED)))
                        .on_mouse_move(cx.listener(move |s, _, _, cx| {
                            let selected = enabled.then_some(i);
                            if s.app_menu.selected != selected {
                                s.app_menu.selected = selected;
                                cx.notify()
                            }
                        }))
                        .on_click(cx.listener(move |s, _, w, cx| {
                            cx.stop_propagation();
                            s.run_app_item(id, w, cx)
                        })),
                );
            }
            let sub = self.popup_layers[1].frame(Popup::AppMenu, w, cx);
            overlay = overlay.child(
                anchored()
                    .attach(bounds, Anchor::TopRight)
                    .anchor(Anchor::TopLeft)
                    .offset(point(px(MENU_PAD), px(-MENU_PAD)))
                    .snap_to_window_with_margin(px(MENU_PAD))
                    .child(self.popup_layers[1].wrap(panel, Origin::Fade, sub)),
            )
        }
        overlay
    }
}
