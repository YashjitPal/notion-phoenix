//! Sidebar navigation is independent of the document tabs in the title bar.
use crate::reference::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Section {
    Recents,
    Favorites,
    Private,
    Upcoming,
    Notes,
    Chats,
}

impl Section {
    pub fn limits(self) -> &'static [usize] {
        if matches!(self, Self::Recents | Self::Chats) {
            &SECTION_LIMITS[..SECTION_LIMITS.len() - 1]
        } else {
            SECTION_LIMITS
        }
    }
    pub const MENU: [Self; 6] = [
        Self::Favorites,
        Self::Recents,
        Self::Private,
        Self::Chats,
        Self::Upcoming,
        Self::Notes,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Recents => NAV_RECENTS,
            Self::Private => NAV_PRIVATE,
            Self::Favorites => NAV_FAVORITES,
            Self::Upcoming => NAV_UPCOMING,
            Self::Notes => NAV_NOTES,
            Self::Chats => NAV_CHATS,
        }
    }
    pub fn glyph(self) -> &'static str {
        match self {
            Self::Recents => "nav-recents",
            Self::Private => "nav-lock",
            Self::Favorites => "star",
            Self::Upcoming => "nav-meetings",
            Self::Notes => "file",
            Self::Chats => "nav-chat",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Preset {
    Home,
    Chat,
    Meetings,
    Blank,
}
impl Preset {
    pub const MENU: [Self; 4] = [Self::Blank, Self::Home, Self::Chat, Self::Meetings];
    pub fn label(self) -> &'static str {
        match self {
            Self::Home => NAV_HOME,
            Self::Chat => NAV_CHAT,
            Self::Meetings => NAV_MEETINGS,
            Self::Blank => NAV_BLANK,
        }
    }
    pub fn glyph(self) -> &'static str {
        match self {
            Self::Home => "nav-home",
            Self::Chat => "nav-chat",
            Self::Meetings => "nav-meetings",
            Self::Blank => "file",
        }
    }
    fn tab(self) -> SidebarTab {
        use Section::*;
        SidebarTab {
            name: if self == Self::Blank {
                NAV_NEW
            } else {
                self.label()
            }
            .into(),
            icon: self,
            custom_icon: None,
            sections: match self {
                Self::Home => vec![Upcoming, Recents, Favorites, Private],
                Self::Chat => vec![Chats],
                Self::Meetings => vec![Upcoming, Notes],
                Self::Blank => vec![],
            },
            collapsed: vec![],
            limits: vec![],
        }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct SidebarTab {
    pub name: String,
    pub icon: Preset,
    #[serde(default)]
    pub custom_icon: Option<String>,
    pub sections: Vec<Section>,
    pub collapsed: Vec<Section>,
    #[serde(default)]
    limits: Vec<(Section, usize)>,
}
impl SidebarTab {
    pub fn rename(&mut self, value: &str) {
        let value = value.trim();
        if !value.is_empty() {
            let units = value.encode_utf16().take(SIDE_NAME_MAX).collect::<Vec<_>>();
            self.name = char::decode_utf16(units).filter_map(Result::ok).collect();
        }
    }
    pub fn icon_name(&self) -> &str {
        self.custom_icon.as_deref().unwrap_or(match self.icon {
            Preset::Home => "home",
            Preset::Chat => "chat",
            Preset::Meetings => "calendar",
            Preset::Blank => "document",
        })
    }
    pub fn set_open(&mut self, section: Section, open: bool) {
        self.collapsed.retain(|&item| item != section);
        if !open && self.sections.contains(&section) {
            self.collapsed.push(section);
        }
    }
    pub fn limit(&self, kind: Section) -> usize {
        self.limits
            .iter()
            .find(|(s, limit)| *s == kind && kind.limits().contains(limit))
            .map_or_else(
                || {
                    if kind == Section::Favorites {
                        *SECTION_LIMITS.last().unwrap()
                    } else {
                        SIDE_PAGE_LIMIT
                    }
                },
                |&(_, n)| n,
            )
    }
    pub fn set_limit(&mut self, kind: Section, limit: usize) {
        self.limits.retain(|(s, _)| *s != kind);
        if self.sections.contains(&kind) && kind.limits().contains(&limit) {
            self.limits.push((kind, limit));
        }
    }
    pub fn remove(&mut self, section: Section) {
        self.limits.retain(|(s, _)| *s != section);
        self.sections.retain(|&k| k != section);
        self.set_open(section, true);
    }
    pub fn reorder(&mut self, section: Section, to: usize) {
        if to < self.sections.len()
            && let Some(index) = self.sections.iter().position(|&s| s == section)
        {
            self.sections.remove(index);
            self.sections.insert(to, section);
        }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Navigation {
    pub tabs: Vec<SidebarTab>,
    pub active: usize,
    pub hide_tab_names: bool,
    #[serde(default)]
    pub recent_icons: Vec<String>,
    #[serde(default)]
    pub manual_private: bool,
    #[serde(default)]
    private_order: Vec<usize>,
    #[serde(default)]
    favorites_order: Vec<usize>,
}
impl Default for Navigation {
    fn default() -> Self {
        Self {
            tabs: vec![
                Preset::Home.tab(),
                Preset::Chat.tab(),
                Preset::Meetings.tab(),
            ],
            active: 0,
            hide_tab_names: false,
            recent_icons: vec![],
            manual_private: false,
            private_order: Vec::new(),
            favorites_order: Vec::new(),
        }
    }
}
impl Navigation {
    pub fn transfer(&mut self, section: Section, target: usize) -> bool {
        let source = self.active;
        if !self.current().sections.contains(&section)
            || target > self.tabs.len()
            || target == source
        {
            return false;
        }
        if target == self.tabs.len() {
            if self.add(Preset::Blank).is_none() {
                return false;
            }
            self.tabs[target].name = SEC_NEW.into();
            self.tabs[target].custom_icon = Some("circle-dashed".into());
        }
        let old = &mut self.tabs[source];
        let open = !old.collapsed.contains(&section);
        let limit = old.limit(section);
        old.remove(section);
        let new = &mut self.tabs[target];
        if !new.sections.contains(&section) {
            new.sections.push(section);
        }
        new.set_open(section, open);
        new.set_limit(section, limit);
        self.active = target;
        true
    }
    pub fn choose_icon(&mut self, index: usize, name: &str) {
        if let Some(tab) = self.tabs.get_mut(index) {
            tab.custom_icon = Some(name.into());
            self.recent_icons.retain(|n| n != name);
            self.recent_icons.insert(0, name.into());
            self.recent_icons.truncate(2 * PICK_COLS as usize);
        }
    }
    pub fn valid(&self) -> bool {
        self.active < self.tabs.len()
            && self.tabs.len() <= SIDE_MAX_TABS
            && self.tabs.iter().all(|t| {
                !t.name.trim().is_empty()
                    && t.sections
                        .iter()
                        .enumerate()
                        .all(|(i, s)| !t.sections[..i].contains(s))
            })
    }
    pub fn current(&self) -> &SidebarTab {
        &self.tabs[self.active]
    }
    pub fn current_mut(&mut self) -> &mut SidebarTab {
        &mut self.tabs[self.active]
    }
    pub fn add(&mut self, preset: Preset) -> Option<usize> {
        if self.tabs.len() >= SIDE_MAX_TABS {
            return None;
        }
        self.active = self.tabs.len();
        self.tabs.push(preset.tab());
        Some(self.active)
    }
    pub fn delete(&mut self, index: usize) {
        if index >= self.tabs.len() || self.tabs.len() == 1 {
            return;
        }
        self.tabs.remove(index);
        if self.active > index || self.active >= self.tabs.len() {
            self.active -= 1;
        }
    }
    pub fn move_tab(&mut self, from: usize, to: usize) {
        if from == to || from >= self.tabs.len() || to >= self.tabs.len() {
            return;
        }
        let item = self.tabs.remove(from);
        self.tabs.insert(to, item);
        if self.active == from {
            self.active = to;
        } else if from < self.active && self.active <= to {
            self.active -= 1;
        } else if to <= self.active && self.active < from {
            self.active += 1;
        }
    }
}

impl crate::Workspace {
    fn embedded_source(&self, db: &crate::notion::database::Index) -> bool {
        db.is_inline.unwrap_or_else(|| {
            self.pages.iter().filter(|p| !p.trashed).any(|page| {
                page.blocks.iter().any(|block|{
                matches!(&block.presentation,Some(crate::notion::Presentation::Card{kind,remote,..})
                    if kind=="child_database" && db.parent.as_ref()==Some(remote))
            })
            })
        })
    }

    pub fn section_ids(&self, kind: Section) -> Vec<usize> {
        let mut ids: Vec<_> = match kind {
            Section::Recents => {
                return self
                    .recent
                    .iter()
                    .copied()
                    .filter(|id| {
                        self.notion
                            .get(id)
                            .and_then(|link| link.database.as_ref())
                            .is_none_or(|db| !self.embedded_source(db))
                    })
                    .collect();
            }
            Section::Private => {
                let mut hidden = std::collections::HashSet::new();
                for (&id, link) in &self.notion {
                    if self.live(id) {
                        hidden.extend(link.children.iter().map(String::as_str));
                    }
                    if self.live(id)
                        && let Some(db) = &link.database
                    {
                        hidden.extend(db.record_ids());
                        if self.embedded_source(db) {
                            hidden.insert(link.remote.as_str());
                        }
                    }
                }
                self.roots()
                    .into_iter()
                    .filter(|id| {
                        self.notion
                            .get(id)
                            .is_none_or(|l| !hidden.contains(l.remote.as_str()))
                    })
                    .collect()
            }
            Section::Favorites | Section::Notes => self
                .pages
                .iter()
                .enumerate()
                .filter_map(|(i, p)| {
                    (!p.trashed
                        && if kind == Section::Favorites {
                            p.favorite
                        } else {
                            p.meeting_note
                        })
                    .then_some(i)
                })
                .collect(),
            _ => return vec![],
        };
        let nav = &self.navigation;
        if kind == Section::Favorites || (kind == Section::Private && nav.manual_private) {
            let order = if kind == Section::Private {
                &nav.private_order
            } else {
                &nav.favorites_order
            };
            if !order.is_empty() {
                let positions: std::collections::HashMap<_, _> = order
                    .iter()
                    .copied()
                    .enumerate()
                    .map(|(i, id)| (id, i))
                    .collect();
                ids.sort_by_key(|id| positions.get(id).copied().unwrap_or(usize::MAX));
            }
        } else {
            ids.sort_by_key(|&id| std::cmp::Reverse(self.pages[id].edited));
        }
        ids
    }
    pub fn reorder_section(
        &mut self,
        kind: Section,
        id: usize,
        target: usize,
        after: bool,
    ) -> bool {
        if id == target
            || !(kind == Section::Favorites
                || (kind == Section::Private && self.navigation.manual_private))
        {
            return false;
        }
        let mut ids = self.section_ids(kind);
        let Some(from) = ids.iter().position(|&i| i == id) else {
            return false;
        };
        ids.remove(from);
        let Some(to) = ids.iter().position(|&i| i == target) else {
            return false;
        };
        ids.insert(to + usize::from(after), id);
        if kind == Section::Private {
            self.navigation.private_order = ids;
        } else {
            self.navigation.favorites_order = ids;
        }
        true
    }
    pub fn flyout_ids(&self, kind: Section, query: &str) -> Vec<usize> {
        let ids = self.section_ids(kind);
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            ids.into_iter()
                .skip(self.navigation.current().limit(kind))
                .collect()
        } else {
            ids.into_iter()
                .filter(|&i| self.pages[i].name().to_lowercase().contains(&q))
                .take(FLY_MAX_RESULTS)
                .collect()
        }
    }
}

#[derive(PartialEq, Clone, Copy, Debug)]
pub enum SidebarMenu {
    Actions(usize),
    Rename(usize),
    PickIcon(usize),
    Delete(usize),
    AddTab,
    AddSection,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn limits_selection_and_rename() {
        let mut nav = Navigation::default();
        nav.move_tab(0, 2);
        assert_eq!(nav.current().name, NAV_HOME);
        nav.move_tab(1, 2);
        assert_eq!(nav.active, 1);
        nav.delete(0);
        assert_eq!(nav.current().name, NAV_HOME);
        nav.delete(1);
        nav.delete(0);
        assert_eq!(nav.tabs.len(), 1);
        for _ in 1..SIDE_MAX_TABS {
            nav.add(Preset::Blank).unwrap();
        }
        assert_eq!(nav.add(Preset::Chat), None);
        nav.current_mut()
            .rename(&format!("  {}😃", "x".repeat(149)));
        nav.current_mut().rename(" ");
        assert_eq!(nav.current().name, "x".repeat(149));
        assert!(nav.valid());
    }
    #[test]
    fn move_to_tab_preserves_settings_without_duplicating_sections() {
        use Section::*;
        let mut nav = Navigation::default();
        assert_eq!(Recents.limits().last(), Some(&50));
        assert_eq!(Private.limits().last(), Some(&100));
        nav.current_mut().set_open(Private, false);
        nav.current_mut().set_limit(Private, 15);
        nav.add(Preset::Home);
        let other = nav.active;
        let original = nav.current().sections.clone();
        nav.active = 0;
        assert!(nav.transfer(Private, other));
        assert_eq!(nav.active, other);
        assert_eq!(nav.current().sections, original);
        assert!(nav.current().collapsed.contains(&Private));
        assert_eq!(nav.current().limit(Private), 15);
        assert!(!nav.tabs[0].sections.contains(&Private));
        assert!(!nav.tabs[0].collapsed.contains(&Private));
        assert!(nav.transfer(Private, nav.tabs.len()));
        assert_eq!(nav.current().name, SEC_NEW);
        assert_eq!(nav.current().sections, [Private]);
        assert_eq!(nav.current().limit(Private), 15);
        assert!(nav.valid());
    }
    #[test]
    fn local_sections_are_independent() {
        let mut nav = Navigation::default();
        nav.current_mut().set_open(Section::Upcoming, false);
        nav.current_mut().reorder(Section::Private, 0);
        assert_eq!(nav.current().sections[0], Section::Private);
        nav.add(Preset::Home);
        assert!(nav.current().collapsed.is_empty());
        nav.current_mut().remove(Section::Upcoming);
        assert_eq!(nav.tabs[0].collapsed, [Section::Upcoming]);
        let saved = serde_json::to_vec(&nav).unwrap();
        let reopened: Navigation = serde_json::from_slice(&saved).unwrap();
        assert!(reopened.valid() && !reopened.current().sections.contains(&Section::Upcoming));
    }
}
