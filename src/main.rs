#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod background;
mod block;
mod blocks;
mod clipboard;
mod code;
#[cfg(all(test, target_os = "windows"))]
mod desktop_test;
mod discussion;
mod editor;
mod emoji;
mod find;
mod history;
mod icons;
mod list;
mod markdown;
mod mention;
mod motion;
mod navigation;
mod notion;
mod page_menu;
mod pages;
mod persistence;
mod reference;
mod residency;
mod rich_text;
mod search;
mod selection;
mod slash;
mod spaces;
mod suggest;
mod table;
mod tabs;
mod theme;
mod trash;
mod tree;

use motion::Tween;
use tabs::{Group, TabUi};
mod input;
mod local_files;
mod ui;
mod workspace;

use gpui::{prelude::*, *};
use input::{Edit, TextInput};
use std::path::PathBuf;
use workspace::{Block, Kind, Page, Workspace};

#[derive(Clone, Copy, PartialEq)]
enum Popup {
    Search,
    Sidebar(navigation::SidebarMenu),
    NewTab,
    TabMenu(usize),
    TabHistory(bool),
    MoveTab(usize),
    Groups,
    NameGroup(Option<usize>),
    Options,
    More,
    Appearance,
    Desktop,
    Trash,
    Versions,
    Share,
    Comments,
    Thread,
    ThreadList,
    AppMenu,
    Help,
    Shortcuts,
    Icons,
    CalloutIcon(block::BlockId, bool),
    Reaction,
    InlineEmoji(usize),
    Mention(usize),
    DateMention,
    Backlinks,
    Cover,
    Slash(usize),
    Block(usize),
    BlockSub(usize, &'static str),
    Turn(usize),
    Workspace,
    Settings,
    Footer,
    LibraryMenu(ui::LibraryMenu),
    PageList(navigation::Section),
    SectionMenu(navigation::Section),
    Calendar,
    InboxFilter,
    Row(usize, bool),
    Rename(usize),
    Destination(pages::Destination),
    Ancestors,
    Language(usize),
    Table(table::Area, bool),
}

#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
struct Tab<U = TabUi> {
    pinned: bool,
    #[serde(skip)]
    ui: U,
    id: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    library: Option<ui::LibraryView>,
    back: Vec<Location>,
    forward: Vec<Location>,
}
// Untagged page IDs keep saved history in older window groups readable.
#[derive(Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
enum Location {
    Page(usize),
    Library(ui::LibraryView),
}
impl Tab {
    fn restore(workspace: &Workspace) -> (Vec<Self>, usize) {
        // Library routes are keyed by the saved tab index. Resolve before
        // removing dead pages so a neighboring tab cannot inherit the route.
        let mut active = None;
        let mut tabs = Vec::new();
        for (i, &id) in workspace.tabs.iter().enumerate() {
            let library = workspace.library_tabs.get(&i).copied();
            let id = if workspace.live(id) {
                id
            } else if library.is_some() {
                workspace.start_page()
            } else {
                continue;
            };
            if workspace.active_tab == Some(i) {
                active = Some(tabs.len())
            }
            tabs.push(Self {
                id,
                library,
                pinned: i < workspace.pinned,
                ..Default::default()
            });
        }
        if tabs.is_empty() {
            let (ids, index) = workspace.initial_tabs();
            return (
                ids.into_iter()
                    .enumerate()
                    .map(|(i, id)| Self {
                        id,
                        pinned: i < workspace.pinned,
                        ..Default::default()
                    })
                    .collect(),
                index,
            );
        }
        let index = active.unwrap_or_else(|| {
            let id = workspace.start_page();
            tabs.iter()
                .position(|tab| tab.current() == Location::Page(id))
                .unwrap_or_else(|| {
                    tabs.push(Self {
                        id,
                        ..Default::default()
                    });
                    tabs.len() - 1
                })
        });
        (tabs, index)
    }
    fn current(&self) -> Location {
        self.library
            .map_or(Location::Page(self.id), Location::Library)
    }
    fn set_location(&mut self, loc: Location) {
        match loc {
            Location::Page(id) => {
                self.id = id;
                self.library = None;
            }
            Location::Library(view) => self.library = Some(view),
        }
    }
    fn visit(&mut self, id: usize) {
        self.visit_location(Location::Page(id))
    }
    fn visit_location(&mut self, loc: Location) {
        if self.current() != loc {
            self.back.push(self.current());
            self.forward.clear();
            self.set_location(loc);
        }
    }
    fn go(&mut self, forward: bool) -> bool {
        let current = self.current();
        let (from, to) = if forward {
            (&mut self.forward, &mut self.back)
        } else {
            (&mut self.back, &mut self.forward)
        };
        if let Some(next) = from.pop() {
            to.push(current);
            self.set_location(next);
            true
        } else {
            false
        }
    }
}

struct Nori {
    workspace: Workspace,
    file: PathBuf,
    shared: Entity<Workspace>,
    primary: bool,
    groups: Vec<Group>,
    group: usize,
    group_input: Entity<TextInput>,
    closed: Vec<tabs::ClosedTabs>,
    tab_drag: Option<(usize, usize)>,
    menu_anchor: Point<Pixels>,
    menu_selection: Option<usize>,
    search_motion: [Tween; 3],
    effects: ui::Effects,
    header: ui::Header,
    popup_layers: [ui::PopupLayer; 3],
    dialog: ui::DialogState,
    calendar_ui: ui::CalendarUi,
    help: ui::HelpState,
    footer: ui::FooterState,
    share: ui::Share,
    settings: ui::Settings,
    sync: ui::SyncPanel,
    library: ui::Library,
    app_menu: ui::ApplicationMenu,
    panel: ui::SidebarState,
    inbox: ui::Inbox,
    outliner: ui::Outliner,
    font_color: [Tween; 3],
    page_ui: pages::PageUi,
    side_labels: [Tween; reference::SIDE_MAX_TABS],
    side_margins: [Tween; reference::SIDE_MAX_TABS],
    presentation: Option<usize>,
    action_index: Option<usize>,
    page_actions: ui::PageActions,
    action_scroll: ScrollHandle,
    outline: ui::Outline,
    tabs: Vec<Tab>,
    active: usize,
    popup: Option<Popup>,
    focus: FocusHandle,
    views: residency::Views,
    media: Entity<residency::Media>,
    fields: Vec<Entity<TextInput>>,
    pictures: ui::pictures::State,
    tables: table::Tables,
    editor_state: editor::Editor,
    links: ui::Links,
    hover: ui::hover::Hover,
    equation: ui::equations::Equation,
    find_query: Entity<TextInput>,
    replace_query: Entity<TextInput>,
    query: Entity<TextInput>,
    comment: Entity<TextInput>,
    discussion: discussion::Discussion,
    tab_scroll: ScrollHandle,
    scroll: ScrollHandle,
    list_scroll: ScrollHandle,
    slash: slash::Slash,
    mentions: ui::MentionMenu,
    date_menu: ui::DateMenu,
    results_scroll: ScrollHandle,
    dragging: Option<(ScrollHandle, f32, f32)>,
    selected: usize,
    search: search::Search,
    trash: trash::Trash,
    filter_input: Entity<TextInput>,
    action_query: Entity<TextInput>,
    toasts: ui::Toaster,
    error: Option<String>,
}

impl Nori {
    fn new(
        shared: Entity<Workspace>,
        file: PathBuf,
        initial: Option<Tab>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let workspace = shared.read(cx).clone();
        window.set_content_zoom(workspace.preferences.zoom.factor());
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let query = cx.new(|cx| {
            TextInput::new(
                String::new(),
                reference::SEARCH_HINT.replace("{spaceName}", &workspace.preferences.name),
                true,
                cx,
            )
        });
        cx.subscribe_in(&query, window, |this, _, event, w, cx| {
            if this.popup == Some(Popup::Shortcuts) {
                if matches!(event, Edit::Change) {
                    this.reset_key_results(cx)
                }
                return;
            }
            if this.popup == Some(Popup::Trash) {
                this.trash_input(event, w, cx);
                return;
            }
            if !matches!(this.popup, Some(Popup::Search | Popup::NewTab)) {
                return;
            }
            if this.search.menu.is_some() {
                this.filter_edit(event, w, cx);
                return;
            }
            let results = this.results(cx);
            match event {
                Edit::Submit => {
                    if let Some(&id) = results.get(this.selected) {
                        this.open_result(id, this.popup == Some(Popup::NewTab), w, cx);
                    }
                }
                Edit::Step(delta) => {
                    this.selected = this
                        .selected
                        .saturating_add_signed(*delta)
                        .min(results.len().saturating_sub(1))
                }
                Edit::Change => this.selected = 0,
                _ => {}
            }
            this.search.preview.set_offset(Point::default());
            this.results_scroll.scroll_to_item(this.selected + 1);
            cx.notify();
        })
        .detach();
        let filter_input =
            cx.new(|cx| TextInput::new(String::new(), reference::TOKEN_PAGES, true, cx));
        cx.subscribe_in(&filter_input, window, |s, _, event, w, cx| {
            s.filter_edit(event, w, cx)
        })
        .detach();
        let action_query = cx.new(|cx| {
            let mut filter = TextInput::new(String::new(), reference::ACTIONS_HINT, true, cx);
            filter.menu_filter = true;
            filter
        });
        cx.subscribe_in(&action_query, window, |s, _, e, w, cx| {
            if let Edit::Collapse(forward) = e {
                let key = if *forward { "right" } else { "left" };
                if !s.page_action_key(key, w, cx) {
                    s.block_menu_key(key, w, cx);
                }
                return;
            }
            s.action_input(e, w, cx)
        })
        .detach();
        let links = ui::Links::new(window, cx);
        let equation = ui::equations::Equation::new(window, cx);
        let find_query = cx.new(|cx| TextInput::menu_input(reference::FIND_HINT, cx));
        let replace_query = cx.new(|cx| TextInput::menu_input(reference::REPLACE_HINT, cx));
        for (replace, field) in [(false, &find_query), (true, &replace_query)] {
            cx.subscribe_in(field, window, move |s, _, event, w, cx| {
                match event {
                    Edit::Change if !replace => s.schedule_find(w, cx),
                    Edit::Step(delta) => s.next_match(*delta, cx),
                    Edit::Submit if replace => s.replace_matches(false, w, cx),
                    Edit::Submit => s.next_match(1, cx),
                    _ => {}
                }
                cx.notify()
            })
            .detach();
        }
        cx.observe_window_appearance(window, |_, _, cx| cx.notify())
            .detach();
        let primary = initial.is_none();
        let mut groups = if primary {
            workspace.groups.iter().map(Group::with_fresh_ui).collect()
        } else {
            Vec::new()
        };
        if groups.is_empty() {
            groups.push(Group::default())
        }
        let group = if primary {
            workspace.active_group.min(groups.len() - 1)
        } else {
            0
        };
        groups[group].tabs.clear();
        let (tabs, active) = if let Some(tab) = initial {
            (vec![tab], 0)
        } else {
            Tab::startup(&workspace)
        };
        let group_input = cx.new(|cx| TextInput::new(String::new(), "Tab Group", true, cx));
        cx.subscribe_in(&group_input, window, |this, _, event, w, cx| {
            if matches!(event, Edit::Submit) {
                this.commit_group(w, cx)
            }
        })
        .detach();
        cx.observe_in(&shared, window, |this, source, w, cx| {
            let next = source.read(cx);
            let changed = next.pages.get(this.id()) != Some(this.page());
            this.editor_state.history.retain(|id, _| {
                match (this.workspace.pages.get(*id), next.pages.get(*id)) {
                    (Some(a), Some(b)) => a.title == b.title && a.blocks == b.blocks,
                    _ => false,
                }
            });
            let threads_changed = this.workspace.threads != next.threads;
            let concurrent_post_change = threads_changed
                && this.popup == Some(Popup::Thread)
                && this
                    .discussion
                    .id
                    .is_some_and(|id| this.workspace.threads.get(&id) != next.threads.get(&id));
            let nav_changed = this.workspace.navigation != next.navigation;
            this.sync.pending_edits.track(&this.workspace, next);
            this.workspace = next.clone();
            this.sync_zoom(w);
            let newline = this.workspace.preferences.newline;
            if this.comment.read(cx).newline_on_enter != newline {
                this.comment
                    .update(cx, |field, _| field.newline_on_enter = newline);
            }
            if this.popup == Some(Popup::Trash) {
                this.sync_trash(w, cx);
            }
            if nav_changed
                && matches!(
                    this.popup,
                    Some(Popup::Sidebar(_) | Popup::PageList(_) | Popup::SectionMenu(_))
                )
            {
                this.popup = None;
                this.focus.focus(w, cx);
            }
            let previous = this.tabs[this.active].current();
            this.validate_tabs();
            if previous != this.tabs[this.active].current() {
                this.follow_page(w, cx);
            }
            if changed {
                this.popup = None;
                this.focus.focus(w, cx);
                this.rebuild(w, cx);
            } else if threads_changed {
                // A reply menu points at a post index. Invalidate it on a remote
                // deletion so a confirmation can never remove the following post.
                if concurrent_post_change {
                    this.discussion.prompt = discussion::Prompt::None;
                    if this.discussion.edit.is_some()
                        || this.discussion.id.is_some_and(|id| {
                            this.workspace.threads.get(&id).is_none_or(|t| !t.open())
                        })
                    {
                        this.popup = None;
                        this.focus.focus(w, cx);
                        this.discussion.edit = None;
                        this.toasts.post("Discussion changed in another window");
                    }
                }
                this.refresh_threads(cx);
            }
            cx.notify();
        })
        .detach();
        let panel = ui::SidebarState::new(&workspace, cx);
        let inbox = ui::Inbox::new(&workspace, cx);
        let comment = cx.new(|cx| {
            let mut field = TextInput::new(String::new(), "Add a comment...", true, cx);
            field.composer = true;
            field.newline_on_enter = workspace.preferences.newline;
            field
        });
        cx.subscribe_in(&comment, window, |this, _, event, w, cx| {
            if matches!(event, Edit::Submit) {
                this.add_comment(w, cx);
            } else if matches!(event, Edit::Change) && this.popup == Some(Popup::Thread) {
                cx.notify();
            }
        })
        .detach();
        let mut this = Self {
            workspace,
            file,
            shared,
            primary,
            groups,
            group,
            group_input,
            tabs,
            closed: Vec::new(),
            tab_drag: None,
            menu_anchor: Point::default(),
            menu_selection: None,
            search_motion: Default::default(),
            effects: Default::default(),
            header: Default::default(),
            panel,
            inbox,
            outliner: Default::default(),
            page_ui: pages::PageUi::new(window, cx),
            side_labels: std::array::from_fn(|_| Tween::ease_out()),
            side_margins: std::array::from_fn(|_| Tween::ease_out()),
            presentation: None,
            action_index: None,
            page_actions: Default::default(),
            action_scroll: ScrollHandle::new(),
            outline: Default::default(),
            font_color: Default::default(),
            active,
            list_scroll: ScrollHandle::new(),
            slash: Default::default(),
            hover: Default::default(),
            mentions: Default::default(),
            date_menu: ui::DateMenu::new(window, cx),
            results_scroll: ScrollHandle::new(),
            dragging: None,
            selected: 0,
            search: Default::default(),
            trash: Default::default(),
            filter_input,
            action_query,
            toasts: Default::default(),
            popup: None,
            popup_layers: Default::default(),
            dialog: Default::default(),
            calendar_ui: Default::default(),
            help: Default::default(),
            footer: Default::default(),
            share: ui::Share::new(cx),
            settings: ui::Settings::new(window, cx),
            sync: ui::SyncPanel::new(cx),
            library: ui::Library::new(window, cx),
            app_menu: Default::default(),
            focus,
            views: Default::default(),
            media: residency::Media::new(cx),
            fields: Vec::new(),
            pictures: Default::default(),
            tables: Default::default(),
            editor_state: Default::default(),
            links,
            equation,
            find_query,
            replace_query,
            query,
            comment,
            discussion: Default::default(),
            tab_scroll: ScrollHandle::new(),
            scroll: ScrollHandle::new(),
            error: None,
        };
        this.start_reminders(cx);
        this.start_updates(cx);
        this.validate_tabs();
        this.start_sync(window, cx);
        let id = this.id();
        this.sync.local_edits = this
            .workspace
            .notion
            .get(&id)
            .filter(|l| l.dirty(&this.workspace.pages[id]))
            .map(|_| id);
        this.rebuild(window, cx);
        this.restore_open_tabs(cx);
        this
    }

