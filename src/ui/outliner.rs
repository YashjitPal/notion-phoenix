//! Sidebar overflow lists and section settings in the tabbed desktop layout.
use super::*;
use crate::navigation::Section;
use std::time::Duration;

#[derive(Default)]
pub(crate) struct Outliner {
    pub(crate) actions: [ScrollHandle; 6],
    pub(crate) triggers: [ScrollHandle; 6],
    pub(crate) list: ScrollHandle,
    pub(crate) settings: ScrollHandle,
    pub(crate) options: ScrollHandle,
    request: Option<Task<()>>,
    pending: Option<(Section, bool)>,
    filter: Option<Task<()>>,
    pub(crate) pinned: bool,
    pub(crate) query: String,
    shown: usize,
    cursor: Option<usize>,
    branch: Option<Cmd>,
    child: Option<usize>,
}

impl Nori {
    pub(super) fn flyout_trigger(
        &mut self,
        kind: Section,
        enter: bool,
        pin: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !enter {
            if self.outliner.pending == Some((kind, false))
                && !self.outliner.triggers[kind as usize]
                    .bounds()
                    .contains(&w.mouse_position())
            {
                self.outliner.pending = None;
                self.outliner.request = None;
            }
            self.flyout_leave(kind, w, cx);
            return;
        }
        if self.popup == Some(Popup::PageList(kind)) {
            self.outliner.pending = None;
            self.outliner.request = None;
            if pin {
                self.outliner.pinned = true;
                self.page_ui
                    .input
                    .update(cx, |q, cx| q.focus_at(q.content.len(), w, cx));
                cx.notify();
            }
            return;
        }
        if self.popup.is_some()
            && (!matches!(self.popup, Some(Popup::PageList(_))) || self.outliner.pinned)
        {
            return;
        }
        if cx.has_active_drag() {
            return;
        }
        if let Some((target, locked)) = self.outliner.pending
            && target == kind
        {
            self.outliner.pending = Some((kind, locked || pin));
            return;
        }
        self.outliner.pending = Some((kind, pin));
        let timer = cx
            .background_executor()
            .timer(Duration::from_millis(FLY_OPEN_MS as u64));
        self.outliner.request = Some(cx.spawn_in(w, async move |weak, cx| {
            timer.await;
            let _ = cx.update(|w, cx| {
                weak.update(cx, |s, cx| {
                    let Some((target, pin)) = s.outliner.pending.take() else {
                        return;
                    };
                    if target != kind {
                        return;
                    }
                    if (s.popup.is_some() && !matches!(s.popup, Some(Popup::PageList(_))))
                        || cx.has_active_drag()
                        || s.panel.customize
                    {
                        return;
                    }
                    let bounds = s.outliner.triggers[kind as usize].bounds();
                    if !bounds.contains(&w.mouse_position()) && !pin {
                        return;
                    }
                    s.menu_anchor = bounds.top_right() + point(px(FLY_GAP), px(0.));
                    s.outliner.query.clear();
                    s.outliner.filter = None;
                    s.outliner.cursor = None;
                    s.outliner.shown = FLY_CHUNK;
                    s.outliner.list = ScrollHandle::new();
                    s.outliner.pinned = pin;
                    s.popup = Some(Popup::PageList(kind));
                    s.page_ui.input.update(cx, |q, cx| {
                        q.placeholder(FLY_SEARCH);
                        q.set(String::new(), w, cx);
                        if pin {
                            q.focus_at(0, w, cx);
                        }
                    });
                    cx.notify();
                })
            });
        }));
    }

    fn flyout_leave(&mut self, kind: Section, w: &mut Window, cx: &mut Context<Self>) {
        if self.outliner.pending.is_some()
            || self.outliner.pinned
            || self.popup != Some(Popup::PageList(kind))
        {
            return;
        }
        let timer = cx
            .background_executor()
            .timer(Duration::from_millis(FLY_CLOSE_MS as u64));
        self.outliner.request = Some(cx.spawn_in(w, async move |weak, cx| {
            timer.await;
            let _ = weak.update(cx, |s, cx| {
                if s.popup == Some(Popup::PageList(kind)) && !s.outliner.pinned {
                    s.popup = None;
                    cx.notify();
                }
            });
        }));
    }

