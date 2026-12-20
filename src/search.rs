//! Page search and filter state. Unknown timestamps on older workspaces stay
//! unknown. Calendar ranges are inclusive in the local Windows time zone.
use super::*;
use crate::reference::*;
use jiff::{Timestamp, ToSpan, Zoned, civil::Date, tz::TimeZone};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Menu {
    Title,
    Person,
    Page,
    Add,
    Date,
    Sort,
    Settings,
    DateField,
    Team,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Pill {
    Title,
    Person,
    Page,
}
impl Pill {
    pub fn menu(self) -> Menu {
        match self {
            Self::Title => Menu::Title,
            Self::Person => Menu::Person,
            Self::Page => Menu::Page,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(from = "[Pill;3]")]
pub struct Order(pub [Pill; 3]);
impl Default for Order {
    fn default() -> Self {
        Self([Pill::Title, Pill::Person, Pill::Page])
    }
}
impl From<[Pill; 3]> for Order {
    fn from(items: [Pill; 3]) -> Self {
        if Self::default().0.iter().all(|p| items.contains(p)) {
            Self(items)
        } else {
            Self::default()
        }
    }
}
impl Order {
    pub fn move_to(&mut self, from: Pill, to: Pill) {
        let Some(a) = self.0.iter().position(|&p| p == from) else {
            return;
        };
        let Some(b) = self.0.iter().position(|&p| p == to) else {
            return;
        };
        if a < b {
            self.0[a..=b].rotate_left(1)
        } else {
            self.0[b..=a].rotate_right(1)
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sort {
    #[default]
    Best,
    EditedDesc,
    EditedAsc,
    CreatedDesc,
    CreatedAsc,
}
impl Sort {
    pub const ALL: [Self; 5] = [
        Self::Best,
        Self::EditedDesc,
        Self::EditedAsc,
        Self::CreatedDesc,
        Self::CreatedAsc,
    ];
    pub fn label(self) -> &'static str {
        SORT_OPTIONS[self as usize]
    }
}
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DateField {
    Created,
    #[default]
    Edited,
}
impl DateField {
    pub fn time(self, page: &Page) -> Option<u64> {
        match self {
            Self::Created => page.created,
            Self::Edited => page.edited.or(page.created),
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Range {
    pub start: Date,
    pub end: Date,
}
impl Range {
    pub fn quick(index: usize, today: Date) -> Self {
        let start = match index {
            1 => today - 1.week(),
            // The client calls minus({months:1}) for its "Last 30 days" label.
            2 => today - 1.month(),
            _ => today,
        };
        Self { start, end: today }
    }
    pub fn label(self) -> String {
        let fmt = |d: Date| d.strftime("%b %-d, %Y").to_string();
        if self.start == self.end {
            fmt(self.start)
        } else {
            format!("{} → {}", fmt(self.start), fmt(self.end))
        }
    }
    fn includes(self, t: Option<u64>, zone: &TimeZone) -> bool {
        t.and_then(|t| i64::try_from(t).ok())
            .and_then(|t| Timestamp::from_second(t).ok())
            .is_some_and(|t| (self.start..=self.end).contains(&t.to_zoned(zone.clone()).date()))
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Filters {
    pub title: bool,
    pub me: bool,
    pub parents: Vec<usize>,
    pub sort: Sort,
    pub field: DateField,
    pub range: Option<Range>,
}
impl Filters {
    pub fn applied(&self) -> bool {
        self.title || self.me || !self.parents.is_empty() || self.range.is_some()
    }
    pub fn recent(&self, q: &str) -> bool {
        q.trim().is_empty() && !self.applied()
    }
    pub fn results(&self, w: &Workspace, q: &str) -> Vec<usize> {
        if self.recent(q) {
            return w.recent.clone();
        }
        let q = q.trim().to_lowercase();
        let mut ids = w.search(&q);
        // The local workspace has one author. "You" includes all local pages.
        let roots = if self.parents.is_empty() {
            None
        } else {
            let mut descendants = std::collections::HashSet::new();
            let mut pending = self.parents.clone();
            while let Some(parent) = pending.pop() {
                if w.live(parent) {
                    for child in w.pages[parent].children() {
                        if descendants.insert(child) {
                            pending.push(child)
                        }
                    }
                }
            }
            Some(descendants)
        };
        let range = self.range.map(|r| (r, TimeZone::system()));
        ids.retain(|&id| {
            let page = &w.pages[id];
            (!self.title || page.name().to_lowercase().contains(&q))
                && roots.as_ref().is_none_or(|set| set.contains(&id))
                && range
                    .as_ref()
                    .is_none_or(|(r, z)| r.includes(self.field.time(page), z))
        });
        if self.sort == Sort::Best {
            // Local relevance. Keep recency within each group.
            ids.sort_by_cached_key(|&id| {
                let name = w.pages[id].name().to_lowercase();
                if name == q {
                    0
                } else if name.starts_with(&q) {
                    1
                } else if name.contains(&q) {
                    2
                } else {
                    3
                }
            });
        } else {
            let created = matches!(self.sort, Sort::CreatedAsc | Sort::CreatedDesc);
            let descending = matches!(self.sort, Sort::EditedDesc | Sort::CreatedDesc);
            ids.sort_by_key(|&id| {
                let p = &w.pages[id];
                let time = if created {
                    p.created
                } else {
                    p.edited.or(p.created)
                };
                let n = time.unwrap_or_default();
                (time.is_none(), if descending { u64::MAX - n } else { n })
            });
        }
        ids
    }
}

#[derive(Default)]
pub struct Search {
    pub filters: Filters,
    pub menu: Option<Menu>,
    pub date_chip: bool,
    pub month: Option<Date>,
    pub start: Option<Date>,
    pub hover: Option<Date>,
    pub cursor: usize,
    pub anchors: [ScrollHandle; 9],
    pub popup: ScrollHandle,
    pub items: ScrollHandle,
    pub strip: ScrollHandle,
    pub preview: ScrollHandle,
    pub preview_copy: ScrollHandle,
    pub preview_open: ScrollHandle,
    pub preview_title: ScrollHandle,
    pub preview_icon: ScrollHandle,
    pub switch: (Tween, Tween),
    pub field_menu: bool,
    pub field_cursor: usize,
    pub calendar: ScrollHandle,
}
impl Search {
    pub fn open(w: &Workspace) -> Self {
        let mut filters = w.saved_search.clone().unwrap_or_default();
        filters.parents.retain(|&id| w.live(id));
        Self {
            date_chip: filters.range.is_some(),
            filters,
            switch: (Tween::default(), Tween::ease_out()),
            ..Self::default()
        }
    }
    pub fn anchor(&self, menu: Menu) -> &ScrollHandle {
        &self.anchors[menu as usize]
    }
    pub fn date(&mut self, d: Date) {
        self.hover = None;
        if let Some(start) = self.start {
            if d >= start {
                self.filters.range = Some(Range { start, end: d });
                self.start = None;
            }
        } else {
            self.start = Some(d)
        }
    }
    pub fn month(&self) -> Date {
        self.month
            .or_else(|| self.filters.range.map(|r| r.start))
            .unwrap_or_else(|| Zoned::now().date())
            .first_of_month()
    }
}
impl Nori {
    pub(crate) fn filter_changed(&mut self, cx: &mut Context<Self>) {
        self.selected = 0;
        self.results_scroll.set_offset(Point::default());
        self.search.preview.set_offset(Point::default());
        if self.popup == Some(Popup::Trash) {
            self.trash.reset_list();
        } else if self.workspace.saved_search.is_some() {
            self.workspace.saved_search = Some(self.search.filters.clone());
            self.save(cx);
        }
        cx.notify();
    }
    pub(crate) fn close_filter(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.search.menu = None;
        self.search.field_menu = false;
        self.search.start = None;
        self.search.hover = None;
        self.query.read(cx).focus_handle(cx).focus(w, cx);
        cx.notify();
    }
    pub(crate) fn open_filter(&mut self, menu: Menu, w: &mut Window, cx: &mut Context<Self>) {
        if self.search.menu == Some(menu) {
            self.close_filter(w, cx);
            return;
        }
        self.close_filter(w, cx);
        if menu == Menu::Title {
            self.search.filters.title = !self.search.filters.title;
            self.filter_changed(cx);
            return;
        }
        self.popup_layers[1] = Default::default();
        self.search.menu = Some(menu);
        self.search.items = ScrollHandle::new();
        self.search.popup = ScrollHandle::new();
        self.search.cursor = if menu == Menu::Sort {
            self.search.filters.sort as usize
        } else {
            0
        };
        if menu == Menu::Date {
            self.search.month = None;
            self.search.date_chip = true;
            // The chip is rendered on this frame. Anchor on its measured bounds next frame.
            let weak = cx.weak_entity();
            w.on_next_frame(move |_, cx| {
                let _ = weak.update(cx, |_, cx| cx.notify());
            });
        }
        if matches!(menu, Menu::Page | Menu::Person | Menu::Team) {
            self.filter_input.update(cx, |q, cx| {
                q.placeholder(match menu {
                    Menu::Page => TOKEN_PAGES,
                    Menu::Team => TRASH_TEAM_HINT,
                    _ => TOKEN_PEOPLE,
                });
                q.set(String::new(), w, cx);
                q.focus_at(0, w, cx)
            });
        }
        cx.notify();
    }
    pub(crate) fn filter_candidates(&self, cx: &App) -> Vec<usize> {
        let q = self.filter_input.read(cx).content.trim().to_lowercase();
        if self.search.menu == Some(Menu::Team) {
            return vec![];
        }
        if self.search.menu == Some(Menu::Person) {
            return if "you".contains(&q) && !self.search.filters.me {
                vec![0]
            } else {
                vec![]
            };
        }
        self.workspace
            .search(&q)
            .into_iter()
            .filter(|&id| {
                self.workspace.pages[id].name().to_lowercase().contains(&q)
                    && !self.search.filters.parents.contains(&id)
            })
            .collect()
    }
    pub(crate) fn select_filter(&mut self, index: usize, w: &mut Window, cx: &mut Context<Self>) {
        let state = &mut self.search;
        if state.field_menu {
            state.filters.field = if index == 0 {
                DateField::Created
            } else {
                DateField::Edited
            };
            state.field_menu = false;
            self.filter_changed(cx);
            return;
        }
        match state.menu {
            Some(Menu::Page | Menu::Person) => {
                let Some(&id) = self.filter_candidates(cx).get(index) else {
                    return;
                };
                if self.search.menu == Some(Menu::Person) {
                    self.search.filters.me = true
                } else {
                    self.search.filters.parents.push(id)
                }
                self.filter_input.update(cx, |q, cx| {
                    q.set(String::new(), w, cx);
                    q.focus_at(0, w, cx)
                });
                self.search.cursor = 0;
                self.search.items.set_offset(Point::default());
                self.filter_changed(cx);
                return;
            }
            Some(Menu::Add) => {
                self.open_filter(Menu::Date, w, cx);
                return;
            }
            Some(Menu::Sort) => {
                if let Some(&sort) = Sort::ALL.get(index) {
                    state.filters.sort = sort
                }
            }
            Some(Menu::Date) if index < DATE_QUICK.len() => {
                state.filters.range = Some(Range::quick(index, Zoned::now().date()))
            }
            Some(Menu::Date) => {
                state.filters.range = None;
                state.date_chip = false;
                state.filters.field = DateField::Edited
            }
            Some(Menu::Settings) => {
                self.workspace.saved_search = if self.workspace.saved_search.is_some() {
                    None
                } else {
                    Some(state.filters.clone())
                };
                self.save(cx);
                return;
            }
            _ => return,
        }
        self.close_filter(w, cx);
        self.filter_changed(cx);
    }
    pub(crate) fn filter_edit(&mut self, event: &Edit, w: &mut Window, cx: &mut Context<Self>) {
        let Some(menu) = self.search.menu else { return };
        let count = if self.search.field_menu {
            2
        } else {
            match menu {
                Menu::Page | Menu::Person | Menu::Team => self.filter_candidates(cx).len(),
                Menu::Sort => Sort::ALL.len(),
                Menu::Date => DATE_QUICK.len() + 1,
                _ => 1,
            }
        };
        let at = if self.search.field_menu {
            &mut self.search.field_cursor
        } else {
            &mut self.search.cursor
        };
        match event {
            Edit::Step(d) if count > 0 => {
                *at = (*at as isize + d).rem_euclid(count as isize) as usize;
                if !self.search.field_menu {
                    self.search.items.scroll_to_item(*at);
                }
            }
            Edit::Submit if count > 0 => {
                let index = *at;
                self.select_filter(index, w, cx)
            }
            Edit::Merge
                if matches!(menu, Menu::Person | Menu::Page)
                    && self.filter_input.read(cx).content.is_empty() =>
            {
                if menu == Menu::Page {
                    self.search.filters.parents.pop();
                } else {
                    self.search.filters.me = false;
                }
                self.search.cursor = 0;
                self.filter_changed(cx);
            }
            Edit::Change => {
                *at = 0;
                self.search.items.set_offset(Point::default());
                if !matches!(menu, Menu::Person | Menu::Page | Menu::Team) {
                    self.close_filter(w, cx);
                    self.selected = 0;
                    self.results_scroll.set_offset(Point::default());
                    self.search.preview.set_offset(Point::default());
                }
            }
            _ => {}
        }
        cx.notify()
    }
    pub(crate) fn search_key(
        &mut self,
        e: &KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !matches!(self.popup, Some(Popup::Search | Popup::NewTab)) {
            return false;
        }
        let key = e.keystroke.key.as_str();
        if self.search.menu.is_some() {
            match key {
                "escape" if self.search.field_menu => self.search.field_menu = false,
                "escape" => self.close_filter(w, cx),
                _ => return false,
            }
        } else if e.keystroke.modifiers.control && matches!(key, "enter" | "l") {
            if let Some(&id) = self.results(cx).get(self.selected) {
                if key == "enter" {
                    self.open_result(id, true, w, cx)
                } else {
                    crate::clipboard::write(
                        cx,
                        ClipboardItem::new_string(format!("nori://local/page/{id}")),
                    );
                    self.toasts.post("Local page link copied")
                }
            }
        } else {
            return false;
        }
        cx.notify();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::{DateField, Filters, Order, Pill, Range, Search, Sort, TimeZone, Workspace};
    use jiff::civil::date;

    #[test]
    fn quick_ranges_use_calendar_boundaries() {
        let today = date(2024, 3, 31);
        assert_eq!(Range::quick(0, today).start, today);
        assert_eq!(Range::quick(1, today).start, date(2024, 3, 24));
        assert_eq!(Range::quick(2, today).start, date(2024, 2, 29));
        let day = Range::quick(0, date(1970, 1, 1));
        for time in [0, 86399] {
            assert!(day.includes(Some(time), &TimeZone::UTC));
        }
        for time in [Some(86400), None, Some(u64::MAX)] {
            assert!(!day.includes(time, &TimeZone::UTC));
        }
        let mut search = Search::default();
        search.date(today);
        search.date(date(2024, 4, 2));
        assert_eq!(
            search.filters.range,
            Some(Range {
                start: today,
                end: date(2024, 4, 2)
            })
        );
    }

    #[test]
    fn parent_filter_limits_body_and_table_matches_to_live_descendants() {
        let mut w = Workspace::sample();
        let root = w.add_child(0, None, "ZQ".into());
        let body = w.add_child(root, None, "In body".into());
        w.pages[body].blocks[0].text = "zq".into();
        let table = w.add_child(body, None, "In cells".into());
        let grid = w.pages[table].blocks[0]
            .table
            .get_or_insert_with(Default::default);
        grid.rows[0][0].text = "ZQ".into();
        let title = w.add_child(root, None, "ZQ notes".into());
        let archived = w.add_child(root, None, "ZQ hidden".into());
        w.pages[archived].trashed = true;
        let mut filters = Filters {
            parents: vec![root],
            ..Default::default()
        };
        assert_eq!(filters.results(&w, " zq "), [title, body, table]);
        filters.title = true;
        assert_eq!(filters.results(&w, "Zq"), [title]);
        assert_eq!(Filters::default().results(&w, ""), w.recent);
    }

    #[test]
    fn all_time_orders_put_undated_pages_last() {
        let mut w = Workspace::sample();
        let a = w.add_child(0, None, "ZQ A".into());
        let b = w.add_child(0, None, "ZQ B".into());
        let c = w.add_child(0, None, "ZQ C".into());
        w.pages[a].created = Some(1);
        w.pages[a].edited = Some(3);
        w.pages[b].created = Some(2);
        w.pages[b].edited = None;
        w.pages[c].created = None;
        for (sort, expected) in [
            (Sort::EditedAsc, [b, a, c]),
            (Sort::EditedDesc, [a, b, c]),
            (Sort::CreatedAsc, [a, b, c]),
            (Sort::CreatedDesc, [b, a, c]),
        ] {
            let f = Filters {
                sort,
                ..Default::default()
            };
            assert_eq!(f.results(&w, "ZQ"), expected);
        }
    }

    #[test]
    fn sticky_filters_and_reordered_chips_survive_round_trip() {
        let mut w = Workspace::sample();
        let filters = Filters {
            parents: vec![0, usize::MAX],
            field: DateField::Created,
            range: Some(Range::quick(2, date(2025, 1, 25))),
            ..Default::default()
        };
        assert_eq!(Search::open(&w).filters, Filters::default());
        w.saved_search = Some(filters.clone());
        w.filter_order.move_to(Pill::Title, Pill::Page);
        let decoded: Workspace = serde_json::from_slice(&serde_json::to_vec(&w).unwrap()).unwrap();
        let search = Search::open(&decoded);
        assert!(search.date_chip);
        assert_eq!(
            search.filters,
            Filters {
                parents: vec![0],
                ..filters
            }
        );
        assert_eq!(
            decoded.filter_order.0,
            [Pill::Person, Pill::Page, Pill::Title]
        );
        assert_eq!(Order::from([Pill::Page; 3]).0, Order::default().0);
    }
}