    fn id(&self) -> usize {
        self.tabs[self.active].id
    }
    fn page(&self) -> &Page {
        &self.workspace.pages[self.id()]
    }
    fn page_mut(&mut self) -> &mut Page {
        let id = self.id();
        &mut self.workspace.pages[id]
    }
    fn save(&mut self, cx: &mut Context<Self>) {
        let page = self.id();
        self.workspace.pages[page].normalize_with_defaults(Some(&self.workspace.callout_defaults));
        self.invalidate_external_changes(cx);
        self.sync.local_edits = self
            .workspace
            .notion
            .get(&page)
            .filter(|l| l.dirty(&self.workspace.pages[page]))
            .map(|_| page);
        self.record_change(cx);
        self.prune_views(cx);
        if self.primary {
            self.workspace.tabs = self.tabs.iter().map(|t| t.id).collect();
            self.workspace.active_tab = Some(self.active);
            self.workspace.library_tabs = self
                .tabs
                .iter()
                .enumerate()
                .filter_map(|(i, t)| Some((i, t.library?)))
                .collect();
            self.workspace.pinned = self.pin_count();
            self.workspace.groups = self.groups.iter().map(Group::with_fresh_ui).collect();
            self.workspace.active_group = self.group;
            self.workspace.sidebar_width = Some(self.panel.width);
            self.workspace.sidebar_expanded = self.panel.expanded;
        }
        self.shared.update(cx, |shared, cx| {
            self.sync.pending_edits.track(shared, &self.workspace);
            shared.clone_from(&self.workspace);
            cx.notify();
        });
        self.error = if let Some(writer) = cx.try_global::<persistence::Writer>() {
            writer.enqueue(&self.workspace)
        } else {
            self.workspace
                .write(&self.file)
                .err()
                .map(|e| format!("Could not save changes. {e}"))
        };
        cx.notify();
    }