    fn filter_flyout(&mut self, query: String) {
        self.outliner.query = query;
        self.outliner.cursor = None;
        self.outliner.shown = FLY_CHUNK;
        self.outliner.list.scroll_to_top_of_item(0);
    }

    pub(crate) fn flyout_input(
        &mut self,
        kind: Section,
        event: &Edit,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let raw = self.page_ui.input.read(cx).content.trim().to_owned();
        match event {
            Edit::Change => {
                self.outliner.pinned = true;
                let timer = cx
                    .background_executor()
                    .timer(Duration::from_millis(FLY_QUERY_MS as u64));
                self.outliner.filter = Some(cx.spawn_in(w, async move |weak, cx| {
                    timer.await;
                    let _ = weak.update(cx, |s, cx| {
                        if s.popup == Some(Popup::PageList(kind)) {
                            cx.notify();
                        }
                        if s.popup == Some(Popup::PageList(kind)) {
                            s.filter_flyout(raw);
                            cx.notify();
                        }
                    });
                }));
            }
            Edit::Step(_) | Edit::Submit => {
                if raw != self.outliner.query {
                    self.outliner.filter = None;
                    self.filter_flyout(raw);
                }
                let ids = self.workspace.flyout_ids(kind, &self.outliner.query);
                if ids.is_empty() {
                    cx.notify();
                    return;
                }
                if let Edit::Step(delta) = event {
                    let next = step(self.outliner.cursor, *delta, ids.len());
                    self.outliner.cursor = Some(next);
                    self.outliner.shown =
                        self.outliner.shown.max((next / FLY_CHUNK + 1) * FLY_CHUNK);
                    self.outliner.list.scroll_to_item(next);
                } else if let Some(&id) = ids.get(self.outliner.cursor.unwrap_or_default()) {
                    self.open(id, false, w, cx);
                }
            }
            _ => return,
        }
        cx.notify();
    }

