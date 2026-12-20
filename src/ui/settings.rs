//! Desktop preferences and workspace settings for the disconnected workspace.
use super::*;
use crate::theme::Theme;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default, PartialEq, Debug, Serialize, Deserialize)]
pub(crate) enum StartPage {
    #[default]
    Last,
    First,
    Library,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Preferences {
    pub theme: Theme,
    pub zoom: super::zoom::Zoom,
    pub name: String,
    pub icon: String,
    pub newline: bool,
    pub new_tab_search: bool,
    pub fresh_start: bool,
    pub check_updates: bool,
    pub default_page: StartPage,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            theme: Theme::Dark,
            zoom: Default::default(),
            name: "My workspace".into(),
            icon: String::new(),
            newline: false,
            new_tab_search: true,
            fresh_start: false,
            check_updates: false,
            default_page: StartPage::Last,
        }
    }
}

impl Tab {
    pub(crate) fn default_page(workspace: &Workspace) -> Self {
        let page = workspace.preferences.default_page;
        let id = match page {
            StartPage::First => workspace
                .section_ids(navigation::Section::Private)
                .first()
                .copied()
                .unwrap_or_else(|| workspace.start_page()),
            _ => workspace.start_page(),
        };
        Self {
            id,
            library: (page == StartPage::Library).then_some(LibraryView::Recent),
            ..Default::default()
        }
    }
    pub(crate) fn startup(workspace: &Workspace) -> (Vec<Self>, usize) {
        if workspace.preferences.fresh_start {
            (vec![Self::default_page(workspace)], 0)
        } else {
            Self::restore(workspace)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Field {
    Theme,
    Enter,
    NewTab,
    Startup,
    DefaultPage,
    Name,
    Icon,
    Sync,
    Files,
    Updates,
    Background,
}
const FIELDS: [Field; 7] = [
    Field::Theme,
    Field::Enter,
    Field::NewTab,
    Field::Startup,
    Field::DefaultPage,
    Field::Name,
    Field::Icon,
];
pub(super) const SYNC: usize = 2;
pub(super) const FILES: usize = 3;
pub(super) const UPDATES: usize = 4;
const PAGES: [(&str, &str, &str, &str); 5] = [
    (PREF_ACCOUNT, PREF_PREFERENCES, PREF_DESC, "nav-custom"),
    (
        PREF_WORKSPACE,
        PREF_GENERAL,
        PREF_GENERAL_DESC,
        "space-gear",
    ),
    (
        PREF_WORKSPACE,
        "Notion sync",
        "Manage your connection and the pages available on this device.",
        "sec-sort",
    ),
    (
        PREF_WORKSPACE,
        "Files & backups",
        "Work with local files, import pages or save a copy of your workspace.",
        "page-export",
    ),
    (
        "App",
        "Updates",
        "Check for new versions of Notion Phoenix on GitHub.",
        "page-import",
    ),
];
impl Field {
    fn page(self) -> usize {
        match self {
            Self::Sync => SYNC,
            Self::Files => FILES,
            Self::Updates => UPDATES,
            Self::Name | Self::Icon => 1,
            _ => 0,
        }
    }
    fn copy(self) -> (&'static str, &'static str) {
        match self {
            Self::Theme => (PREF_THEME, PREF_THEME_DESC),
            Self::Enter => (PREF_ENTER, PREF_ENTER_DESC),
            Self::NewTab => (PREF_NEW, PREF_NEW_DESC),
            Self::Startup => (PREF_START, PREF_START_DESC),
            Self::DefaultPage => (PREF_DEFAULT, PREF_DEFAULT_DESC),
            Self::Name => (PREF_NAME, PREF_NAME_DESC),
            Self::Icon => (PREF_ICON_TITLE, PREF_ICON_DESC),
            Self::Sync => (
                "Notion sync",
                "Connect, login, account, sign in, OAuth, token, automatic downloads and uploads",
            ),
            Self::Files => (
                "Files & backups",
                "Import export Markdown offline folder storage restore data",
            ),
            Self::Updates => (
                "Updates",
                "GitHub releases download version build changelog what's new",
            ),
            Self::Background => (
                "Background search",
                "Desktop tray global keyboard shortcut launcher",
            ),
        }
    }
    fn section(self) -> Option<&'static str> {
        match self {
            Self::Theme => Some(PREF_APPEARANCE),
            Self::Enter => Some(PREF_INPUT),
            Self::NewTab => Some(PREF_DESKTOP),
            Self::Name => Some(PREF_WORKSPACE_TITLE),
            _ => None,
        }
    }
    fn options(self) -> &'static [&'static str] {
        match self {
            Self::Theme => &[PREF_SYSTEM, PREF_LIGHT, PREF_DARK],
            Self::Startup => &[PREF_CONTINUE, PREF_START_DEFAULT],
            Self::DefaultPage => &[PREF_LAST, PREF_FIRST, LIBRARY],
            _ => &[],
        }
    }
    fn current(self, p: &Preferences) -> usize {
        match self {
            Self::Theme => p.theme as usize,
            Self::Startup => usize::from(p.fresh_start),
            Self::DefaultPage => p.default_page as usize,
            Self::Enter => usize::from(p.newline),
            Self::NewTab => usize::from(p.new_tab_search),
            _ => 0,
        }
    }
    fn matches(self, query: &str) -> bool {
        if self == Self::Theme
            && PREF_THEME_ALIASES
                .iter()
                .any(|s| s.to_lowercase().contains(query))
        {
            return true;
        }
        let (title, desc) = self.copy();
        [
            title,
            desc,
            self.section().unwrap_or_default(),
            PAGES[self.page()].1,
        ]
        .into_iter()
        .chain(self.options().iter().copied())
        .any(|s| s.to_lowercase().contains(query))
    }
}
#[derive(Clone, Copy)]
enum Leave {
    Close,
    Navigate(usize, Option<Field>),
}
pub(crate) struct Settings {
    pending: Option<Leave>,
    pub name: Entity<TextInput>,
    pub query: Entity<TextInput>,
    pub modal: ScrollHandle,
    pub sidebar: ScrollHandle,
    pub tabs: [ScrollHandle; PAGES.len()],
    pub(super) updates: super::updates::Updates,
    pub(super) files_message: String,
    pub(super) files_busy: bool,
    pub controls: [ScrollHandle; 7],
    pub scroll: ScrollHandle,
    pub menu: ScrollHandle,
    pub icon: ScrollHandle,
    pub page: usize,
    pub picking: bool,
    pub dropdown: Option<Field>,
    choice: usize,
    cursor: Option<Field>,
    result: usize,
    motion: [(Tween, Tween); 2],
    previous: Option<FocusHandle>,
}
impl Settings {
    pub(crate) fn new(w: &mut Window, cx: &mut Context<Nori>) -> Self {
        let name = cx.new(|cx| {
            let mut input = TextInput::new(String::new(), PREF_NAME_HINT, true, cx);
            input.max_utf16_len = Some(PREF_NAME_LEN as usize);
            input
        });
        let query = cx.new(|cx| TextInput::new(String::new(), PREF_SEARCH, true, cx));
        cx.subscribe_in(&query, w, |s, _, event, w, cx| {
            if s.popup != Some(Popup::Settings) {
                return;
            }
            match event {
                Edit::Change => {
                    s.settings.result = 0;
                    s.settings.cursor = None;
                }
                Edit::Step(delta) => s.move_settings_result(*delta, cx),
                Edit::Submit => s.jump_to_setting(w, cx),
                _ => return,
            }
            cx.notify();
        })
        .detach();
        cx.subscribe_in(&name, w, |s, _, event, w, cx| {
            if s.popup != Some(Popup::Settings) {
                return;
            }
            if matches!(event, Edit::Submit) {
                s.save_workspace_name(w, cx)
            }
            cx.notify()
        })
        .detach();
        Self {
            name,
            query,
            modal: Default::default(),
            sidebar: Default::default(),
            tabs: Default::default(),
            updates: Default::default(),
            files_message: String::new(),
            files_busy: false,
            controls: Default::default(),
            scroll: Default::default(),
            menu: Default::default(),
            icon: Default::default(),
            page: 0,
            picking: false,
            pending: None,
            dropdown: None,
            choice: 0,
            cursor: None,
            result: 0,
            motion: Default::default(),
            previous: None,
        }
    }
    fn results(&self, cx: &App) -> Vec<Field> {
        let q = self.query.read(cx).content.trim().to_lowercase();
        if q.is_empty() {
            return Vec::new();
        }
        FIELDS
            .into_iter()
            .chain([Field::Sync, Field::Files, Field::Updates, Field::Background])
            .filter(|f| f.matches(&q))
            .collect()
    }
}

impl Nori {
    pub(crate) fn workspace_picker(&self) -> bool {
        self.popup == Some(Popup::Settings) && self.settings.picking
    }
    pub(super) fn open_settings(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.settings.pending = None;
        self.settings.previous = self.footer.previous.take().or_else(|| w.focused(cx));
        self.settings.dropdown = None;
        self.sync.adding = false;
        self.settings.picking = false;
        self.settings.motion = Default::default();
        self.settings.name.update(cx, |q, cx| {
            q.set(self.workspace.preferences.name.clone(), w, cx)
        });
        self.show(Popup::Settings, w, cx);
        self.go_settings(0, None, w, cx);
    }
    pub(super) fn open_sync_settings(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.open_settings(w, cx);
        self.go_settings(SYNC, None, w, cx);
    }
    pub(super) fn confirm_settings(&self) -> bool {
        self.settings.pending.is_some()
    }
    fn defer_workspace_change(
        &mut self,
        leave: Leave,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.settings.page != 1
            || self.settings.name.read(cx).content.as_ref() == self.workspace.preferences.name
        {
            return false;
        }
        self.settings.pending = Some(leave);
        self.focus.focus(w, cx);
        cx.notify();
        true
    }
    pub(super) fn resolve_workspace_change(
        &mut self,
        save: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(leave) = self.settings.pending.take() else {
            return;
        };
        if save {
            let draft = self.settings.name.read(cx).content.trim();
            if draft.is_empty() || draft.encode_utf16().count() > PREF_NAME_LEN as usize {
                self.activate_setting(Field::Name, w, cx);
                return;
            }
            self.save_workspace_name(w, cx);
        } else {
            self.settings.name.update(cx, |q, cx| {
                q.set(self.workspace.preferences.name.clone(), w, cx)
            })
        }
        match leave {
            Leave::Close => self.close_settings(w, cx),
            Leave::Navigate(page, field) => self.go_settings(page, field, w, cx),
        }
    }
    pub(super) fn close_settings(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.defer_workspace_change(Leave::Close, w, cx) {
            return;
        }
        self.popup = None;
        self.settings.dropdown = None;
        self.settings.picking = false;
        if let Some(focus) = self.settings.previous.take() {
            focus.focus(w, cx)
        } else {
            self.focus.focus(w, cx)
        }
        cx.notify()
    }
    pub(super) fn go_settings(
        &mut self,
        page: usize,
        field: Option<Field>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if page != self.settings.page
            && self.defer_workspace_change(Leave::Navigate(page, field), w, cx)
        {
            return;
        }
        self.settings.page = page;
        self.settings.cursor = field.filter(|f| FIELDS.contains(f));
        self.settings
            .query
            .update(cx, |q, cx| q.set(String::new(), w, cx));
        self.settings.result = 0;
        self.settings.dropdown = None;
        self.settings.scroll.set_offset(Point::default());
        if let Some(f) = field {
            let index = FIELDS
                .into_iter()
                .filter(|x| x.page() == page)
                .position(|x| x == f)
                .unwrap_or(if f == Field::Background { 5 } else { 0 });
            self.settings.scroll.scroll_to_item(index + 1);
        }
        self.focus.focus(w, cx);
        cx.notify()
    }
    fn move_settings_result(&mut self, delta: isize, cx: &App) {
        let n = self.settings.results(cx).len();
        self.settings.result = self
            .settings
            .result
            .saturating_add_signed(delta)
            .min(n.saturating_sub(1));
    }
    fn jump_to_setting(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(&field) = self.settings.results(cx).get(self.settings.result) {
            self.go_settings(field.page(), Some(field), w, cx);
        }
    }
    fn save_workspace_name(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let name = self.settings.name.read(cx).content.trim().to_owned();
        if name.is_empty() || name.encode_utf16().count() > PREF_NAME_LEN as usize {
            return;
        }
        self.settings
            .name
            .update(cx, |q, cx| q.set(name.clone(), w, cx));
        self.workspace.preferences.name = name;
        self.focus.focus(w, cx);
        self.save(cx)
    }
    fn choose_setting(
        &mut self,
        field: Field,
        index: usize,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let p = &mut self.workspace.preferences;
        match field {
            Field::Theme => p.theme = [Theme::System, Theme::Light, Theme::Dark][index],
            Field::Startup => p.fresh_start = index == 1,
            Field::DefaultPage => {
                p.default_page = [StartPage::Last, StartPage::First, StartPage::Library][index]
            }
            Field::NewTab => p.new_tab_search = !p.new_tab_search,
            Field::Enter => {
                p.newline = !p.newline;
                self.comment
                    .update(cx, |f, _| f.newline_on_enter = p.newline)
            }
            _ => return,
        }
        self.settings.dropdown = None;
        self.focus.focus(w, cx);
        self.save(cx);
    }
    fn activate_setting(&mut self, field: Field, w: &mut Window, cx: &mut Context<Self>) {
        self.settings.cursor = Some(field);
        match field {
            Field::Enter | Field::NewTab => self.choose_setting(field, 0, w, cx),
            Field::Name => self
                .settings
                .name
                .update(cx, |q, cx| q.focus_at(q.content.len(), w, cx)),
            Field::Icon => self.pick_workspace_icon(w, cx),
            _ => {
                self.settings.dropdown = Some(field);
                self.settings.choice = field.current(&self.workspace.preferences);
                self.focus.focus(w, cx)
            }
        }
        cx.notify();
    }
    pub(crate) fn settings_key(
        &mut self,
        e: &KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = e.keystroke.key.as_str();
        let mods = e.keystroke.modifiers;
        if self.dialog_key(e, w, cx) {
            return true;
        }
        if self.workspace_picker() {
            return self.header_key(key, w, cx);
        }
        if let Some(field) = self.settings.dropdown {
            let count = field.options().len();
            let i = self.settings.choice;
            match key {
                "escape" => self.settings.dropdown = None,
                "up" | "down" | "tab" => {
                    self.settings.choice = (i + if key == "up" || mods.shift {
                        count - 1
                    } else {
                        1
                    }) % count
                }
                "home" => self.settings.choice = 0,
                "end" => self.settings.choice = count - 1,
                "enter" | "space" => self.choose_setting(field, i, w, cx),
                _ => {}
            }
            cx.notify();
            return true;
        }
        let searching = self.settings.query.focus_handle(cx).is_focused(w);
        let editing = self.settings.name.focus_handle(cx).is_focused(w);
        if self.settings.page == SYNC && !searching && key != "escape" && !mods.control {
            return false;
        }
        match key {
            "escape" if !self.settings.query.read(cx).content.is_empty() => {
                self.settings
                    .query
                    .update(cx, |q, cx| q.set(String::new(), w, cx));
                self.settings.result = 0
            }
            "escape" => self.close_settings(w, cx),
            "f" if mods.control => self
                .settings
                .query
                .update(cx, |q, cx| q.focus_at(q.content.len(), w, cx)),
            "tab" if mods.control => {
                let step = if mods.shift { PAGES.len() - 1 } else { 1 };
                self.go_settings((self.settings.page + step) % PAGES.len(), None, w, cx)
            }
            "up" | "down" if searching => {
                self.move_settings_result(if key == "up" { -1 } else { 1 }, cx)
            }
            "enter" if searching => self.jump_to_setting(w, cx),
            "tab" | "down" | "up" if !editing || key == "tab" => {
                let fields: Vec<_> = FIELDS
                    .into_iter()
                    .filter(|f| f.page() == self.settings.page)
                    .collect();
                let n = fields.len();
                if n == 0 {
                    return false;
                }
                let prev = mods.shift || key == "up";
                let i = self
                    .settings
                    .cursor
                    .and_then(|f| fields.iter().position(|x| *x == f))
                    .map_or(if prev { n - 1 } else { 0 }, |i| {
                        (i + if prev { n - 1 } else { 1 }) % n
                    });
                self.settings.cursor = Some(fields[i]);
                self.settings.scroll.scroll_to_item(i + 1);
                self.focus.focus(w, cx)
            }
            "enter" | "space" if !editing && !searching => {
                if let Some(field) = self.settings.cursor {
                    self.activate_setting(field, w, cx)
                }
            }
            _ => return false,
        }
        cx.notify();
        true
    }