    fn rebuild(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.build_editor(None, w, cx);
    }
    fn build_editor(
        &mut self,
        cached: Option<residency::View>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.views.current = Some(self.id());
        self.hover = Default::default();
        if matches!(self.popup, Some(Popup::DateMention | Popup::Mention(_))) {
            self.popup = None;
            self.date_menu.sub = None;
        }
        self.editor_state.multi = None;
        self.editor_state.pointer = None;
        self.editor_state.gutter_hover = None;
        self.editor_state.gutter_fades.clear();
        self.editor_state.code_hover = None;
        self.editor_state.code_fades.clear();
        self.editor_state.bar = Default::default();
        self.editor_state.link_field = None;
        self.equation.field = None;
        self.editor_state.callouts.clear();
        if let Some(view) = cached {
            self.tables = view.tables;
            self.fields = view.fields;
        } else {
            self.tables = table::Tables::new(self.page(), w, cx);
            let p = self.page();
            self.fields = std::iter::once(p.title.clone())
                .chain(p.blocks.iter().map(|b| b.text.clone()))
                .enumerate()
                .map(|(i, text)| {
                    let hint = if i == 0 {
                        "New page"
                    } else if p.blocks[i - 1].kind == Kind::Callout {
                        reference::CALLOUT_HINT
                    } else if p.blocks[i - 1].kind == Kind::Quote {
                        reference::QUOTE_HINT
                    } else if matches!(p.blocks[i - 1].kind, Kind::Todo(_)) {
                        reference::TODO_HINT
                    } else {
                        "Type '/' for commands"
                    };
                    let input = cx.new(|cx| {
                        let mut input = TextInput::new(text, hint, i == 0, cx);
                        if i > 0 {
                            input.marks = p.blocks[i - 1].marks.clone();
                            input.code = p.blocks[i - 1].code.clone();
                            if input.code.is_some() {
                                input.placeholder(" ")
                            }
                        }
                        input
                    });
                    cx.subscribe_in(&input, w, move |this, input, event, w, cx| {
                        if this.fields.get(i) == Some(input) {
                            this.edit(i, event, w, cx);
                        }
                    })
                    .detach();
                    input
                })
                .collect();
        }
        self.refresh_threads(cx);
        if self.editor_state.find.open {
            self.find_matches(cx);
        }
        cx.notify();
    }