    pub(super) fn flyout(
        &self,
        kind: Section,
        frame: MenuFrame,
        w: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let ids = self.workspace.flyout_ids(kind, &self.outliner.query);
        let total = ids.len();
        let list_height = if total == 0 {
            FLY_EMPTY_H
        } else {
            (total as f32 * (TREE_HEIGHT + MENU_GAP) - MENU_GAP).min(FLY_LIST_H)
        };
        let library = match kind {
            Section::Private => Some(LibraryView::Private),
            Section::Favorites => Some(LibraryView::Favorites),
            Section::Recents => Some(LibraryView::Recent),
            Section::Notes => Some(LibraryView::Meetings),
            _ => None,
        };
        let foot = if library.is_some() {
            FLY_LIBRARY_TOP + FLY_LIBRARY_H + FLY_LIBRARY_BOTTOM
        } else {
            FLY_FOOT
        };
        let height = FLY_TOP + SIDE_NAME_H + 2. * FLY_QUERY_PAD + FLY_GAP_Y + list_height + foot;
        let (x, y) = self.outliner_origin(w, FLY_WIDTH, height);
        let mut list = column()
            .id("flyout-items")
            .gap(px(MENU_GAP))
            .px(px(FLY_INSET))
            .overflow_y_scroll()
            .restrict_scroll_to_axis()
            .h(px(list_height))
            .track_scroll(&self.outliner.list)
            .on_scroll(cx.listener(move |_, _, w, cx| {
                let weak = cx.weak_entity();
                w.on_next_frame(move |_, cx| {
                    let _ = weak.update(cx, |s, cx| {
                        if s.popup == Some(Popup::PageList(kind)) {
                            cx.notify();
                        }
                        if s.popup == Some(Popup::PageList(kind))
                            && s.outliner.shown < total
                            && s.outliner.list.bottom_item() + 1 >= s.outliner.shown
                        {
                            s.outliner.shown += FLY_CHUNK;
                            cx.notify();
                        }
                    });
                });
            }));
        if total == 0 {
            list = list
                .items_center()
                .justify_center()
                .pt(px(FLY_EMPTY_TOP))
                .pb(px(FLY_EMPTY_END))
                .gap(px(FLY_EMPTY_GAP))
                .text_color(rgb(LABEL))
                .text_size(px(CAPTION_FONT))
                .child(icon("fly-empty", SIDE_GLYPH))
                .child(FLY_NONE);
        }
        for (i, id) in ids.into_iter().take(self.outliner.shown).enumerate() {
            let page = &self.workspace.pages[id];
            let focused = self.outliner.cursor == Some(i);
            list = list.child(
                row()
                    .id(("overflow-page", id))
                    .cursor_pointer()
                    .h(px(TREE_HEIGHT))
                    .flex_shrink_0()
                    .rounded(px(SIDE_ROW_RADIUS))
                    .px(px(TREE_START))
                    .gap(px(TREE_GAP))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(if self.library_view().is_none() && id == self.id() {
                        TEXT
                    } else {
                        LABEL
                    }))
                    .when(focused, |el| el.bg(rgb(HOVER)))
                    .child(
                        row()
                            .w(px(TREE_SLOT))
                            .flex_shrink_0()
                            .justify_center()
                            .child(page_icon(page.display_icon())),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .child(page.name().to_owned()),
                    )
                    .on_hover(cx.listener(move |s, over: &bool, _, cx| {
                        if !over && s.outliner.cursor == Some(i) {
                            s.outliner.cursor = None;
                            cx.notify();
                        }
                    }))
                    .on_mouse_move(cx.listener(move |s, _: &MouseMoveEvent, _, cx| {
                        if s.outliner.cursor != Some(i) {
                            s.outliner.cursor = Some(i);
                            cx.notify();
                        }
                    }))
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |s, e: &MouseDownEvent, w, cx| {
                            cx.stop_propagation();
                            s.open_row(id, kind == Section::Recents, e.position, w, cx)
                        }),
                    )
                    .on_click(cx.listener(move |s, e: &ClickEvent, w, cx| {
                        s.open(id, e.modifiers().control, w, cx)
                    })),
            );
        }
        let focused = self.page_ui.input.read(cx).focus_handle(cx).is_focused(w);
        // Notion module 572779 scales both scroll hints independently.
        let offset = -f32::from(self.outliner.list.offset().y);
        let content = total.min(self.outliner.shown) as f32 * (TREE_HEIGHT + MENU_GAP) - MENU_GAP;
        let mut viewport = div()
            .relative()
            .w_full()
            .h(px(list_height))
            .flex_shrink_0()
            .child(list);
        for (top, distance) in [(true, offset), (false, content - list_height - offset)] {
            if distance > 0. {
                let color = Hsla::from(rgb(POPOVER));
                viewport = viewport.child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .when(top, |e| e.top_0())
                        .when(!top, |e| e.bottom_0())
                        .h(px(FLY_FADE * (distance / FLY_FADE_RAMP).min(1.)))
                        .bg(linear_gradient(
                            if top { 180. } else { 0. },
                            linear_color_stop(color, 0.),
                            linear_color_stop(color.opacity(0.), 1.),
                        )),
                );
            }
        }
        frame
            .panel()
            .id("section-flyout")
            .occlude()
            .absolute()
            .left(px(x))
            .top(px(y))
            .w(px(FLY_WIDTH))
            .px_0()
            .pt(px(FLY_TOP))
            .pb(px(if library.is_some() { 0. } else { FLY_FOOT }))
            .gap_0()
            .on_hover(cx.listener(move |s, over: &bool, w, cx| {
                if *over {
                    s.outliner.pending = None;
                    s.outliner.request = None;
                } else {
                    s.flyout_leave(kind, w, cx);
                }
            }))
            .on_mouse_down_out(cx.listener(move |s, e: &MouseDownEvent, w, cx| {
                if !s.outliner.triggers[kind as usize]
                    .bounds()
                    .contains(&e.position)
                    && s.popup == Some(Popup::PageList(kind))
                {
                    s.popup = None;
                    if s.outliner.pinned && s.page_ui.input.read(cx).focus_handle(cx).is_focused(w)
                    {
                        s.focus.focus(w, cx);
                    }
                    cx.notify();
                }
            }))
            .child(
                row()
                    .id("fly-query")
                    .mx(px(FLY_INSET + MENU_INSET))
                    .mt(px(FLY_QUERY_PAD))
                    .mb(px(FLY_QUERY_PAD + FLY_GAP_Y))
                    .h(px(SIDE_NAME_H))
                    .bg(rgb(CANVAS))
                    .px(px(MENU_INSET))
                    .rounded(px(MENU_RADIUS))
                    .border_1()
                    .border_color(rgb(if focused { BLUE } else { BORDER }))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|s, _, _, _| {
                            s.outliner.pinned = true;
                            s.outliner.request = None;
                        }),
                    )
                    .child(div().min_w_0().flex_1().child(self.page_ui.input.clone()))
                    .when(!self.page_ui.input.read(cx).content.is_empty(), |el| {
                        el.child(
                            button("fly-clear")
                                .size(px(TREE_ACTION_SIZE))
                                .px_0()
                                .justify_center()
                                .child(icon("sec-remove", 16.))
                                .on_click(cx.listener(|s, _, w, cx| {
                                    s.outliner.filter = None;
                                    s.filter_flyout(String::new());
                                    s.page_ui.input.update(cx, |q, cx| {
                                        q.set(String::new(), w, cx);
                                        q.focus_at(0, w, cx);
                                    });
                                    cx.notify();
                                })),
                        )
                    }),
            )
            .child(viewport)
            .when_some(library, |panel, route| {
                panel.child(
                    div()
                        .px(px(FLY_LIBRARY_X))
                        .pt(px(FLY_LIBRARY_TOP))
                        .pb(px(FLY_LIBRARY_BOTTOM))
                        .child(
                            button("fly-library")
                                .w_full()
                                .h(px(FLY_LIBRARY_H))
                                .rounded(px(MENU_RADIUS))
                                .justify_center()
                                .font_weight(FontWeight::MEDIUM)
                                .border_1()
                                .border_color(crate::theme::border())
                                .child(FLY_LIBRARY)
                                .on_click(cx.listener(move |s, e: &ClickEvent, w, cx| {
                                    cx.stop_propagation();
                                    s.outliner.request = None;
                                    s.outliner.pending = None;
                                    s.popup = None;
                                    s.open_library(route, e.modifiers().control, w, cx);
                                })),
                        ),
                )
            })
    }

    fn outliner_origin(&self, w: &Window, width: f32, height: f32) -> (f32, f32) {
        let view = w.viewport_size();
        (
            f32::from(self.menu_anchor.x).clamp(
                MENU_PAD,
                (f32::from(view.width) - width - MENU_PAD).max(MENU_PAD),
            ),
            f32::from(self.menu_anchor.y).clamp(
                MENU_PAD,
                (f32::from(view.height) - height - MENU_PAD).max(MENU_PAD),
            ),
        )
    }
}

