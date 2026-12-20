use super::*;
use crate::reference::*;

#[derive(Clone, Default)]
pub(crate) struct TabUi {
    pub hovered: bool,
    pub bounds: ScrollHandle,
    pub close: Tween,
    pub width: Tween,
    pub offset: Tween,
}

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Group<U: Default = TabUi> {
    pub name: String,
    pub tabs: Vec<Tab<U>>,
    pub selected: usize,
}

// Keep window-only scroll handles and animations out of persisted workspaces.
impl<U: Default> Group<U> {
    pub fn with_fresh_ui<T: Default>(&self) -> Group<T> {
        Group {
            name: self.name.clone(),
            selected: self.selected,
            tabs: self
                .tabs
                .iter()
                .map(|tab| Tab {
                    id: tab.id,
                    pinned: tab.pinned,
                    library: tab.library,
                    back: tab.back.clone(),
                    forward: tab.forward.clone(),
                    ui: T::default(),
                })
                .collect(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Command {
    Link,
    Refresh,
    Duplicate,
    Pin,
    Move,
    To(usize),
    CreateGroup,
    NewWindow,
    Reopen,
    Close,
    Others,
    Left,
    Right,
    Switch(usize),
    Rename,
    DeleteGroup,
}

pub(crate) struct Item {
    pub label: String,
    pub action: Option<Command>,
    pub enabled: bool,
}
impl Item {
    fn new(label: &str, action: Command, enabled: bool) -> Self {
        Self {
            label: label.to_owned(),
            action: Some(action),
            enabled,
        }
    }
    fn line() -> Self {
        Self {
            label: String::new(),
            action: None,
            enabled: false,
        }
    }
}

fn move_tab(tabs: &mut Vec<Tab>, active: &mut usize, from: usize, to: usize) {
    let tab = tabs.remove(from);
    tabs.insert(to, tab);
    if *active == from {
        *active = to
    } else if from < *active && to >= *active {
        *active -= 1
    } else if from > *active && to <= *active {
        *active += 1
    }
}

fn toggle_pin(tabs: &mut Vec<Tab>, active: &mut usize, index: usize) {
    let boundary = tabs.partition_point(|t| t.pinned);
    let target = if tabs[index].pinned {
        boundary - 1
    } else {
        boundary
    };
    tabs[index].pinned = !tabs[index].pinned;
    move_tab(tabs, active, index, target)
}

fn closing(tabs: &[Tab], index: usize, command: Command) -> Vec<usize> {
    tabs.iter()
        .enumerate()
        .filter_map(|(i, t)| {
            let close = match command {
                Command::Close => i == index,
                Command::Others => !t.pinned && i != index,
                Command::Left => !t.pinned && i < index,
                Command::Right => !t.pinned && i > index,
                _ => false,
            };
            close.then_some(i)
        })
        .collect()
}

pub(crate) struct ClosedTabs {
    group: usize,
    active: usize,
    tabs: Vec<(usize, Tab)>,
}

impl ClosedTabs {
    fn restore(self, tabs: &mut Vec<Tab>, active: &mut usize) {
        for (original_index, tab) in self.tabs {
            let inserted = insert_tab(tabs, tab, original_index);
            if original_index == self.active {
                *active = inserted;
            } else if inserted <= *active && tabs.len() > 1 {
                *active += 1;
            }
        }
    }
}

fn remove_tabs(tabs: &mut Vec<Tab>, active: &mut usize, indices: &[usize]) -> Vec<(usize, Tab)> {
    let mut closed = vec![];
    for &i in indices.iter().rev() {
        let mut tab = tabs.remove(i);
        tab.ui = TabUi::default();
        closed.push((i, tab));
        if i < *active || *active >= tabs.len() {
            *active = active.saturating_sub(1)
        }
    }
    closed.reverse();
    closed
}

fn insert_tab(tabs: &mut Vec<Tab>, tab: Tab, at: usize) -> usize {
    let boundary = tabs.partition_point(|t| t.pinned);
    let index = if tab.pinned {
        at.min(boundary)
    } else {
        at.clamp(boundary, tabs.len())
    };
    tabs.insert(index, tab);
    index
}

impl Nori {
    pub(crate) fn history_entries(&self, forward: bool) -> impl Iterator<Item = Location> + '_ {
        let tab = &self.tabs[self.active];
        let stack = if forward { &tab.forward } else { &tab.back };
        stack
            .iter()
            .rev()
            .copied()
            .take(crate::reference::TAB_HISTORY_LIMIT as usize)
    }

    pub(crate) fn show_history(&mut self, forward: bool, w: &mut Window, cx: &mut Context<Self>) {
        if self.history_entries(forward).next().is_none() {
            return;
        }
        self.menu_selection = None;
        self.show(Popup::TabHistory(forward), w, cx);
    }

    pub(crate) fn follow_history(
        &mut self,
        forward: bool,
        index: usize,
        background: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(location) = self.history_entries(forward).nth(index) else {
            return;
        };
        if background {
            let mut tab = Tab {
                id: self.id(),
                ..Default::default()
            };
            tab.set_location(location);
            insert_tab(&mut self.tabs, tab, self.active + 1);
            self.popup = None;
            self.save(cx);
        } else {
            for _ in 0..=index {
                self.tabs[self.active].go(forward);
            }
            self.activate(w, cx);
        }
    }

    pub(crate) fn history_key(
        &mut self,
        forward: bool,
        e: &KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let n = self.history_entries(forward).count();
        let key = e.keystroke.key.as_str();
        if n == 0 || key == "escape" {
            self.popup = None;
        } else if key == "up" || key == "down" {
            let index = if key == "up" {
                (self.menu_selection.unwrap_or(0) + n - 1) % n
            } else {
                self.menu_selection.map_or(0, |j| (j + 1) % n)
            };
            self.menu_selection = Some(index);
            self.results_scroll.scroll_to_item(index);
        } else if key == "enter"
            && let Some(index) = self.menu_selection
        {
            self.follow_history(forward, index, e.keystroke.modifiers.control, w, cx);
        }
        cx.notify();
    }
    pub(crate) fn validate_tabs(&mut self) {
        let valid = |id: usize| self.workspace.pages.get(id).is_some_and(|p| !p.trashed);
        let clean = |tab: &mut Tab| {
            let keep = |location: &Location| match *location {
                Location::Page(id) => valid(id),
                Location::Library(_) => true,
            };
            tab.back.retain(keep);
            tab.forward.retain(keep);
            if !valid(tab.id) {
                tab.id = self.workspace.start_page()
            }
        };
        self.tabs.iter_mut().for_each(clean);
        for group in &mut self.groups {
            group.tabs.iter_mut().for_each(clean);
        }
        for batch in &mut self.closed {
            batch
                .tabs
                .retain(|(_, t)| t.library.is_some() || valid(t.id));
            for (_, t) in &mut batch.tabs {
                clean(t)
            }
        }
        self.closed.retain(|batch| !batch.tabs.is_empty());
    }
    pub(crate) fn select_tab(&mut self, i: usize, w: &mut Window, cx: &mut Context<Self>) {
        if i < self.tabs.len() && self.active != i {
            self.active = i;
            self.activate(w, cx);
        }
    }
    pub(crate) fn pin_count(&self) -> usize {
        self.tabs.partition_point(|t| t.pinned)
    }
    pub(crate) fn drop_tab(&mut self, cx: &mut Context<Self>) {
        if let Some((from, edge)) = self.tab_drag.take()
            && from < self.tabs.len()
        {
            let to = edge.saturating_sub(usize::from(edge > from));
            let boundary = self.pin_count();
            let to = if self.tabs[from].pinned {
                to.min(boundary - 1)
            } else {
                to.clamp(boundary, self.tabs.len() - 1)
            };
            if to != from {
                move_tab(&mut self.tabs, &mut self.active, from, to);
                self.save(cx);
            }
            cx.notify()
        }
    }
    pub(crate) fn close_tab(&mut self, i: usize, w: &mut Window, cx: &mut Context<Self>) {
        self.run_tab_command(i, Command::Close, w, cx)
    }
    pub(crate) fn reopen(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(batch) = self.closed.pop() {
            if batch.group != self.group {
                let target = batch.group;
                let group = &mut self.groups[target];
                batch.restore(&mut group.tabs, &mut group.selected);
                self.switch_group(target, w, cx);
                return;
            }
            batch.restore(&mut self.tabs, &mut self.active);
            self.activate(w, cx);
        }
    }
    fn switch_group(&mut self, to: usize, w: &mut Window, cx: &mut Context<Self>) {
        self.groups[self.group].tabs = std::mem::take(&mut self.tabs);
        for t in &mut self.groups[self.group].tabs {
            t.ui = TabUi::default()
        }
        self.groups[self.group].selected = self.active;
        self.group = to;
        self.tabs = std::mem::take(&mut self.groups[to].tabs);
        if self.tabs.is_empty() {
            self.tabs.push(Tab::default_page(&self.workspace));
        }
        self.active = self.groups[to].selected.min(self.tabs.len() - 1);
        self.activate(w, cx);
    }
    fn move_to_group(&mut self, i: usize, to: usize, w: &mut Window, cx: &mut Context<Self>) {
        let is_active = i == self.active;
        let tab = remove_tabs(&mut self.tabs, &mut self.active, &[i])
            .pop()
            .unwrap()
            .1;
        let group = &mut self.groups[to];
        let target = insert_tab(&mut group.tabs, tab, usize::MAX);
        if is_active {
            group.selected = target;
            self.switch_group(to, w, cx)
        } else {
            if target <= group.selected {
                group.selected += 1
            }
            self.save(cx)
        }
    }
    pub(crate) fn commit_group(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(Popup::NameGroup(tab)) = self.popup else {
            return;
        };
        let name = self.group_input.read(cx).content.trim().to_owned();
        if name.is_empty() {
            return;
        }
        self.popup = None;
        self.focus.focus(w, cx);
        if let Some(index) = tab {
            self.groups.push(Group {
                name,
                ..Default::default()
            });
            self.move_to_group(index, self.groups.len() - 1, w, cx);
        } else if self.group != 0 {
            self.groups[self.group].name = name;
            self.save(cx)
        }
    }
    pub(crate) fn tab_commands(&self, i: usize) -> Vec<Item> {
        use Command::*;
        let item = Item::new;
        let mut rows = Vec::new();
        let many = self.tabs.len() > 1;
        let grouped = self.group != 0;
        if self.popup == Some(Popup::Groups) {
            for (j, g) in self.groups.iter().enumerate() {
                rows.push(item(
                    if j == 0 { "This window" } else { &g.name },
                    Switch(j),
                    true,
                ));
            }
            if grouped {
                rows.extend([
                    Item::line(),
                    item("Rename tab group", Rename, true),
                    item("Delete tab group", DeleteGroup, true),
                ]);
            }
            return rows;
        }
        if self.popup == Some(Popup::MoveTab(i)) {
            for (j, g) in self
                .groups
                .iter()
                .enumerate()
                .skip(1)
                .filter(|(j, _)| *j != self.group)
            {
                rows.push(item(&g.name, To(j), true));
            }
            rows.extend([
                Item::line(),
                item(MOVE_TO_NEW_TAB_GROUP, CreateGroup, true),
                item(MOVE_TO_SUBMENU_NEW_WINDOW, NewWindow, many),
            ]);
            return rows;
        }
        let pinned = self.tabs[i].pinned;
        let k = self.pin_count();
        let unpinned = k < self.tabs.len();
        rows.extend([
            item(COPY_LINK, Link, self.tabs[i].library.is_none()),
            item(REFRESH_TAB, Refresh, true),
            Item::line(),
            item(DUPLICATE_TAB, Duplicate, true),
            item(if pinned { UNPIN_TAB } else { PIN_TAB }, Pin, true),
        ]);
        if grouped {
            rows.push(item(UNGROUP_TAB, To(0), true))
        }
        if self.groups.len() > 1 + usize::from(grouped) {
            rows.push(item(MOVE_TO, Move, true))
        } else {
            rows.extend([
                item(ADD_TAB_TO_NEW_TAB_GROUP, CreateGroup, true),
                item(MOVE_TO_NEW_WINDOW, NewWindow, many),
            ])
        }
        rows.extend([
            item(REOPEN_CLOSED_TAB, Reopen, !self.closed.is_empty()),
            Item::line(),
            item(CLOSE_TAB, Close, true),
            item(
                CLOSE_OTHER_TABS,
                Others,
                many && unpinned && !(i == k && k == self.tabs.len() - 1),
            ),
            item(
                CLOSE_TABS_TO_LEFT,
                Left,
                many && unpinned && !pinned && i != k,
            ),
            item(
                CLOSE_TABS_TO_RIGHT,
                Right,
                many && unpinned && i != self.tabs.len() - 1,
            ),
        ]);
        rows
    }
    pub(crate) fn tab_menu_keys(
        &mut self,
        key: &str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let i = match self.popup {
            Some(Popup::TabMenu(i) | Popup::MoveTab(i)) => i,
            Some(Popup::Groups) => self.active,
            _ => return false,
        };
        if i >= self.tabs.len() {
            self.popup = None;
            return true;
        }
        let rows = self.tab_commands(i);
        match key {
            "up" | "down" => {
                let n = rows.len();
                let mut at = self
                    .menu_selection
                    .unwrap_or(if key == "up" { 0 } else { n - 1 });
                for _ in 0..n {
                    at = (at + if key == "up" { n - 1 } else { 1 }) % n;
                    if rows[at].enabled {
                        self.menu_selection = Some(at);
                        break;
                    }
                }
            }
            "enter" | "right" => {
                if let Some(row) = self.menu_selection.and_then(|j| rows.get(j))
                    && row.enabled
                    && let Some(action) = row.action
                    && (key == "enter" || action == Command::Move)
                {
                    self.run_tab_command(i, action, w, cx)
                }
            }
            "escape" | "left" if matches!(self.popup, Some(Popup::MoveTab(_))) => {
                self.popup = Some(Popup::TabMenu(i));
                self.menu_selection = None;
            }
            _ => {
                self.popup = None;
                return key == "escape";
            }
        }
        true
    }
    pub(crate) fn run_tab_command(
        &mut self,
        i: usize,
        cmd: Command,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use Command::*;
        self.popup = None;
        self.menu_selection = None;
        self.tab_drag = None;
        cx.notify();
        if i >= self.tabs.len() {
            return;
        }
        match cmd {
            Link => {
                crate::clipboard::write(
                    cx,
                    ClipboardItem::new_string(format!("nori://local/page/{}", self.tabs[i].id)),
                );
            }
            Refresh => {
                if self.active == i {
                    self.activate(w, cx)
                }
            }
            Duplicate => {
                let t = &self.tabs[i];
                let new = Tab {
                    id: t.id,
                    library: t.library,
                    pinned: t.pinned,
                    ..Default::default()
                };
                self.tabs.insert(i + 1, new);
                self.active = i + 1;
                self.activate(w, cx)
            }
            Pin => {
                toggle_pin(&mut self.tabs, &mut self.active, i);
                self.tab_scroll.scroll_to_item(self.active);
                self.save(cx)
            }
            Reopen => self.reopen(w, cx),
            Close | Others | Left | Right => {
                let ids = closing(&self.tabs, i, cmd);
                if ids.is_empty() {
                    return;
                }
                if ids.len() == self.tabs.len() && self.groups.len() == 1 {
                    if !self.primary || !crate::background::park(w, cx) {
                        w.remove_window();
                    }
                    return;
                }
                let changed = ids.contains(&self.active);
                self.closed.push(ClosedTabs {
                    group: self.group,
                    active: self.active,
                    tabs: remove_tabs(&mut self.tabs, &mut self.active, &ids),
                });
                if self.tabs.is_empty() {
                    let target = self
                        .groups
                        .iter()
                        .position(|g| !g.tabs.is_empty())
                        .unwrap_or(0);
                    self.switch_group(target, w, cx)
                } else if changed {
                    self.activate(w, cx)
                } else {
                    self.save(cx)
                }
            }
            Move => self.show(Popup::MoveTab(i), w, cx),
            To(to) => self.move_to_group(i, to, w, cx),
            Switch(to) => self.switch_group(to, w, cx),
            CreateGroup | Rename => {
                let rename = cmd == Rename;
                self.show(Popup::NameGroup((!rename).then_some(i)), w, cx);
                let title = if rename {
                    self.groups[self.group].name.clone()
                } else {
                    String::new()
                };
                self.group_input.update(cx, |q, cx| {
                    q.set(title, w, cx);
                    q.focus_at(usize::MAX, w, cx)
                });
            }
            DeleteGroup if self.group != 0 => {
                let old = self.group;
                let mut target = 0;
                for (j, tab) in std::mem::take(&mut self.tabs).into_iter().enumerate() {
                    let idx = insert_tab(&mut self.groups[0].tabs, tab, usize::MAX);
                    if j == self.active {
                        target = idx
                    }
                }
                self.groups[0].selected = target;
                self.groups.remove(old);
                for batch in &mut self.closed {
                    if batch.group == old {
                        batch.group = 0
                    } else if batch.group > old {
                        batch.group -= 1
                    }
                }
                self.group = 0;
                self.tabs = std::mem::take(&mut self.groups[0].tabs);
                self.active = target;
                self.activate(w, cx)
            }
            NewWindow if self.tabs.len() > 1 => {
                let mut tab = self.tabs[i].clone();
                tab.ui = TabUi::default();
                let opening = open_desktop(
                    self.shared.clone(),
                    self.file.clone(),
                    Some(tab.clone()),
                    cx,
                );
                cx.spawn_in(w, async move |this, cx| {
                    if let Err(err) = opening.await {
                        let _ = cx.update(|w, cx| {
                            this.update(cx, |s, cx| {
                                s.active = insert_tab(&mut s.tabs, tab, i);
                                s.activate(w, cx);
                                s.error = Some(err.to_string());
                            })
                        });
                    }
                })
                .detach();
                remove_tabs(&mut self.tabs, &mut self.active, &[i]);
                self.activate(w, cx)
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Command, Tab, closing, move_tab, remove_tabs, toggle_pin};
    fn example() -> Vec<Tab> {
        (0..5)
            .map(|id| Tab {
                id,
                pinned: id < 2,
                ..Default::default()
            })
            .collect()
    }
    #[test]
    fn batch_close_skips_pins_and_can_restore() {
        let mut tabs = example();
        assert_eq!(closing(&tabs, 3, Command::Left), [2]);
        assert_eq!(closing(&tabs, 0, Command::Right), [2, 3, 4]);
        let ids = closing(&tabs, 3, Command::Others);
        assert_eq!(ids, [2, 4]);
        let mut active = 3;
        let closed = remove_tabs(&mut tabs, &mut active, &ids);
        assert_eq!(tabs[active].id, 3);
        super::ClosedTabs {
            group: 0,
            active: 3,
            tabs: closed,
        }
        .restore(&mut tabs, &mut active);
        assert_eq!(active, 3);
        assert!(tabs.iter().map(|t| t.id).eq(0..5));
    }
    #[test]
    fn reopening_restores_an_active_tab_from_the_middle_of_a_batch() {
        let mut tabs = example();
        let mut active = 3;
        let closed = remove_tabs(&mut tabs, &mut active, &[2, 3, 4]);
        super::ClosedTabs {
            group: 0,
            active: 3,
            tabs: closed,
        }
        .restore(&mut tabs, &mut active);
        assert_eq!(active, 3);
    }
    #[test]
    fn pin_and_reorder_preserve_selection() {
        let mut tabs = example();
        let mut active = 3;
        toggle_pin(&mut tabs, &mut active, 4);
        assert_eq!(tabs[2].id, 4);
        assert_eq!(tabs[active].id, 3);
        toggle_pin(&mut tabs, &mut active, 0);
        assert_eq!(tabs[2].id, 0);
        assert_eq!(tabs.partition_point(|t| t.pinned), 2);
        move_tab(&mut tabs, &mut active, 4, 2);
        assert_eq!(tabs[active].id, 3);
    }
}