    fn focus_field(&self, i: usize, at: usize, w: &mut Window, cx: &mut Context<Self>) {
        if self.page().locked {
            return;
        }
        let i = if i == 0 {
            0
        } else {
            self.page().content_index(i - 1) + 1
        };
        if i > 0 && self.page().hidden(i - 1) {
            return;
        }
        if i > 0
            && let Some(field) = self.tables.field(table::Coord {
                block: i - 1,
                ..Default::default()
            })
        {
            self.scroll.scroll_to_item(i + 1);
            field.update(cx, |f, cx| f.focus_at(at, w, cx));
            return;
        }
        if i > 0
            && self
                .page()
                .blocks
                .get(i - 1)
                .is_some_and(|b| !b.has_field())
        {
            self.focus.focus(w, cx);
            return;
        }
        if let Some(field) = self.fields.get(i) {
            self.scroll.scroll_to_item(i + 1);
            field.update(cx, |input, cx| input.focus_at(at, w, cx));
        }
    }
    fn edit(&mut self, i: usize, e: &Edit, w: &mut Window, cx: &mut Context<Self>) {
        match e {
            Edit::Selection => {
                self.command_selection(i, cx);
                self.clear_selection(cx);
                self.selection_changed(i, w, cx);
                return;
            }
            Edit::PointerStart(offset) => {
                self.editor_state.pointer = Some((i, *offset));
                return;
            }
            Edit::OpenThread(id) => {
                self.open_thread(*id, Some(i - 1), w, cx);
                return;
            }
            Edit::Mention(target, other, at) => {
                self.tables.rich = None;
                self.follow_mention(*target, *other, i, *at, w, cx);
                return;
            }
            Edit::Equation(start) => {
                self.open_equation(i, Some(*start), w, cx);
                return;
            }
            Edit::FollowLink(url) => {
                self.follow_link(url, w, cx);
                return;
            }
            Edit::Extend(dir) => {
                self.extend_selection(i, *dir, w, cx);
                return;
            }
            Edit::SelectBlocks => {
                self.select_blocks(i, w, cx);
                return;
            }
            Edit::SpanReplace(text, marks) => {
                self.replace_selection(text, marks.clone(), w, cx);
                return;
            }
            Edit::SpanClipboard(cut) => {
                self.selection_clipboard(*cut, w, cx);
                return;
            }
            Edit::Collapse(right) => {
                if let Some(m) = self.editor_state.multi {
                    let (a, b) = m.ordered();
                    let (i, offset) = if *right { b } else { a };
                    self.clear_selection(cx);
                    self.focus_field(i, offset, w, cx);
                }
                return;
            }
            _ => {}
        }
        self.editor_state.bar.hide();
        let was_slash = self.popup == Some(Popup::Slash(i));
        if was_slash && self.block_input(i, e, w, cx) {
            return;
        }
        let was_emoji = self.popup == Some(Popup::InlineEmoji(i));
        let was_mention = self.popup == Some(Popup::Mention(i));
        self.popup = None;
        if !matches!(e, Edit::Step(_) | Edit::Submit) {
            let field = self.fields[i].read(cx);
            let range = if matches!(e, Edit::Change) {
                field.previous_selection.clone()
            } else {
                field.selected_range.clone()
            };
            self.editor_state.previous = Some((i, range));
            self.editor_state.typed = matches!(e, Edit::Change) && !field.converted;
        }
        match e {
            Edit::JoinNext => {
                if let Some((row, pos)) = self.page_mut().join_next(i) {
                    self.rebuild(w, cx);
                    self.focus_field(row, pos, w, cx);
                }
            }
            Edit::Change => {
                let proposing = i > 0 && self.editor_state.suggesting && !was_slash;
                if proposing {
                    self.propose(i, None, w, cx);
                }
                let mut value = self.fields[i].read(cx).content.to_string();
                if i == 0 {
                    self.page_mut().title = value;
                } else {
                    if !proposing
                        && !was_slash
                        && !was_mention
                        && let Some((kind, start_index)) = self.page().shortcut(i - 1, &value)
                    {
                        let code =
                            (kind == Kind::Code).then(|| self.workspace.code_preferences.clone());
                        let style = if kind == Kind::Quote && self.workspace.large_quotes {
                            list::BlockStyle::Large
                        } else {
                            list::BlockStyle::Default
                        };
                        if self.page().blocks[i - 1].kind.is_frame() {
                            let child = Block {
                                kind,
                                style,
                                code: code.clone(),
                                start_index,
                                ..Default::default()
                            };
                            if let Some(next) = self.page_mut().nest_shortcut(i - 1, child) {
                                self.editor_state.typed = false;
                                self.page_mut().mark_edited();
                                self.rebuild(w, cx);
                                self.focus_field(next + 1, 0, w, cx);
                                self.save(cx);
                                return;
                            }
                        }
                        let row = &mut self.page_mut().blocks[i - 1];
                        row.code = code.clone();
                        row.kind = kind;
                        row.start_index = start_index;
                        row.style = style;
                        let level = row.level;
                        self.editor_state.typed = false;
                        value.clear();
                        if kind == Kind::Divider {
                            let row = &mut self.page_mut().blocks[i - 1];
                            row.text.clear();
                            row.marks = Default::default();
                            self.page_mut().blocks.insert(
                                i,
                                Block {
                                    level,
                                    ..Default::default()
                                },
                            );
                            self.page_mut().mark_edited();
                            self.rebuild(w, cx);
                            self.focus_field(i + 1, 0, w, cx);
                            self.save(cx);
                            return;
                        }
                        self.fields[i].update(cx, |input, cx| {
                            if let Some(options) = code {
                                input.code = Some(options);
                                input.placeholder(" ")
                            } else if kind == Kind::Quote {
                                input.placeholder(reference::QUOTE_HINT);
                            } else if matches!(kind, Kind::Todo(_)) {
                                input.placeholder(reference::TODO_HINT);
                            }
                            input.set(String::new(), w, cx)
                        });
                    }
                    self.scroll.scroll_to_item(i + 1);
                    if !proposing {
                        self.edit_command(i, &value, was_slash || was_emoji || was_mention, cx);
                    }
                    if self.popup == Some(Popup::Mention(i))
                        && self.mentions.mode == mention::Mode::Brackets
                        && self.slash.query.ends_with("]]")
                    {
                        self.mention_destinations(w, cx);
                    }
                    let marks = self.fields[i].read(cx).marks.clone();
                    let block = &mut self.page_mut().blocks[i - 1];
                    block.text = value;
                    block.marks = marks;
                    if self.page().hidden_title(i - 1) {
                        self.focus_field(i, 0, w, cx);
                    }
                }
                if self.editor_state.find.open {
                    self.find_matches(cx);
                }
            }
            Edit::PasteImage(bytes, selection) => {
                if i == 0 || self.page().locked {
                    return;
                }
                let Ok(picture) = notion::media::paste(&self.file, bytes) else {
                    self.toasts
                        .post("Could not paste this image. Try a smaller PNG or JPEG.");
                    cx.notify();
                    return;
                };
                let next = self
                    .page_mut()
                    .insert_picture(i - 1, selection.clone(), picture);
                self.rebuild(w, cx);
                self.focus_field(next + 1, 0, w, cx);
            }
            Edit::PasteLines(text, offset, marks) => {
                let next = self.page_mut().paste_lines(i - 1, text, marks) + 1;
                self.rebuild(w, cx);
                self.focus_field(next, *offset, w, cx);
            }
            Edit::Split(selection) => {
                let next = self.page_mut().split(i - 1, selection.clone()) + 1;
                self.rebuild(w, cx);
                self.focus_field(next, 0, w, cx);
            }
            Edit::Merge => {
                if let Some((row, pos)) = self.page_mut().merge(i) {
                    self.rebuild(w, cx);
                    self.focus_field(row, pos, w, cx);
                }
            }
            Edit::Step(dir) => {
                let mut row = i.saturating_add_signed(*dir);
                let hidden = self.page().hidden_rows();
                while row > 0
                    && self.page().blocks.get(row - 1).is_some_and(|b| {
                        (!b.has_field() && b.kind != Kind::Table)
                            || hidden[row - 1]
                            || self.page().hidden_title(row - 1)
                    })
                {
                    row = row.saturating_add_signed(*dir);
                }
                self.focus_field(row, if *dir < 0 { usize::MAX } else { 0 }, w, cx);
                cx.notify();
                return;
            }
            Edit::Submit => {
                self.focus_field(1, 0, w, cx);
                return;
            }
            _ => unreachable!(),
        }
        self.page_mut().mark_edited();
        self.save(cx);
    }