fn step(from: Option<usize>, delta: isize, count: usize) -> usize {
    (from.map_or(if delta > 0 { -1 } else { 0 }, |i| i as isize) + delta).rem_euclid(count as isize)
        as usize
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Cmd {
    Sort,
    Show,
    Up,
    Down,
    Move,
    Remove,
    Customize,
    Manual(bool),
    Limit(usize),
    Tab(usize),
}
impl Cmd {
    fn group(self) -> u8 {
        match self {
            Self::Sort | Self::Show => 0,
            Self::Customize => 2,
            _ => 1,
        }
    }
    fn nested(self) -> bool {
        matches!(self, Self::Sort | Self::Show | Self::Move)
    }
    fn glyph(self) -> Option<&'static str> {
        Some(match self {
            Self::Sort => "sec-sort",
            Self::Show => "sec-show",
            Self::Up => "sec-up",
            Self::Down => "sec-down",
            Self::Move => "sec-move",
            Self::Remove => "sec-remove",
            Self::Customize => "nav-custom",
            Self::Tab(_) => "plus",
            _ => return None,
        })
    }
}
impl Nori {
    pub(super) fn open_section_menu(
        &mut self,
        kind: Section,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.outliner.request = None;
        self.outliner.pending = None;
        self.outliner.filter = None;
        self.outliner.branch = None;
        self.outliner.child = None;
        self.outliner.cursor = None;
        self.menu_anchor = self.outliner.actions[kind as usize].bounds().bottom_left()
            + point(px(0.), px(SECTION_GAP));
        self.show(Popup::SectionMenu(kind), w, cx);
    }

