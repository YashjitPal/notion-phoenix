//! Workspace picker and desktop navigation.
use super::*;
use crate::spaces::Catalog;

#[derive(Default)]
pub(crate) struct FooterState {
    pub workspace: ScrollHandle,
    pub settings: ScrollHandle,
    pub grid: ScrollHandle,
    pub panel: ScrollHandle,
    pub list: ScrollHandle,
    pub current: ScrollHandle,
    pub active: Option<usize>,
    pub(super) previous: Option<FocusHandle>,
    highlight: Tween,
}

const ACTIONS: [(&str, &str); 4] = [
    (LIBRARY, "library"),
    (FOOTER_NOTES, "setup-notes"),
    (FOOTER_MARKET, "templates"),
    (FOOTER_TRASH, "trash"),
];

pub(super) fn workspace_image(prefs: &Preferences, slot: f32, large: bool) -> Div {
    if let Some(path) = emoji::local_path(&prefs.icon) {
        return row().size(px(slot)).justify_center().flex_shrink_0().child(
            img(path)
                .id(("workspace-picture", slot.to_bits() as usize))
                .size(px(slot))
                .object_fit(ObjectFit::Cover)
                .rounded(px(slot * 0.2)),
        );
    }
    if !prefs.icon.is_empty() {
        return icons::page_symbol(&prefs.icon, slot);
    }
    let size = slot * if large { 1. } else { SPACE_SCALE };
    let letter = size * SPACE_LETTER;
    row().size(px(slot)).justify_center().flex_shrink_0().child(
        row()
            .size(px(size.round()))
            .justify_center()
            .rounded(px(size * SPACE_RADIUS))
            .bg(rgba(SPACE_AVATAR))
            .text_color(rgb(if crate::theme::is_light() {
                0x464440
            } else {
                0xffffff
            }))
            .line_height(px(letter))
            .text_size(px(letter))
            .font_weight(FontWeight::MEDIUM)
            .child(
                prefs
                    .name
                    .chars()
                    .next()
                    .unwrap_or('M')
                    .to_uppercase()
                    .to_string(),
            ),
    )
}

fn divider() -> Div {
    div()
        .my(px(SPACE_DIVIDER))
        .h(px(1.))
        .flex_shrink_0()
        .bg(rgba(SIDE_DIVIDER_COLOR))
}