    fn results(&self, cx: &App) -> Vec<usize> {
        let q = self.query.read(cx).content.trim().to_lowercase();
        if let Some(key) = block::BlockId::parse(&q) {
            return self
                .workspace
                .locate(key)
                .map(|(page, _)| page)
                .into_iter()
                .collect();
        }
        if let Some(id) = q
            .strip_prefix("nori://local/page/")
            .and_then(|s| s.parse::<usize>().ok())
        {
            return self.workspace.live(id).then_some(id).into_iter().collect();
        }
        self.search.filters.results(&self.workspace, &q)
    }

    fn add_comment(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.popup == Some(Popup::Thread) {
            self.submit_thread(w, cx);
            return;
        }
        if self.popup != Some(Popup::Comments) {
            return;
        }
        let text = self.comment.read(cx).content.trim().to_string();
        if !text.is_empty() {
            self.page_mut().comments.push(text);
            self.comment
                .update(cx, |input, cx| input.set(String::new(), w, cx));
            self.save(cx);
        }
    }
    fn show(&mut self, popup: Popup, w: &mut Window, cx: &mut Context<Self>) {
        if popup == Popup::NewTab && !self.workspace.preferences.new_tab_search {
            let tab = Tab::default_page(&self.workspace);
            self.tabs.push(tab);
            self.active = self.tabs.len() - 1;
            self.activate(w, cx);
            return;
        }
        if popup != Popup::InboxFilter && !self.workspace.inbox.pinned {
            self.inbox.open = false;
        }
        self.clear_selection(cx);
        self.editor_state.bar.hide();
        self.editor_state.link_field = None;
        self.equation.field = None;
        if self.editor_state.find.open {
            self.close_find(w, cx);
        }
        self.popup = Some(popup);
        self.search.menu = None;
        self.selected = 0;
        self.results_scroll = ScrollHandle::new();
        if popup == Popup::Options || matches!(popup, Popup::Block(_)) {
            self.action_index = None;
            self.page_actions.reset();
            self.action_scroll = ScrollHandle::new();
            self.action_query.update(cx, |q, cx| {
                q.set(String::new(), w, cx);
                q.focus_at(0, w, cx)
            });
            cx.notify();
            return;
        }
        if popup == Popup::Comments {
            self.comment.update(cx, |q, cx| {
                q.placeholder("Add a comment...");
                q.set(String::new(), w, cx);
                q.focus_at(0, w, cx)
            });
        } else if matches!(popup, Popup::Search | Popup::NewTab) {
            self.search = search::Search::open(&self.workspace);
            self.effects.start_search(w);
            self.search_motion = Default::default();
            self.query.update(cx, |q, cx| {
                if popup == Popup::NewTab {
                    q.placeholder(reference::NEW_TAB_HINT);
                } else {
                    q.placeholder(
                        reference::SEARCH_HINT
                            .replace("{spaceName}", &self.workspace.preferences.name),
                    );
                }
                q.set(String::new(), w, cx);
                q.focus_at(0, w, cx)
            });
        } else {
            self.focus.focus(w, cx);
        }
        cx.notify();
    }
    fn activate(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.pictures = Default::default();
        self.editor_state.suggesting = false;
        self.editor_state.suggest_fade = Tween::ease_out();
        self.panel.dismiss();
        if !self.workspace.inbox.pinned {
            self.inbox.open = false;
        }
        self.popup_layers = Default::default();
        self.editor_state.halo = None;
        self.editor_state.clear_halo = None;
        self.header = Default::default();
        self.discussion = Default::default();
        self.popup = None;
        self.focus.focus(w, cx);
        self.editor_state.find = Default::default();
        self.find_query
            .update(cx, |q, cx| q.set(String::new(), w, cx));
        self.replace_query
            .update(cx, |q, cx| q.set(String::new(), w, cx));
        let (cached, restored) = self.switch_view(cx);
        self.outline = Default::default();
        self.tab_scroll.scroll_to_item(self.active);
        if self.library_view().is_none() {
            self.workspace.visit(self.id());
        }
        self.library.reset(w, cx);
        self.build_editor(cached, w, cx);
        self.save(cx);
        self.follow_cached_page(restored, w, cx);
    }
    fn open(&mut self, id: usize, new_tab: bool, w: &mut Window, cx: &mut Context<Self>) {
        if !self.workspace.live(id) {
            return;
        }
        if new_tab
            || self.tabs[self.active].pinned
                && self.tabs[self.active].current() != Location::Page(id)
        {
            self.active = self.tabs.len();
            self.tabs.push(Tab {
                id,
                ..Default::default()
            });
        } else {
            self.tabs[self.active].visit(id);
        }
        self.activate(w, cx);
    }
    fn trash_current(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let id = self.id();
        self.trash_page(id, cx);
        self.validate_tabs();
        self.activate(w, cx);
        self.toasts.post("Moved to Trash");
    }
    fn navigate(&mut self, forward: bool, w: &mut Window, cx: &mut Context<Self>) {
        if self.tabs[self.active].go(forward) {
            self.activate(w, cx);
        }
    }
    fn workspace_bot(cx: &App) -> Option<String> {
        cx.try_global::<spaces::Catalog>()
            .and_then(|c| c.current().bot.clone())
    }