    fn section_commands(&self, kind: Section, branch: Option<Cmd>) -> Vec<Cmd> {
        use Cmd::*;
        let nav = &self.workspace.navigation;
        match branch {
            Some(Sort) => vec![Manual(true), Manual(false)],
            Some(Show) => kind.limits().iter().copied().map(Limit).collect(),
            Some(Move) => (0..=nav.tabs.len()).map(Tab).collect(),
            _ => {
                let sections = &nav.current().sections;
                let Some(index) = sections.iter().position(|s| *s == kind) else {
                    return vec![];
                };
                let mut commands = Vec::new();
                if kind == Section::Private {
                    commands.push(Sort);
                }
                commands.push(Show);
                if index > 0 {
                    commands.push(Up);
                }
                if index + 1 < sections.len() {
                    commands.push(Down);
                }
                commands.extend([Move, Remove, Customize]);
                commands
            }
        }
    }
    fn section_disabled(&self, _kind: Section, command: Cmd) -> bool {
        let nav = &self.workspace.navigation;
        match command {
            Cmd::Tab(i) if i == nav.tabs.len() => i >= SIDE_MAX_TABS,
            Cmd::Tab(i) => nav.active == i,
            _ => false,
        }
    }
    fn branch(&mut self, command: Option<Cmd>) {
        if self.outliner.branch != command {
            if command.is_some() {
                self.popup_layers[1] = Default::default();
            }
            self.outliner.branch = command;
            self.outliner.child = None;
        }
    }
    fn section_choose(&mut self, kind: Section, cmd: Cmd, w: &mut Window, cx: &mut Context<Self>) {
        use Cmd::*;
        if self.section_disabled(kind, cmd) {
            return;
        }
        let nav = &mut self.workspace.navigation;
        match cmd {
            Sort | Show | Move => {
                self.branch(Some(cmd));
                self.outliner.child = Some(0);
                cx.notify();
                return;
            }
            Manual(v) => nav.manual_private = v,
            Limit(n) => nav.current_mut().set_limit(kind, n),
            Up | Down => {
                if let Some(index) = nav.current().sections.iter().position(|k| *k == kind) {
                    nav.current_mut().reorder(
                        kind,
                        if cmd == Up {
                            index.saturating_sub(1)
                        } else {
                            index + 1
                        },
                    );
                }
            }
            Remove => nav.current_mut().remove(kind),
            Customize => self.panel.customize = true,
            Tab(to) => {
                if to != nav.active && nav.transfer(kind, to) {
                    self.list_scroll = ScrollHandle::new();
                }
            }
        }
        self.popup = None;
        self.focus.focus(w, cx);
        self.save(cx);
    }
    pub(crate) fn outliner_key(
        &mut self,
        key: &str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if let Some(Popup::PageList(kind)) = self.popup {
            if key == "escape" {
                self.popup = None;
                if self.outliner.pinned {
                    self.focus.focus(w, cx);
                }
                cx.notify();
                return true;
            }
            if !self.outliner.pinned {
                return false;
            }
            let event = match key {
                "down" => Edit::Step(1),
                "up" => Edit::Step(-1),
                "enter" => Edit::Submit,
                _ => return false,
            };
            self.flyout_input(kind, &event, w, cx);
            return true;
        }
        let Some(Popup::SectionMenu(kind)) = self.popup else {
            return false;
        };
        let branch = self.outliner.branch;
        let cmds = self.section_commands(kind, branch);
        if cmds.is_empty() {
            self.popup = None;
            cx.notify();
            return true;
        }
        let selected = if branch.is_some() {
            self.outliner.child
        } else {
            self.outliner.cursor
        };
        match key {
            "escape" | "left" if branch.is_some() => self.branch(None),
            "escape" => {
                self.popup = None;
                self.focus.focus(w, cx);
            }
            "up" | "down" => {
                let delta = if key == "up" { -1 } else { 1 };
                let mut idx = step(selected, delta, cmds.len());
                for _ in 0..cmds.len() {
                    if !self.section_disabled(kind, cmds[idx]) {
                        break;
                    }
                    idx = step(Some(idx), delta, cmds.len());
                }
                if branch.is_some() {
                    self.outliner.child = Some(idx);
                } else {
                    self.outliner.cursor = Some(idx);
                }
            }
            "enter" | "right" => {
                let Some(&cmd) = cmds.get(selected.unwrap_or(0)) else {
                    return true;
                };
                if key == "enter" || cmd.nested() {
                    self.section_choose(kind, cmd, w, cx);
                    if cmd.nested() {
                        let sub = self.section_commands(kind, Some(cmd));
                        self.outliner.child =
                            sub.iter().position(|&c| !self.section_disabled(kind, c));
                    }
                }
            }
            _ => return false,
        }
        cx.notify();
        true
    }