    fn settings_sidebar(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let q = self.settings.query.read(cx).content.trim();
        let mut nav = column()
            .id("settings-navigation")
            .min_h_0()
            .overflow_y_scroll()
            .flex_1()
            .p(px(PREF_PAD));
        if q.is_empty() {
            nav = nav.gap(px(PREF_TAB_Y));
            for (i, (group, title, _, glyph)) in PAGES.into_iter().enumerate() {
                nav = nav.child(
                    column()
                        .gap(px(PREF_TAB_Y))
                        .when(i == 0 || PAGES[i - 1].0 != group, |el| {
                            el.when(i > 0, |e| e.mt(px(PREF_GROUP))).child(
                                div()
                                    .px(px(PREF_CAP_X))
                                    .py(px(PREF_CAP_Y))
                                    .text_size(px(PREF_CAPTION_SIZE))
                                    .line_height(px(PREF_CAPTION_LINE))
                                    .text_color(rgb(MUTED))
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(group),
                            )
                        })
                        .child(
                            button(("settings-tab", i))
                                .track_scroll(&self.settings.tabs[i])
                                .h(px(PREF_TAB_H))
                                .px(px(PREF_TAB_X))
                                .rounded(px(PREF_TAB_R))
                                .gap(px(PREF_TAB_GAP))
                                .when(self.settings.page == i, |el| el.bg(rgba(SIDE_INTERACTIVE)))
                                .child(row().size(px(PREF_SLOT)).justify_center().child(
                                    icon(glyph, SIDE_GLYPH).text_color(rgb(
                                        if self.settings.page == i { TEXT } else { LABEL },
                                    )),
                                ))
                                .child(title)
                                .on_click(
                                    cx.listener(move |s, _, w, cx| s.go_settings(i, None, w, cx)),
                                ),
                        ),
                );
            }
        } else {
            let results = self.settings.results(cx);
            if results.is_empty() {
                nav = nav.child(
                    div()
                        .px(px(PREF_PAD))
                        .py(px(PREF_LINE))
                        .text_color(rgb(LABEL))
                        .child(PREF_EMPTY.replace("{query}", q)),
                )
            }
            for (i, f) in results.into_iter().enumerate() {
                nav = nav.child(
                    column()
                        .id(("settings-hit", i))
                        .cursor_pointer()
                        .px(px(PREF_CAP_X))
                        .py(px(PREF_CAP_Y))
                        .rounded(px(PREF_TAB_R))
                        .when(self.settings.result == i, |el| {
                            el.bg(rgba(SIDE_INTERACTIVE))
                        })
                        .child(
                            div()
                                .text_size(px(PREF_CAPTION_SIZE))
                                .text_color(rgb(LABEL))
                                .child(PAGES[f.page()].1),
                        )
                        .child(f.copy().0)
                        .on_mouse_move(cx.listener(move |s, _, _, cx| {
                            if s.settings.result != i {
                                s.settings.result = i;
                                cx.notify()
                            }
                        }))
                        .on_click(
                            cx.listener(move |s, _, w, cx| s.go_settings(f.page(), Some(f), w, cx)),
                        ),
                )
            }
        }
        column()
            .id("settings-sidebar")
            .track_scroll(&self.settings.sidebar)
            .flex_shrink_0()
            .w(px(PREF_SIDE))
            .h_full()
            // GPUI clips descendants to a rectangle. Round the painted panes too.
            .rounded_l(px(PREF_R))
            .bg(rgb(SIDE))
            .child(
                row()
                    .id("settings-query")
                    .mx(px(PREF_PAD))
                    .mt(px(PREF_PAD))
                    .mb(px(PREF_QUERY_BOTTOM))
                    .px(px(PREF_QUERY_X))
                    .rounded(px(PREF_TAB_R))
                    .flex_shrink_0()
                    .h(px(PREF_QUERY_H))
                    .border_1()
                    .border_color(rgba(SIDE_DIVIDER_COLOR))
                    .child(
                        row()
                            .size(px(PREF_SLOT))
                            .justify_center()
                            .child(icon("lib-search", 16.).text_color(rgb(MUTED))),
                    )
                    .child(div().min_w_0().flex_1().child(self.settings.query.clone()))
                    .when(!q.is_empty(), |el| {
                        el.child(
                            button("settings-clear")
                                .size(px(PREF_SLOT))
                                .px_0()
                                .justify_center()
                                .child(icon("tab-close", 16.))
                                .on_click(cx.listener(|s, _, w, cx| {
                                    s.settings
                                        .query
                                        .update(cx, |q, cx| q.set(String::new(), w, cx));
                                    s.settings.result = 0;
                                    cx.notify()
                                })),
                        )
                    }),
            )
            .child(nav)
    }
    fn setting_control(&mut self, f: Field, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let control = &self.settings.controls[f as usize];
        let current = f.current(&self.workspace.preferences);
        if f == Field::Name {
            let name = self.settings.name.read(cx).content.as_ref();
            let dirty = name != self.workspace.preferences.name;
            let len = name.encode_utf16().count();
            let valid = !name.trim().is_empty() && len <= PREF_NAME_LEN as usize;
            return row()
                .id("settings-name")
                .track_scroll(control)
                .w_full()
                .max_w(px(PREF_NAME_W))
                .h(px(36.))
                .px(px(PREF_PAD))
                .border_1()
                .border_color(if valid {
                    rgba(SIDE_DIVIDER_COLOR)
                } else {
                    rgb(DIALOG_RED)
                })
                .rounded(px(PREF_TAB_R))
                .child(div().flex_1().min_w_0().child(self.settings.name.clone()))
                .when(dirty && len > 60, |el| {
                    el.child(
                        div()
                            .px(px(PREF_QUERY_X))
                            .text_color(rgb(MUTED))
                            .child(format!("{len}/{}", PREF_NAME_LEN as usize)),
                    )
                })
                .when(dirty, |el| {
                    el.child(
                        row()
                            .id("save-name")
                            .bg(rgb(SETUP_BLUE))
                            .text_color(rgb(SETUP_INK))
                            .h(px(PREF_SLOT))
                            .px(px(PREF_PAD))
                            .rounded(px(PREF_TAB_R))
                            .child(PREF_SAVE)
                            .when(!valid, |el| el.opacity(0.45))
                            .when(valid, |el| {
                                el.cursor_pointer().on_click(
                                    cx.listener(|s, _, w, cx| s.save_workspace_name(w, cx)),
                                )
                            }),
                    )
                })
                .into_any_element();
        }
        if f == Field::Icon {
            return row()
                .id("settings-icon")
                .size(px(PREF_ICON_BOX))
                .track_scroll(&self.settings.icon)
                .justify_center()
                .border_1()
                .border_color(rgba(SIDE_DIVIDER_COLOR))
                .rounded(px(PREF_ICON_R))
                .cursor_pointer()
                .child(footer::workspace_image(
                    &self.workspace.preferences,
                    PREF_ICON,
                    true,
                ))
                .on_click(cx.listener(move |s, _, w, cx| s.activate_setting(f, w, cx)))
                .into_any_element();
        }
        let mut el = row()
            .id(("setting", f as usize))
            .track_scroll(control)
            .flex_shrink_0()
            .cursor_pointer()
            .min_h(px(PREF_TAB_H))
            .on_click(cx.listener(move |s, _, w, cx| s.activate_setting(f, w, cx)));
        if matches!(f, Field::Enter | Field::NewTab) {
            let motion = &mut self.settings.motion[usize::from(f == Field::NewTab)];
            el = el.child(actions::toggle(current == 1, motion, w, cx))
        } else {
            el = el
                .px(px(PREF_PAD))
                .gap(px(PREF_TAB_GAP))
                .rounded(px(PREF_TAB_R))
                .border_1()
                .border_color(rgba(SIDE_DIVIDER_COLOR))
                .hover(|e| e.bg(rgba(SIDE_INTERACTIVE)))
                .child(f.options()[current])
                .child(icon("space-arrow", SPACE_ARROW))
        }
        el.into_any_element()
    }
    fn settings_content(&mut self, width: f32, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let page = self.settings.page;
        let (_, title, description, _) = PAGES[page];
        let inset = (f32::from(w.viewport_size().width) * PREF_INSET_VW / 100.)
            .clamp(PREF_INSET_MIN, PREF_INSET_MAX);
        let room = (width - 2. * inset).min(PREF_CONTENT);
        let mut list = column()
            .id(("settings-content", page))
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.settings.scroll)
            .px(px((width - room) / 2.))
            .pt(px(PREF_TOP))
            .pb(px(PREF_GAP))
            .child(
                column()
                    .flex_shrink_0()
                    .gap(px(PREF_PAD))
                    .mb(px(if page >= SYNC { 20. } else { PREF_GAP }))
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(PREF_TITLE_SIZE))
                            .line_height(px(PREF_TITLE_LINE))
                            .child(title),
                    )
                    .child(
                        div()
                            .text_size(px(PREF_DESC_SIZE))
                            .line_height(px(PREF_DESC_LINE))
                            .child(description),
                    ),
            );
        for f in FIELDS.into_iter().filter(|f| f.page() == page) {
            let (label, description) = f.copy();
            let stack = matches!(f, Field::Name | Field::Icon) || room < 420.;
            let setting = if stack { column() } else { row() };
            let control = self.setting_control(f, w, cx);
            let gap = if f == Field::Theme || f == Field::Name {
                0.
            } else if f.section().is_some() {
                PREF_SECTION
            } else {
                PREF_FIELD_GAP
            };
            list = list.child(
                column()
                    .flex_shrink_0()
                    .pt(px(gap))
                    .when_some(f.section(), |el, section| {
                        el.child(
                            div()
                                .font_weight(FontWeight::MEDIUM)
                                .text_size(px(PREF_SECTION_FONT))
                                .line_height(px(22.))
                                .pb(px(PREF_LINE))
                                .mb(px(PREF_SECTION_FONT))
                                .border_b_1()
                                .border_color(rgba(SIDE_DIVIDER_COLOR))
                                .child(section),
                        )
                    })
                    .child(
                        setting
                            .mx(px(-9.))
                            .px(px(9.))
                            .my(px(-6.))
                            .py(px(6.))
                            .gap(px(PREF_LINE))
                            .when(self.settings.cursor == Some(f), |el| {
                                el.rounded(px(PREF_TAB_R)).bg(rgba(SIDE_INTERACTIVE))
                            })
                            .child(
                                column()
                                    .min_w_0()
                                    .gap(px(PREF_BYLINE_GAP))
                                    .when(!stack, |el| el.flex_1())
                                    .child(div().font_weight(FontWeight::MEDIUM).child(label))
                                    .child(
                                        div()
                                            .text_size(px(PREF_BYLINE_SIZE))
                                            .line_height(px(PREF_BYLINE_LINE))
                                            .text_color(rgb(LABEL))
                                            .child(description.replace(
                                                "{maxLength}",
                                                &PREF_NAME_LEN.to_string(),
                                            )),
                                    ),
                            )
                            .child(control),
                    ),
            );
        }
        if page == 0 {
            let (enabled, description) = crate::background::status(cx);
            list = list.child(
                row()
                    .gap(px(12.))
                    .py(px(14.))
                    .flex_shrink_0()
                    .child(
                        column()
                            .flex_1()
                            .min_w_0()
                            .gap(px(PREF_BYLINE_GAP))
                            .child(
                                div()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child("Background search"),
                            )
                            .child(
                                div()
                                    .text_size(px(PREF_BYLINE_SIZE))
                                    .line_height(px(PREF_BYLINE_LINE))
                                    .text_color(rgb(LABEL))
                                    .child(description),
                            ),
                    )
                    .child(
                        button("background-search")
                            .bg(rgb(POPOVER))
                            .child(if enabled { "Turn off" } else { "Turn on" })
                            .on_click(cx.listener(|s, _, _, cx| {
                                if let Err(e) = crate::background::toggle(cx) {
                                    s.error = Some(e.to_string());
                                }
                                cx.notify();
                            })),
                    ),
            );
        }
        list = match page {
            SYNC => list.child(self.sync_preferences(w, cx)),
            FILES => list.child(self.files_preferences(cx)),
            UPDATES => list.child(self.update_preferences(cx)),
            _ => list,
        };
        column()
            .flex_1()
            .min_w_0()
            .h_full()
            .rounded_r(px(PREF_R))
            .bg(rgb(CANVAS))
            .child(
                div()
                    .flex_shrink_0()
                    .py(px(PREF_CRUMB))
                    .px(px(PREF_CRUMB + PREF_CRUMB_X))
                    .border_b_1()
                    .border_color(rgba(SIDE_DIVIDER_COLOR))
                    .child(title),
            )
            .child(list)
    }
    fn settings_options(&self, f: Field, cx: &mut Context<Self>) -> Stateful<Div> {
        let selected = f.current(&self.workspace.preferences);
        MenuFrame::OPAQUE
            .panel()
            .id("settings-options")
            .track_scroll(&self.settings.menu)
            .occlude()
            .w(px(PREF_MENU))
            .children(f.options().iter().enumerate().map(|(i, &label)| {
                MenuFrame::OPAQUE
                    .item(("setting-value", i))
                    .when(self.settings.choice == i, |el| el.bg(rgb(HOVER)))
                    .child(label)
                    .child(spacer())
                    .when(i == selected, |el| {
                        el.child(icon("notify-check", SIDE_GLYPH))
                    })
                    .on_mouse_move(cx.listener(move |s, _, _, cx| {
                        if s.settings.choice != i {
                            s.settings.choice = i;
                            cx.notify()
                        }
                    }))
                    .on_click(cx.listener(move |s, _, w, cx| {
                        cx.stop_propagation();
                        s.choose_setting(f, i, w, cx)
                    }))
            }))
    }
    pub(super) fn settings_popup(
        &mut self,
        frame: MenuFrame,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let view = w.viewport_size();
        let width = (f32::from(view.width) * PREF_VW / 100.).min(PREF_MAX);
        let client = (view.height - px(tab_height(w))).max(px(1.));
        let height = (client - px(PREF_MARGIN)).max(client * 0.5);
        let zoom = self.popup_layers[1].frame(Popup::Settings, w, cx);
        let modal = row()
            .id("settings-modal")
            .track_scroll(&self.settings.modal)
            .occlude()
            .w(px(width))
            .h(height)
            .overflow_hidden()
            .rounded(px(PREF_R))
            .shadow(dialog::shadow())
            .text_color(rgb(TEXT))
            .text_size(px(PREF_BODY_SIZE))
            .line_height(px(PREF_BODY_LINE))
            .child(self.settings_sidebar(cx))
            .child(self.settings_content(width - PREF_SIDE, w, cx));
        let mut el = div()
            .id("settings-overlay")
            .absolute()
            .inset_0()
            // Keep the native caption hit targets and the tab strip outside the modal.
            .top(px(tab_height(w)))
            .occlude()
            .on_mouse_down_out(cx.listener(|s, e: &MouseDownEvent, w, cx| {
                if e.position.y >= px(tab_height(w)) || s.popup != Some(Popup::Settings) {
                    return;
                }
                if cfg!(target_os = "windows")
                    && e.position.x
                        >= w.viewport_size().width
                            - px(s.workspace.preferences.zoom.caption_width())
                {
                    return;
                }
                s.close_settings(w, cx);
                if s.confirm_settings() {
                    cx.stop_propagation();
                }
            }))
            .flex()
            .items_center()
            .justify_center()
            .child(
                self.popup_layers[0].wrap(
                    div()
                        .id("settings-underlay")
                        .child(
                            div()
                                .absolute()
                                .left_0()
                                .right_0()
                                .top(px(-tab_height(w)))
                                .h(px(tab_height(w)))
                                .bg(rgba(DIALOG_UNDERLAY)),
                        )
                        .absolute()
                        .inset_0()
                        .bg(rgba(DIALOG_UNDERLAY))
                        .on_click(cx.listener(|s, _, w, cx| s.close_settings(w, cx))),
                    Origin::Fade,
                    frame,
                ),
            )
            .child(self.popup_layers[1].wrap(modal, Origin::Dialog, zoom));
        if let Some(f) = self.settings.dropdown {
            let anchor = self.settings.controls[f as usize].bounds();
            let menu = self.settings_options(f, cx);
            let fade = self.popup_layers[2].frame(Popup::Settings, w, cx);
            el = el
                .child(
                    div()
                        .id("settings-dismiss-menu")
                        .absolute()
                        .inset_0()
                        .occlude()
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.settings.dropdown = None;
                            cx.notify()
                        })),
                )
                .child(
                    anchored()
                        .attach(anchor, Anchor::BottomRight)
                        .anchor(Anchor::TopRight)
                        .offset(point(px(0.), px(SPACE_GAP)))
                        .snap_to_window_with_margin(px(MENU_PAD))
                        .child(self.popup_layers[2].wrap(menu, Origin::TopRight, fade)),
                );
        } else if self.workspace_picker() {
            let fade = self.popup_layers[2].frame(Popup::Icons, w, cx);
            el = el.child(self.header_picker(fade, w, cx));
        }
        el
    }
}