    fn trash_page(&mut self, id: usize, cx: &App) {
        let count = self.workspace.pages.len();
        self.workspace.trash(id);
        if self.workspace.pages.len() > count
            && let Some(bot) = Self::workspace_bot(cx)
        {
            self.workspace.queue_destination(count, bot, None, false);
        }
    }

    fn create(&mut self, new_tab: bool, w: &mut Window, cx: &mut Context<Self>) {
        let id = self.workspace.pages.len();
        self.workspace.pages.push(Page {
            created: Some(crate::workspace::now()),
            blocks: vec![Block::default()].into(),
            ..Default::default()
        });
        if let Some(bot) = Self::workspace_bot(cx) {
            self.workspace.queue_page(id, bot);
        }
        self.open(id, new_tab, w, cx);
        self.focus_field(0, 0, w, cx);
    }
    fn keys(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        if self.picture_key(e, w, cx) {
            cx.stop_propagation();
            return;
        }
        let key = e.keystroke.key.as_str();
        let modifiers = e.keystroke.modifiers;
        if key == "x"
            && modifiers.control
            && modifiers.alt
            && modifiers.shift
            && self.popup.is_none()
            && self.library_view().is_none()
            && self.trash_preview().is_none()
            && self.equation.field.is_none()
            && self.editor_state.link_field.is_none()
        {
            self.toggle_suggest(cx);
            cx.stop_propagation();
            w.prevent_default();
            return;
        }
        if self.equation.field.is_some() {
            if key == "escape" {
                self.finish_equation(false, w, cx);
                cx.stop_propagation();
                w.prevent_default();
            }
            return;
        }
        if self.editor_state.link_field.is_some() {
            if self.link_key(e, w, cx) {
                cx.stop_propagation();
                w.prevent_default();
            }
            return;
        }
        if self.popup == Some(Popup::Backlinks) {
            self.backlinks_key(e, w, cx);
            return;
        }
        if self.popup == Some(Popup::Share) {
            if self.share_key(e, w, cx) {
                cx.stop_propagation();
                w.prevent_default();
            }
            return;
        }
        if matches!(self.popup, Some(Popup::Thread | Popup::Comments))
            && key == "enter"
            && e.keystroke.modifiers.control
            && self.comment.focus_handle(cx).is_focused(w)
        {
            self.add_comment(w, cx);
            cx.stop_propagation();
            w.prevent_default();
            return;
        }
        if self.popup == Some(Popup::Settings) {
            if self.settings_key(e, w, cx) {
                cx.stop_propagation();
                w.prevent_default()
            }
            return;
        }
        if let Some(Popup::TabHistory(forward)) = self.popup {
            self.history_key(forward, e, w, cx);
            cx.stop_propagation();
            w.prevent_default();
            return;
        }
        if self.date_menu_key(key, w, cx)
            || self.mention_key(key, w, cx)
            || self.dialog_key(e, w, cx)
            || self.calendar_key(e, w, cx)
            || self.footer_key(e, w, cx)
            || self.app_menu_key(e, w, cx)
            || self.help_key(e, w, cx)
            || self.inbox_key(e, w, cx)
            || self.trash_key(key, w, cx)
            || self.search_key(e, w, cx)
            || self.discussion_key(e, w, cx)
            || self.page_action_key(key, w, cx)
            || self.header_key(key, w, cx)
            || self.outliner_key(key, w, cx)
            || self.sidebar_key(key, w, cx)
        {
            cx.stop_propagation();
            w.prevent_default();
            return;
        }
        if self.popup == Some(Popup::Shortcuts)
            || (self.library_view().is_some()
                && self.popup.is_none()
                && self.library_keys(e, w, cx))
        {
            return;
        }
        // Keep navigation accelerators from replacing a live draft.
        if matches!(
            self.popup,
            Some(Popup::Thread | Popup::ThreadList | Popup::Trash)
        ) {
            return;
        }
        if self.library_view().is_none() && self.table_keys(e, w, cx) {
            cx.stop_propagation();
            w.prevent_default();
            cx.notify();
            return;
        }
        if self.popup.is_none()
            && key == "p"
            && e.keystroke.modifiers.control
            && e.keystroke.modifiers.alt
        {
            self.presentation = Some(0);
            cx.stop_propagation();
            w.prevent_default();
            cx.notify();
            return;
        }
        if self.page_keys(e, w, cx) {
            return;
        }
        let mods = e.keystroke.modifiers;
        if self.presentation.is_some() {
            self.presentation_key(key, w, cx);
            cx.stop_propagation();
            return;
        }
        if matches!(self.popup, None | Some(Popup::Slash(_)))
            && self.library_view().is_none()
            && self.editor_keys(key, mods, w, cx)
        {
            cx.stop_propagation();
            w.prevent_default();
            cx.notify();
            return;
        }
        if self.block_menu_key(key, w, cx) {
            cx.stop_propagation();
            w.prevent_default();
            return;
        }
        if let Some(Popup::Turn(i)) = self.popup
            && let Some(edit) = match key {
                "down" => Some(Edit::Step(1)),
                "up" => Some(Edit::Step(-1)),
                "enter" => Some(Edit::Submit),
                _ => None,
            }
            && self.block_input(i, &edit, w, cx)
        {
            cx.stop_propagation();
            return;
        }
        if self.tab_menu_keys(key, w, cx) {
            cx.stop_propagation();
            cx.notify();
            return;
        }
        match key {
            "escape" if matches!(self.popup, Some(Popup::Slash(_))) => {
                self.popup = None;
            }
            "escape" => {
                if self.popup.is_none() {
                    self.panel.dismiss();
                }
                self.popup = None;
                self.focus.focus(w, cx);
            }
            "d" if mods.control
                && self.popup.is_none()
                && !self.editor_state.find.open
                && self.editor_state.link_field.is_none() =>
            {
                self.duplicate(w, cx)
            }
            "l" if mods.control && self.library_view().is_none() => self.copy_local_link(cx),
            "j" if mods.control
                && !mods.shift
                && !mods.alt
                && matches!(self.popup, Some(Popup::Search | Popup::NewTab)) =>
            {
                self.selected = (self.selected + 1).min(self.results(cx).len().saturating_sub(1));
                self.search.preview.set_offset(Point::default());
                self.results_scroll.scroll_to_item(self.selected + 1);
            }
            "k" | "p"
                if mods.control && matches!(self.popup, Some(Popup::Search | Popup::NewTab)) =>
            {
                self.popup = None;
                self.focus.focus(w, cx);
            }
            "k" | "p" if mods.control => self.show(Popup::Search, w, cx),
            "n" if mods.control && mods.shift => {
                open_desktop(
                    self.shared.clone(),
                    self.file.clone(),
                    Some(Tab::default_page(&self.workspace)),
                    cx,
                )
                .detach_and_log_err(cx);
            }
            "n" if mods.control => self.create(false, w, cx),
            "t" if mods.control && mods.shift => self.reopen(w, cx),
            "t" if mods.control => self.show(Popup::NewTab, w, cx),
            "tab" if mods.control => {
                let n = self.tabs.len();
                self.select_tab(
                    (self.active + if mods.shift { n - 1 } else { 1 }) % n,
                    w,
                    cx,
                )
            }
            "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" if mods.control => {
                let i = if key == "9" {
                    self.tabs.len() - 1
                } else {
                    key.parse::<usize>().unwrap() - 1
                };
                self.select_tab(i, w, cx)
            }
            "r" if mods.control => self.activate(w, cx),
            "w" if mods.control => self.close_tab(self.active, w, cx),
            "\\" if mods.control => self.toggle_sidebar(w, cx),
            "left" | "right" if mods.alt => self.navigate(key == "right", w, cx),
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }
}

fn main() -> anyhow::Result<()> {
    let file = std::env::var_os("NORI_WORKSPACE")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            #[cfg(target_os = "macos")]
            let base = PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
                .join("Library/Application Support");
            #[cfg(target_os = "linux")]
            let base = std::env::var_os("XDG_DATA_HOME")
                .map(PathBuf::from)
                .filter(|path| path.is_absolute())
                .unwrap_or_else(|| {
                    std::env::home_dir()
                        .expect("No home directory")
                        .join(".local/share")
                });
            #[cfg(not(any(target_os = "macos", target_os = "linux")))]
            let base = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default());
            base.join("Nori").join("workspace.json")
        });
    let Some(instance) =
        background::Instance::acquire(&file, std::env::args_os().any(|a| a == "--search"))?
    else {
        return Ok(());
    };
    let mut catalog = spaces::Catalog::load(file)?;
    let file = catalog.file(catalog.active);
    anyhow::ensure!(
        catalog.active == 0 || file.try_exists()?,
        "Selected workspace file is missing"
    );
    let workspace = if !file.try_exists()?
        && std::env::var_os("NORI_WORKSPACE").is_some()
        && std::env::var_os("NORI_DEMO").as_deref() == Some(std::ffi::OsStr::new("1"))
    {
        Workspace::sample()
    } else {
        Workspace::read(&file)?
    };
    catalog.entries[catalog.active]
        .icon
        .clone_from(&workspace.preferences.icon);
    catalog.entries[catalog.active]
        .name
        .clone_from(&workspace.preferences.name);
    gpui_platform::application().run(move |cx: &mut App| {
        #[cfg(target_os = "linux")]
        cx.set_app_identity("app.nori.desktop", "Notion Phoenix");
        input::bind(cx);
        cx.set_global(catalog);
        cx.set_global(persistence::Writer::new(file.clone()));
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                drop(cx.remove_global::<persistence::Writer>());
                cx.quit()
            }
        })
        .detach();
        let shared = cx.new(|_| workspace);
        let window = open_desktop(shared, file, None, cx);
        cx.spawn(async move |cx| {
            let handle = window.await?;
            cx.update(|cx| background::start(instance, handle, cx));
            anyhow::Ok(())
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
    Ok(())
}

fn open_desktop(
    shared: Entity<Workspace>,
    file: PathBuf,
    initial: Option<Tab>,
    cx: &mut App,
) -> Task<anyhow::Result<WindowHandle<Nori>>> {
    let bounds = Bounds::centered(None, size(px(1240.), px(800.)), cx);
    let bounds = if initial.is_some() {
        WindowBounds::Windowed(bounds)
    } else {
        WindowBounds::Maximized(bounds)
    };
    cx.open_window(
        WindowOptions {
            window_bounds: Some(bounds),
            #[cfg(target_os = "linux")]
            app_id: Some("app.nori.desktop".into()),
            #[cfg(target_os = "linux")]
            window_decorations: Some(gpui::WindowDecorations::Server),
            window_min_size: Some(size(px(650.), px(450.))),
            titlebar: Some(TitlebarOptions {
                title: Some("Notion Phoenix".into()),
                appears_transparent: cfg!(target_os = "windows"),
                ..Default::default()
            }),
            ..Default::default()
        },
        move |w, cx| {
            if initial.is_none() {
                w.on_window_should_close(cx, |w, cx| !background::park(w, cx));
            }
            cx.new(|cx| Nori::new(shared, file, initial, w, cx))
        },
    )
}

#[cfg(test)]
mod tests {
    use super::{Location, Tab, ui::LibraryView};
    #[test]
    fn library_tab_survives_removed_page_and_invalid_neighbor() {
        let mut workspace = super::Workspace::sample();
        let live = workspace.start_page();
        workspace.tabs = vec![usize::MAX, usize::MAX, live];
        workspace.library_tabs.insert(1, LibraryView::Meetings);
        workspace.active_tab = Some(1);
        workspace.pinned = 2;
        let (tabs, active) = Tab::restore(&workspace);
        assert_eq!((tabs.len(), active), (2, 0));
        assert_eq!(tabs[0].library, Some(LibraryView::Meetings));
        assert!(tabs[0].pinned && workspace.live(tabs[0].id));
        assert_eq!(tabs[1].library, None);
        assert!(!tabs[1].pinned)
    }
    #[test]
    fn saved_history_can_mix_legacy_page_ids_and_library_routes() {
        let mut tab: Tab =
            serde_json::from_str(r#"{"id":2,"pinned":false,"back":[0,1],"forward":[]}"#).unwrap();
        tab.visit_location(Location::Library(LibraryView::Private));
        tab.visit(4);
        let mut restored: Tab =
            serde_json::from_str(&serde_json::to_string(&tab).unwrap()).unwrap();
        assert!(restored.go(false));
        assert!(restored.current() == Location::Library(LibraryView::Private));
        assert!(restored.go(false));
        assert!(restored.current() == Location::Page(2));
        assert!(restored.go(false));
        assert!(restored.current() == Location::Page(1));
        assert!(restored.go(true));
        assert!(restored.go(true));
        assert!(restored.current() == Location::Library(LibraryView::Private));
        restored.visit(3);
        assert!(!restored.go(true));
    }
    #[test]
    fn tab_history_branches() {
        let mut t = Tab::default();
        t.visit(1);
        t.visit(2);
        assert!(t.go(false));
        assert_eq!(t.id, 1);
        t.visit(3);
        assert!(!t.go(true));
        assert_eq!(t.id, 3);
        assert!(t.go(false));
        assert!(t.go(false));
        assert_eq!(t.id, 0);
    }
}