    fn section_items(
        &self,
        kind: Section,
        branch: Option<Cmd>,
        frame: MenuFrame,
        cx: &mut Context<Self>,
    ) -> (Stateful<Div>, f32, f32) {
        use Cmd::*;
        let nav = &self.workspace.navigation;
        let child = branch.is_some();
        let scroll = if child {
            &self.outliner.options
        } else {
            &self.outliner.settings
        };
        let selected = if child {
            self.outliner.child
        } else {
            self.outliner.cursor
        };
        let mut panel = frame
            .panel()
            .id(if child {
                "section-options"
            } else {
                "section-settings"
            })
            .track_scroll(scroll)
            .occlude()
            .w(px(SECTION_WIDTH))
            .absolute();
        let mut height = MENU_PAD;
        let mut offset = 0.;
        let mut group = None;
        for (index, cmd) in self.section_commands(kind, branch).into_iter().enumerate() {
            let id = if cmd == Tab(nav.tabs.len()) {
                2
            } else {
                cmd.group()
            };
            if group.is_some_and(|g| g != id) {
                panel = panel.child(div().h(px(1.)).my(px(MENU_PAD)).bg(rgb(BORDER)));
                height += 1. + 2. * MENU_PAD + MENU_GAP;
            }
            group = Some(id);
            if selected == Some(index) {
                offset = height - MENU_PAD;
            }
            let checked = match cmd {
                Manual(v) => nav.manual_private == v,
                Limit(v) => nav.current().limit(kind) == v,
                Tab(i) => nav.active == i,
                _ => false,
            };
            let label = match cmd {
                Sort => SEC_SORT,
                Show => SEC_SHOW,
                Up => SEC_UP,
                Down => SEC_DOWN,
                Move => SEC_MOVE,
                Remove => SEC_REMOVE,
                Customize => NAV_CUSTOMIZE,
                Manual(true) => SEC_MANUAL,
                Manual(false) => SEC_EDITED,
                Tab(i) => nav.tabs.get(i).map_or(SEC_NEW, |t| t.name.as_str()),
                Limit(_) => "",
            };
            let text = if let Limit(n) = cmd {
                SEC_ITEMS.replace("{limit}", &n.to_string())
            } else {
                label.to_string()
            };
            let disabled = self.section_disabled(kind, cmd);
            let mut item = frame.item((
                if child {
                    "section-option"
                } else {
                    "section-item"
                },
                index,
            ));
            if let Tab(i) = cmd
                && let Some(tab) = nav.tabs.get(i)
            {
                item = item.child(super::tab_icons::glyph(tab.icon_name(), SIDE_GLYPH));
            } else if let Some(glyph) = cmd.glyph() {
                item = item.child(icon(glyph, SIDE_GLYPH));
            }
            item = item.child(div().flex_1().min_w_0().truncate().child(text));
            if cmd == Sort || cmd == Show {
                let value = if cmd == Sort {
                    if nav.manual_private {
                        SEC_MANUAL
                    } else {
                        SEC_EDITED
                    }
                    .to_string()
                } else {
                    nav.current().limit(kind).to_string()
                };
                item = item.child(
                    div()
                        .text_size(px(CAPTION_FONT))
                        .text_color(rgb(MUTED))
                        .child(value),
                );
            }
            if cmd.nested() {
                item = item.child(icon("right", TREE_ARROW));
            }
            if checked {
                item = item.child(icon("sec-check", 16.));
            }
            panel = panel.child(
                item.when(disabled, |el| el.opacity(SIDE_TAB_DIM).cursor_default())
                    .when(selected == Some(index), |el| el.bg(rgb(HOVER)))
                    .on_mouse_move(cx.listener(move |s, _: &MouseMoveEvent, _, cx| {
                        if child {
                            if s.outliner.child == Some(index) {
                                return;
                            }
                            s.outliner.child = Some(index);
                        } else {
                            if s.outliner.cursor == Some(index) {
                                return;
                            }
                            s.outliner.cursor = Some(index);
                            s.branch(cmd.nested().then_some(cmd));
                        }
                        cx.notify();
                    }))
                    .on_click(cx.listener(move |s, _, w, cx| {
                        cx.stop_propagation();
                        if !child {
                            s.outliner.cursor = Some(index);
                        }
                        s.section_choose(kind, cmd, w, cx);
                    })),
            );
            height += MENU_ROW + MENU_GAP;
        }
        (panel, height + MENU_PAD - MENU_GAP, offset)
    }