#[cfg(test)]
mod tests {
    use super::{Field, StartPage, Theme};
    use crate::{Tab, Workspace, ui::LibraryView};
    #[test]
    fn legacy_settings_preserve_tab_restore_and_dark_appearance() {
        let mut w = Workspace::sample();
        w.tabs = vec![1, 2];
        w.active_tab = Some(1);
        let mut data = serde_json::to_value(w).unwrap();
        data.as_object_mut().unwrap().remove("preferences");
        let old: Workspace = serde_json::from_value(data).unwrap();
        let (tabs, index) = Tab::startup(&old);
        assert_eq!(tabs[index].id, 2);
        assert_eq!(old.preferences.theme, Theme::Dark);
        assert!(old.preferences.new_tab_search && !old.preferences.newline);
        assert!(Field::Theme.matches("dark mode") && Field::Theme.matches("color scheme"));
    }
    #[test]
    fn chosen_default_page_uses_sidebar_order_or_the_library() {
        let mut w = Workspace::sample();
        w.preferences.fresh_start = true;
        let first = *w.roots().last().unwrap();
        w.navigation.manual_private = true;
        assert!(w.reorder_section(
            crate::navigation::Section::Private,
            first,
            w.roots()[0],
            false
        ));
        w.preferences.default_page = StartPage::First;
        assert_eq!(Tab::startup(&w).0[0].id, first);
        w.preferences.default_page = StartPage::Library;
        assert_eq!(Tab::startup(&w).0[0].library, Some(LibraryView::Recent));
        w.preferences.default_page = StartPage::Last;
        assert_eq!(Tab::startup(&w).0[0].id, w.start_page());
    }
}