impl Nori {
    pub(super) fn workspace_button(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        button("workspace")
            .track_scroll(&self.footer.workspace)
            .h(px(SPACE_BUTTON))
            .flex_1()
            .min_w_0()
            .px(px(SPACE_INSET))
            .gap(px(SPACE_INSET))
            .rounded(px(SPACE_ROW_R))
            .text_color(rgb(SPACE_NAME))
            .text_size(px(TREE_FONT))
            .font_weight(FontWeight::MEDIUM)
            .when(self.popup == Some(Popup::Workspace), |el| {
                el.bg(rgba(SIDE_INTERACTIVE))
            })
            .child(workspace_image(
                &self.workspace.preferences,
                SPACE_SLOT,
                false,
            ))
            .child(
                row()
                    .gap(px(SPACE_ARROW_GAP))
                    .min_w_0()
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .child(self.workspace.preferences.name.clone()),
                    )
                    .child(icon("space-arrow", SPACE_ARROW).text_color(rgb(MUTED))),
            )
            .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
            .on_click(cx.listener(|s, _, w, cx| s.open_footer(Popup::Workspace, w, cx)))
    }
    pub(super) fn footer_button(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        button("footer-menu")
            .size(px(SPACE_BUTTON))
            .px_0()
            .justify_center()
            .child(icon("footer-grid", SIDE_GLYPH).text_color(rgb(MUTED)))
            .when(
                self.popup == Some(Popup::Footer)
                    || self.popup == Some(Popup::Trash) && self.trash.from_footer,
                |el| el.bg(rgba(SIDE_INTERACTIVE)),
            )
            .when(self.popup.is_none(), |el| {
                el.tracked_tip(
                    self.footer.grid.clone(),
                    FOOTER_TIP,
                    None,
                    TipPlacement::Above,
                    TIP_DELAY,
                )
            })
            .when(self.popup.is_some(), |el| {
                el.track_scroll(&self.footer.grid)
            })
            .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
            .on_click(cx.listener(|s, _, w, cx| s.open_footer(Popup::Footer, w, cx)))
    }
    fn open_footer(&mut self, popup: Popup, w: &mut Window, cx: &mut Context<Self>) {
        self.footer.previous = w.focused(cx);
        self.footer.active = (popup == Popup::Footer).then_some(0);
        self.footer.panel = Default::default();
        self.footer.highlight = Default::default();
        self.show(popup, w, cx)
    }
    fn close_footer(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.popup = None;
        if let Some(previous) = self.footer.previous.take() {
            previous.focus(w, cx)
        }
        cx.notify()
    }
    fn footer_command(
        &mut self,
        index: usize,
        new_tab: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.close_footer(w, cx);
        match index {
            0 => self.open_library(LibraryView::Recent, new_tab, w, cx),
            1 => self.open_library(LibraryView::Meetings, new_tab, w, cx),
            2 => cx.open_url("https://www.notion.com/templates"),
            3 => {
                self.open_trash(String::new(), w, cx);
                self.trash.from_footer = true;
            }
            _ => {}
        }
    }
    pub(crate) fn footer_key(
        &mut self,
        e: &KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = e.keystroke.key.as_str();
        let mods = e.keystroke.modifiers;
        match self.popup {
            Some(Popup::Workspace) => match key {
                "escape" => self.close_footer(w, cx),
                "enter" | "space" => self.workspace_command(self.footer.active.unwrap_or(1), w, cx),
                "up" | "down" | "tab" => {
                    let n = cx.try_global::<Catalog>().map_or(1, |c| c.entries.len()) + 3;
                    let backward = key == "up" || mods.shift;
                    let idx = self
                        .footer
                        .active
                        .map_or(if backward { n - 1 } else { 0 }, |i| {
                            (i + if backward { n - 1 } else { 1 }) % n
                        });
                    self.footer.active = Some(idx);
                    if (1..n - 2).contains(&idx) {
                        self.footer.list.scroll_to_item(idx - 1);
                    }
                    cx.notify();
                }
                _ => {}
            },
            Some(Popup::Footer) => {
                let current = self.footer.active.unwrap_or(0);
                let n = ACTIONS.len();
                match key {
                    "escape" => self.close_footer(w, cx),
                    "enter" | "space" => self.footer_command(current, mods.control, w, cx),
                    "home" => self.footer.active = Some(0),
                    "end" => self.footer.active = Some(n - 1),
                    "up" | "down" | "tab" => {
                        self.footer.active =
                            Some((current + if key == "up" || mods.shift { n - 1 } else { 1 }) % n)
                    }
                    _ => {}
                }
                cx.notify()
            }
            Some(Popup::LibraryMenu(menu)) => return self.library_menu_key(menu, key, w, cx),
            _ => return false,
        }
        true
    }

    fn workspace_command(&mut self, action: usize, w: &mut Window, cx: &mut Context<Self>) {
        if action == 0 {
            self.open_settings(w, cx);
            return;
        }
        self.close_footer(w, cx);
        let Some(catalog) = cx.try_global::<Catalog>() else {
            return;
        };
        let active = catalog.active;
        let count = catalog.entries.len();
        if action == 1 {
            return;
        }
        if !self.primary || cx.windows().len() > 1 {
            self.toasts
                .post("Close additional Phoenix windows before switching workspaces.");
            return;
        }
        if action <= count {
            let i = action - 2;
            self.open_space(if i >= active { i + 1 } else { i }, w, cx);
        } else if action == count + 1 {
            match self.register_space(None, false, cx) {
                Ok(i) => self.open_space(i, w, cx),
                Err(e) => self.toasts.post(format!("Could not create workspace. {e}")),
            }
        } else {
            self.open_sync_settings(w, cx);
            self.sync.adding = true;
        }
    }

    fn workspace_popup(&mut self, w: &mut Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let avail = w.viewport_size().height - px(tab_height(w));
        let accent = self.footer.highlight.animate(
            f32::from(self.footer.active == Some(1)),
            SPACE_ROW_MS,
            w,
            cx,
        );
        let mut panel = menu()
            .id("workspace-list")
            .track_scroll(&self.footer.panel)
            .occlude()
            .p(px(SPACE_PAD))
            .w(px(SPACE_WIDTH))
            .max_h((avail * (SPACE_VH / 100.)).min(px(SPACE_LIMIT)) + px(SPACE_PAD * 2.))
            .overflow_y_scroll()
            .child(
                row()
                    .flex_shrink_0()
                    .gap(px(SPACE_HEAD_GAP))
                    .pb(px(SPACE_HEAD_END))
                    .child(workspace_image(
                        &self.workspace.preferences,
                        SPACE_BIG,
                        true,
                    ))
                    .child(
                        column()
                            .min_w_0()
                            .child(
                                div()
                                    .font_weight(FontWeight::MEDIUM)
                                    .truncate()
                                    .child(self.workspace.preferences.name.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(CAPTION_FONT))
                                    .text_color(rgb(MUTED))
                                    .child(if self.sync.connected {
                                        "Connected to Notion"
                                    } else if cx
                                        .try_global::<Catalog>()
                                        .is_some_and(|c| c.current().bot.is_some())
                                    {
                                        "Notion · disconnected"
                                    } else {
                                        "Offline workspace"
                                    }),
                            ),
                    ),
            )
            .child(divider().mt(px(SPACE_HEAD_END)));
        let action = |i: usize, text: &'static str, glyph: &'static str| {
            MenuFrame::OPAQUE
                .item(("workspace-account", i))
                .flex_shrink_0()
                .px(px(SPACE_ACTION_X))
                .gap(px(SPACE_ACTION_GAP))
                .child(icon(glyph, SIDE_GLYPH).text_color(rgb(MUTED)))
                .child(text)
                .when(self.footer.active == Some(i), |el| el.bg(rgb(HOVER)))
                .on_hover(cx.listener(move |s, over: &bool, _, cx| {
                    s.footer.active = over.then_some(i);
                    cx.notify();
                }))
                .on_click(cx.listener(move |s, _, w, cx| {
                    cx.stop_propagation();
                    s.workspace_command(i, w, cx);
                }))
        };
        panel = panel
            .child(action(0, SPACE_SETTINGS, "space-gear").track_scroll(&self.footer.settings))
            .child(divider());
        let mut list = column()
            .id("local-workspaces")
            .track_scroll(&self.footer.list)
            .flex_shrink_0()
            .max_h(px(SPACE_MAX).min(avail * (SPACE_MAX_VH / 100.)))
            .overflow_y_scroll()
            .w(px(SPACE_WIDTH - SPACE_TRIM))
            .pr(px(SPACE_LIST_END))
            .child(
                row()
                    .id("active-workspace")
                    .cursor_pointer()
                    .track_scroll(&self.footer.current)
                    .h(px(SPACE_ROW))
                    .flex_shrink_0()
                    .px(px(SPACE_ACTION_X))
                    .gap(px(SPACE_ACTION_GAP))
                    .rounded(px(SPACE_ROW_R))
                    .bg(Hsla::from(rgb(HOVER)).opacity(accent))
                    .child(workspace_image(
                        &self.workspace.preferences,
                        SIDE_GLYPH,
                        false,
                    ))
                    .child(
                        div()
                            .flex_1()
                            .truncate()
                            .child(self.workspace.preferences.name.clone()),
                    )
                    .child(icon("notify-check", SIDE_GLYPH))
                    .on_hover(cx.listener(|s, over: &bool, _, cx| {
                        s.footer.active = over.then_some(1);
                        cx.notify()
                    }))
                    .on_click(cx.listener(|s, _, w, cx| {
                        cx.stop_propagation();
                        s.close_footer(w, cx)
                    })),
            );
        let mut n = 1;
        if let Some(catalog) = cx.try_global::<Catalog>() {
            for (index, entry) in catalog.entries.iter().enumerate() {
                if index == catalog.active {
                    continue;
                }
                n += 1;
                let option = n;
                let prefs = Preferences {
                    name: entry.name.clone(),
                    icon: entry.icon.clone(),
                    ..Default::default()
                };
                list = list.child(
                    button(("switch-space", index))
                        .h(px(SPACE_ROW))
                        .px(px(SPACE_ACTION_X))
                        .flex_shrink_0()
                        .gap(px(SPACE_ACTION_GAP))
                        .rounded(px(SPACE_ROW_R))
                        .when(self.footer.active == Some(option), |e| e.bg(rgb(HOVER)))
                        .child(workspace_image(&prefs, SIDE_GLYPH, false))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .child(entry.name.clone()),
                        )
                        .child(
                            div()
                                .text_size(px(CAPTION_FONT))
                                .text_color(rgb(MUTED))
                                .child(if entry.bot.is_some() {
                                    "Notion"
                                } else {
                                    "Offline"
                                }),
                        )
                        .on_hover(cx.listener(move |s, over: &bool, _, cx| {
                            s.footer.active = over.then_some(option);
                            cx.notify();
                        }))
                        .on_click(cx.listener(move |s, _, w, cx| {
                            cx.stop_propagation();
                            s.workspace_command(option, w, cx);
                        })),
                );
            }
        }
        panel
            .child(list)
            .child(divider())
            .child(action(n + 1, "New offline workspace", "block-plus"))
            .child(action(n + 2, "Add Notion workspace", "space-add"))
    }
    pub(super) fn footer_popup(
        &mut self,
        popup: Popup,
        frame: MenuFrame,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let (anchor, shift, panel) = if popup == Popup::Workspace {
            (
                self.footer.workspace.bounds(),
                point(px(SPACE_SHIFT), px(-SPACE_GAP)),
                self.workspace_popup(w, cx),
            )
        } else {
            let panel = MenuFrame::OPAQUE
                .panel()
                .id("footer-options")
                .occlude()
                .track_scroll(&self.footer.panel)
                .w(px(FOOTER_WIDTH))
                .children(ACTIONS.iter().enumerate().map(|(i, &(label, glyph))| {
                    MenuFrame::OPAQUE
                        .item(("footer-option", i))
                        .when(self.footer.active == Some(i), |el| el.bg(rgb(HOVER)))
                        .child(icon(glyph, SIDE_GLYPH))
                        .child(label)
                        .on_mouse_move(cx.listener(move |s, _, _, cx| {
                            if s.footer.active != Some(i) {
                                s.footer.active = Some(i);
                                cx.notify()
                            }
                        }))
                        .on_click(cx.listener(move |s, e: &ClickEvent, w, cx| {
                            cx.stop_propagation();
                            s.footer_command(i, e.modifiers().control, w, cx)
                        }))
                }));
            (
                self.footer.grid.bounds(),
                point(px(0.), px(-FOOTER_GAP)),
                panel,
            )
        };
        div()
            .id("footer-overlay")
            .absolute()
            .inset_0()
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .id("dismiss-footer")
                    .occlude()
                    .on_click(cx.listener(|s, _, w, cx| s.close_footer(w, cx))),
            )
            .child(
                anchored()
                    .attach(anchor, Anchor::TopLeft)
                    .anchor(Anchor::BottomLeft)
                    .offset(shift)
                    .snap_to_window_with_margin(px(MENU_PAD))
                    .child(self.popup_layers[0].wrap(panel, Origin::BottomLeft, frame)),
            )
    }
}
