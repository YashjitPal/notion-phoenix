use super::sidebar_panel::{Labels, label_mode};
use super::*;
use crate::navigation::{Preset, Section, SidebarMenu};
use SidebarMenu::*;

#[derive(Clone, Copy)]
struct TabDrag(usize);

#[derive(Clone, Copy)]
enum Command {
    Rename,
    Delete,
    Names,
    Customize,
    Add(Preset),
    Insert(Section),
}
impl Command {
    fn label(self, hidden: bool) -> (&'static str, &'static str) {
        match self {
            Self::Rename => (NAV_RENAME, "nav-rename"),
            Self::Delete => (NAV_DELETE, "trash"),
            Self::Names if hidden => (NAV_SHOW_NAMES, "nav-show"),
            Self::Names => (NAV_HIDE_NAMES, "nav-hide"),
            Self::Customize => (NAV_CUSTOMIZE, "nav-custom"),
            Self::Add(p) => (p.label(), p.glyph()),
            Self::Insert(k) => (k.label(), k.glyph()),
        }
    }
}

impl Nori {
    pub(super) fn sidebar_tabs(&mut self, w: &mut Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let nav = &self.workspace.navigation;
        let count = nav.tabs.len();
        let edit = self.panel.customize;
        let mut strip = row().id("navigation").track_scroll(&self.panel.strip);
        if count == 1 && !edit {
            return strip.h(px(0.));
        }
        let mode = label_mode(
            self.panel.visible_width(w)
                - SIDE_TAB_START
                - SIDE_TAB_END
                - if edit { SIDE_ADD_SPACE } else { 0. },
            count,
            nav.hide_tab_names,
        );
        strip = strip
            .flex_shrink_0()
            .py(px(SIDE_TAB_Y))
            .pl(px(SIDE_TAB_START + SIDE_TAB_INSET))
            .pr(px(SIDE_TAB_END))
            .gap(px(SIDE_TAB_GAP));
        for (i, tab) in nav.tabs.iter().enumerate() {
            let active = nav.active == i;
            let target =
                matches!(self.popup,Some(Popup::Sidebar(Actions(j)|Rename(j)|PickIcon(j))) if i==j);
            let show = mode == Labels::All || mode == Labels::Active && active;
            let a = self.side_labels[i].animate(f32::from(show), SIDE_TAB_MS, w, cx);
            let margin = self.side_margins[i].animate(
                f32::from(active && mode == Labels::Active) * SIDE_TAB_MARGIN,
                SIDE_TAB_MS,
                w,
                cx,
            );
            let mut run = w.text_style().to_run(tab.name.len());
            run.font = font("Segoe UI Variable Display");
            run.font.weight = FontWeight::MEDIUM;
            let name = SharedString::from(tab.name.clone());
            let width = f32::from(
                w.text_system()
                    .shape_line(name.clone(), px(TREE_FONT), &[run], None)
                    .width(),
            )
            .ceil()
                + SIDE_LABEL_START
                + SIDE_LABEL_END;
            let tooltip = tab.name.clone();
            let drag_label = tab.name.clone();
            strip = strip.child(
                row()
                    .id(("sidebar-tab", i))
                    .cursor_pointer()
                    .h(px(SIDE_TAB_HEIGHT))
                    .rounded(px(SIDE_TAB_RADIUS))
                    .pl(px(SIDE_TAB_PAD))
                    .pr(px(SIDE_TAB_PAD * (1. - a)))
                    .min_w_0()
                    .overflow_hidden()
                    .ml(px(if i == 0 { 0. } else { margin }))
                    .mr(px(margin))
                    .text_size(px(TREE_FONT))
                    .font_weight(FontWeight::MEDIUM)
                    .hover(|el| el.bg(rgba(SIDE_INTERACTIVE)))
                    .when(active || target, |el| {
                        el.bg(rgb(BORDER)).text_color(rgb(TEXT))
                    })
                    .child(
                        row()
                            .size(px(SIDE_TAB_ICON))
                            .flex_shrink_0()
                            .justify_center()
                            .opacity(if active { 1. } else { SIDE_TAB_DIM })
                            .child(super::tab_icons::glyph(tab.icon_name(), SIDE_GLYPH)),
                    )
                    .child(
                        div()
                            .w(px(a * width))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .child(
                                div()
                                    .pl(px(SIDE_LABEL_START))
                                    .pr(px(SIDE_LABEL_END))
                                    .child(name),
                            ),
                    )
                    .when(!show && !target && self.popup.is_none(), |el| {
                        el.tip(tooltip, None, TipPlacement::Below, TIP_DELAY)
                    })
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |s, _, w, cx| {
                            cx.stop_propagation();
                            s.sidebar_menu(Actions(i), w, cx)
                        }),
                    )
                    .on_drag(TabDrag(i), move |_, _, _, cx| {
                        cx.new(|_| DragPreview(drag_label.clone()))
                    })
                    .drag_over::<TabDrag>(move |el, d, _, _| {
                        if d.0 != i {
                            el.bg(rgba(DROP_ONTO)).opacity(SIDE_DRAG_ALPHA)
                        } else {
                            el
                        }
                    })
                    .drag_over::<Section>(
                        move |el, _, _, _| if active { el } else { el.bg(rgba(DROP_ONTO)) },
                    )
                    .on_drop(cx.listener(move |s, kind: &Section, _, cx| {
                        if s.workspace.navigation.transfer(*kind, i) {
                            s.list_scroll = ScrollHandle::new();
                            s.save(cx);
                        }
                    }))
                    .on_drop(cx.listener(move |s, d: &TabDrag, _, cx| {
                        s.workspace.navigation.move_tab(d.0, i);
                        s.save(cx);
                    }))
                    .on_click(cx.listener(move |s, _, w, cx| {
                        cx.stop_propagation();
                        if s.workspace.navigation.active == i {
                            s.sidebar_menu(Actions(i), w, cx)
                        } else {
                            s.workspace.navigation.active = i;
                            s.list_scroll = ScrollHandle::new();
                            s.popup = None;
                            s.save(cx);
                        }
                    })),
            );
        }
        if edit {
            strip = strip.child(
                button("add-navigation-tab")
                    .w(px(SIDE_TAB_COMPACT))
                    .h(px(SIDE_TAB_HEIGHT))
                    .justify_center()
                    .px_0()
                    .flex_shrink_0()
                    .child(icon("nav-add", 16.))
                    .when(self.popup.is_none() && !cx.has_active_drag(), |el| {
                        el.tip(NAV_ADD, None, TipPlacement::Below, TIP_DELAY)
                    })
                    .when(count < SIDE_MAX_TABS, |el| {
                        el.on_click(cx.listener(|s, _, w, cx| s.sidebar_menu(AddTab, w, cx)))
                    })
                    .when(count >= SIDE_MAX_TABS, |el| {
                        el.opacity(SIDE_TAB_DIM).cursor_default()
                    }),
            );
        }
        strip
    }

    pub(super) fn sidebar_menu(
        &mut self,
        menu: SidebarMenu,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let index = match menu {
            Actions(i) | Rename(i) | PickIcon(i) | Delete(i) => Some(i),
            AddTab => Some(self.workspace.navigation.tabs.len()),
            AddSection => None,
        };
        if let Some(rect) = index.and_then(|i| self.panel.strip.bounds_for_item(i)) {
            self.menu_anchor = rect.bottom_left() + point(px(0.), px(SIDE_MENU_GAP));
        }
        self.show(Popup::Sidebar(menu), w, cx);
        let (value, hint) = match menu {
            Rename(i) => (self.workspace.navigation.tabs[i].name.clone(), NAV_NAME),
            PickIcon(_) => (String::new(), PICK_FILTER),
            AddTab => (String::new(), NAV_SEARCH_TABS),
            AddSection => (String::new(), NAV_SEARCH_SECTIONS),
            _ => return,
        };
        self.page_ui.input.update(cx, |q, cx| {
            let len = value.len();
            q.placeholder(hint);
            q.set(value, w, cx);
            q.select(0..len, w, cx);
        });
    }

    fn sidebar_commands(&self, menu: SidebarMenu, cx: &App) -> Vec<Command> {
        let nav = &self.workspace.navigation;
        let mut choices = match menu {
            Actions(_) => {
                let mut items = vec![Command::Rename];
                if nav.tabs.len() > 1 {
                    items.push(Command::Delete);
                }
                items.push(Command::Names);
                if !self.panel.customize {
                    items.push(Command::Customize);
                }
                return items;
            }
            AddTab => Preset::MENU
                .into_iter()
                .map(Command::Add)
                .collect::<Vec<_>>(),
            AddSection => Section::MENU
                .into_iter()
                .filter(|s| !nav.current().sections.contains(s))
                .map(Command::Insert)
                .collect(),
            _ => return vec![],
        };
        let query = self.page_ui.input.read(cx).content.trim().to_lowercase();
        choices.retain(|action| action.label(false).0.to_lowercase().contains(&query));
        choices
    }

    fn finish_navigation(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.popup = None;
        self.focus.focus(w, cx);
        self.save(cx);
    }

    pub(super) fn nav_submit(&mut self, menu: SidebarMenu, w: &mut Window, cx: &mut Context<Self>) {
        match menu {
            Rename(i) => {
                if let Some(tab) = self.workspace.navigation.tabs.get_mut(i) {
                    tab.rename(&self.page_ui.input.read(cx).content);
                }
            }
            PickIcon(i) => {
                if let Some(key) = self.icon_grid(cx).get(self.selected) {
                    self.choose_tab_icon(i, key, w, cx);
                }
                return;
            }
            Delete(i) => {
                self.workspace.navigation.delete(i);
                self.list_scroll = ScrollHandle::new();
            }
            _ => {
                let Some(&cmd) = self.sidebar_commands(menu, cx).get(self.selected) else {
                    return;
                };
                let nav = &mut self.workspace.navigation;
                match (cmd, menu) {
                    (Command::Rename, Actions(i)) => return self.sidebar_menu(Rename(i), w, cx),
                    (Command::Delete, Actions(i)) => {
                        if nav.tabs[i].sections.is_empty() {
                            nav.delete(i);
                            self.list_scroll = ScrollHandle::new();
                        } else {
                            return self.sidebar_menu(Delete(i), w, cx);
                        }
                    }
                    (Command::Names, _) => nav.hide_tab_names = !nav.hide_tab_names,
                    (Command::Customize, _) => self.panel.customize = true,
                    (Command::Add(preset), _) => {
                        if let Some(i) = nav.add(preset) {
                            self.list_scroll = ScrollHandle::new();
                            self.save(cx);
                            return self.sidebar_menu(Rename(i), w, cx);
                        }
                    }
                    (Command::Insert(section), _) => nav.current_mut().sections.push(section),
                    _ => return,
                }
            }
        }
        self.finish_navigation(w, cx)
    }

    pub(crate) fn sidebar_input(
        &mut self,
        menu: SidebarMenu,
        event: &Edit,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            Edit::Change => {
                self.selected = 0;
                self.results_scroll.scroll_to_item(0);
            }
            Edit::Step(dir) => {
                if matches!(menu, PickIcon(_)) {
                    let grid = self.icon_grid(cx);
                    if let Some((index, row)) = grid.step(self.selected, *dir) {
                        self.selected = index;
                        self.results_scroll.scroll_to_item(row);
                    }
                    cx.notify();
                    return;
                }
                let n = self.sidebar_commands(menu, cx).len();
                if n > 0 {
                    self.selected = (self.selected as isize + dir).rem_euclid(n as isize) as usize;
                    self.results_scroll.scroll_to_item(self.selected);
                }
            }
            Edit::Submit => return self.nav_submit(menu, w, cx),
            _ => return,
        }
        cx.notify()
    }

    pub(crate) fn sidebar_key(
        &mut self,
        key: &str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(Popup::Sidebar(menu)) = self.popup else {
            if key == "escape"
                && self.popup.is_none()
                && (self.panel.customize || self.panel.preview)
            {
                if self.panel.customize {
                    self.panel.customize = false;
                } else {
                    self.panel.dismiss();
                }
                cx.notify();
                return true;
            }
            return false;
        };
        match key {
            "escape" => {
                if let PickIcon(i) = menu {
                    self.sidebar_menu(Rename(i), w, cx);
                    return true;
                }
                self.popup = None;
                self.focus.focus(w, cx);
                cx.notify();
            }
            "enter" => self.nav_submit(menu, w, cx),
            "up" | "down" => {
                self.sidebar_input(menu, &Edit::Step(if key == "down" { 1 } else { -1 }), w, cx)
            }
            _ => return false,
        }
        true
    }

    pub(super) fn sidebar_popup(
        &self,
        menu: SidebarMenu,
        frame: MenuFrame,
        w: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let nav = &self.workspace.navigation;
        if let PickIcon(i) = menu {
            return self.tab_icon_picker(i, frame, w, cx);
        }
        let mut panel = frame
            .panel()
            .id("sidebar-menu")
            .occlude()
            .on_mouse_down_out(cx.listener(move |s, _, w, cx| {
                if matches!(menu, Rename(_)) {
                    s.nav_submit(menu, w, cx);
                } else {
                    s.popup = None;
                    cx.notify();
                }
            }));
        let width = match menu {
            Rename(_) | PickIcon(_) => SIDE_NAME_WIDTH,
            Actions(_) => SIDE_MENU_WIDTH,
            AddTab | AddSection | Delete(_) => SIDE_PRESET_WIDTH,
        };
        let width = width.min(f32::from(w.viewport_size().width) - POPUP_GUTTER);
        let mut height = 2. * MENU_PAD;
        if let Rename(i) = menu {
            let glyph = nav.tabs[i].icon_name();
            height = SIDE_NAME_H + 2. * SIDE_NAME_PAD;
            panel = panel.p(px(SIDE_NAME_PAD)).child(
                row()
                    .min_h(px(SIDE_NAME_H))
                    .gap(px(SIDE_NAME_GAP))
                    .child(
                        button("nav-icon")
                            .justify_center()
                            .px_0()
                            .w(px(SIDE_NAME_H))
                            .border_1()
                            .border_color(rgba(SIDE_DIVIDER_COLOR))
                            .child(super::tab_icons::glyph(glyph, SIDE_GLYPH))
                            .on_click(cx.listener(move |s, _, w, cx| {
                                s.workspace.navigation.tabs[i]
                                    .rename(&s.page_ui.input.read(cx).content);
                                s.save(cx);
                                s.sidebar_menu(PickIcon(i), w, cx);
                            })),
                    )
                    .child(div().min_w_0().flex_1().child(self.page_ui.input.clone())),
            );
        } else {
            if !matches!(menu, Actions(_)) {
                panel = panel.child(
                    row()
                        .h(px(SIDE_NAME_H))
                        .flex_shrink_0()
                        .rounded(px(MENU_RADIUS))
                        .border_1()
                        .border_color(rgb(BLUE))
                        .px(px(MENU_INSET))
                        .gap(px(MENU_GAP))
                        .child(icon("search", 16.))
                        .child(div().flex_1().min_w_0().child(self.page_ui.input.clone())),
                );
                height += SIDE_NAME_H + MENU_GAP;
            }
            let mut section = "";
            let mut list = column()
                .id("sidebar-choices")
                .gap(px(MENU_GAP))
                .min_h_0()
                .overflow_y_scroll()
                .track_scroll(&self.results_scroll);
            for (index, action) in self.sidebar_commands(menu, cx).into_iter().enumerate() {
                let (label, glyph) = action.label(nav.hide_tab_names);
                let group = match action {
                    Command::Add(Preset::Blank) => NAV_CREATE,
                    Command::Add(_) => NAV_PRESETS,
                    Command::Insert(Section::Notes | Section::Upcoming) => NAV_MEETINGS,
                    Command::Insert(Section::Chats) => NAV_CHATS,
                    Command::Insert(_) => NAV_PAGES,
                    _ => "",
                };
                if group != section {
                    section = group;
                    list = list.child(
                        div()
                            .text_size(px(CAPTION_FONT))
                            .text_color(rgb(MUTED))
                            .px(px(MENU_INSET))
                            .h(px(MENU_ROW))
                            .flex_shrink_0()
                            .line_height(px(MENU_ROW))
                            .child(group),
                    );
                    height += MENU_ROW + MENU_GAP;
                }
                if matches!(action, Command::Names) {
                    list = list.child(
                        div()
                            .my(px(4.))
                            .h(px(1.))
                            .flex_shrink_0()
                            .bg(crate::theme::border()),
                    );
                    height += 9. + MENU_GAP;
                }
                let selected = self.selected == index;
                list = list.child(
                    frame
                        .item(("nav-command", index))
                        .when(selected, |el| el.bg(rgb(HOVER)))
                        .when(selected && matches!(action, Command::Delete), |el| {
                            el.text_color(rgb(0xff7369))
                        })
                        .child(icon(glyph, SIDE_GLYPH))
                        .child(label)
                        .on_mouse_move(cx.listener(move |s, _: &MouseMoveEvent, _, cx| {
                            if s.selected != index {
                                s.selected = index;
                                cx.notify();
                            }
                        }))
                        .on_click(cx.listener(move |s, _, w, cx| {
                            cx.stop_propagation();
                            s.selected = index;
                            s.nav_submit(menu, w, cx)
                        })),
                );
                height += MENU_ROW + MENU_GAP;
            }
            panel = panel.child(list);
        }
        let view = w.viewport_size();
        let height = height.min(f32::from(view.height) * POPUP_VH / 100.);
        let x = f32::from(self.menu_anchor.x).clamp(
            MENU_PAD,
            (f32::from(view.width) - width - MENU_PAD).max(MENU_PAD),
        );
        let y = f32::from(self.menu_anchor.y)
            .min(f32::from(view.height) - height - MENU_PAD)
            .max(MENU_PAD);
        panel
            .absolute()
            .left(px(x))
            .top(px(y))
            .w(px(width))
            .max_h(px(height))
    }
}