    pub(super) fn section_menu(
        &mut self,
        kind: Section,
        frame: MenuFrame,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let (base, h, offset) = self.section_items(kind, None, MenuFrame::OPAQUE, cx);
        let (x, y) = self.outliner_origin(w, SECTION_WIDTH, h);
        let mut layer = div()
            .id("section-overlay")
            .absolute()
            .inset_0()
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|s, _, _, cx| {
                    s.popup = None;
                    cx.notify();
                }),
            )
            .child(
                self.popup_layers[0].wrap(
                    base.left(px(x))
                        .top(px(y))
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()),
                    Origin::TopLeft,
                    frame,
                ),
            );
        if let Some(branch) = self.outliner.branch {
            let motion = self.popup_layers[1].frame(Popup::SectionMenu(kind), w, cx);
            let (sub, h, _) = self.section_items(kind, Some(branch), MenuFrame::OPAQUE, cx);
            let view = w.viewport_size();
            let right = x + SECTION_WIDTH + SECTION_GAP;
            let left = if right + SECTION_WIDTH <= f32::from(view.width) - MENU_PAD {
                right
            } else {
                (x - SECTION_WIDTH - SECTION_GAP).max(MENU_PAD)
            };
            let top = (y + offset)
                .min(f32::from(view.height) - h - MENU_PAD)
                .max(MENU_PAD);
            layer = layer.child(
                self.popup_layers[1].wrap(
                    sub.left(px(left))
                        .top(px(top))
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()),
                    Origin::Fade,
                    motion,
                ),
            );
        }
        layer
    }
}
