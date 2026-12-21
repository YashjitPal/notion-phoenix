use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq)]
pub enum Kind {
    #[default]
    Text,
    Heading,
    Subheading,
    Heading3,
    Heading4,
    Callout,
    Code,
    Table,
    Contents,
    Breadcrumb,
    Equation,
    Page,
    PageLink,
    Numbered,
    Divider,
    Bullet,
    Todo(bool),
    Quote,
    Toggle(bool),
}

impl Kind {
    pub fn is_heading(self) -> bool {
        matches!(
            self,
            Self::Heading | Self::Subheading | Self::Heading3 | Self::Heading4
        )
    }
    pub fn is_frame(self) -> bool {
        matches!(self, Self::Quote | Self::Callout)
    }
    pub fn is_page(self) -> bool {
        matches!(self, Self::Page | Self::PageLink)
    }
    pub fn editable(self) -> bool {
        !matches!(
            self,
            Self::Divider | Self::Table | Self::Contents | Self::Breadcrumb | Self::Equation
        ) && !self.is_page()
    }

    fn next(self) -> Self {
        match self {
            Self::Bullet => Self::Bullet,
            Self::Numbered => Self::Numbered,
            Self::Todo(_) => Self::Todo(false),
            _ => Self::Text,
        }
    }
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ImageLayout {
    pub align: Option<Alignment>,
    pub width: Option<f32>,
    pub crop: Option<[f32; 4]>,
}
impl Copy for ImageLayout {}
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Alignment {
    Left,
    Center,
    Right,
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Block {
    #[serde(default)]
    pub key: crate::block::BlockId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<crate::block::Color>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub threads: Vec<u64>,
    pub kind: Kind,
    // None means a new or legacy callout. Some("") means explicitly removed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub callout_icon: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<crate::notion::media::Picture>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_layout: Option<ImageLayout>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub presentation: Option<crate::notion::Presentation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<crate::code::Code>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub table: Option<Box<crate::table::Table>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<usize>,
    #[serde(default)]
    pub level: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_index: Option<u32>,
    #[serde(default, skip_serializing_if = "crate::list::BlockStyle::is_default")]
    pub style: crate::list::BlockStyle,
    pub text: String,
    #[serde(default, skip_serializing_if = "crate::rich_text::Marks::is_empty")]
    pub marks: crate::rich_text::Marks,
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Page {
    pub title: String,
    pub icon: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub cover: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover_position: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width_override: Option<bool>,
    pub favorite: bool,
    pub wide: bool,
    #[serde(default)]
    pub small: bool,
    #[serde(default)]
    pub locked: bool,
    #[serde(default)]
    pub trashed: bool,
    // A purged slot keeps existing links stable without retaining page data.
    #[serde(default)]
    pub purged: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trash_parent: Option<(usize, usize, u16)>,
    #[serde(default)]
    pub font: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub toc: Option<bool>,
    #[serde(default)]
    pub edited: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created: Option<u64>,
    #[serde(default)]
    pub comments: Vec<String>,
    #[serde(default)]
    pub hide_discussions: bool,
    #[serde(default)]
    pub minimal_comments: bool,
    #[serde(default)]
    pub meeting_note: bool,
    pub(crate) blocks: crate::blocks::Blocks,
}

impl Block {
    // Both captions and imported attachment cards use Kind::Text.
    pub(crate) fn media_kind(&self) -> Option<&str> {
        if self.image.is_some() {
            return Some("image");
        }
        if let Some(crate::notion::Presentation::Card { kind, .. }) = &self.presentation
            && matches!(
                kind.as_str(),
                "image"
                    | "video"
                    | "audio"
                    | "file"
                    | "pdf"
                    | "embed"
                    | "bookmark"
                    | "link_preview"
            )
        {
            return Some(kind);
        }
        None
    }

    pub(crate) fn card_href(&self) -> Option<String> {
        self.marks
            .link_at(0)
            .map(|(_, link)| link)
            .filter(|s| crate::editor::valid_link(s))
    }

    pub fn structural(&self) -> bool {
        self.kind == Kind::Text
            && self.text.is_empty()
            && self.image.is_none()
            && matches!(
                self.presentation,
                Some(
                    crate::notion::Presentation::Group
                        | crate::notion::Presentation::Column(_)
                        | crate::notion::Presentation::Synced
                )
            )
    }
    pub fn has_field(&self) -> bool {
        self.kind.editable()
            && !self.structural()
            && !(self.kind == Kind::Text
                && matches!(
                    self.presentation,
                    Some(crate::notion::Presentation::Card { .. })
                ))
            && !(self.image.is_some() && self.text.is_empty())
    }
}
impl Page {
    pub fn full_width(&self) -> bool {
        self.width_override.unwrap_or_else(|| {
            self.wide
                || self
                    .blocks
                    .iter()
                    .any(|b| matches!(b.presentation, Some(crate::notion::Presentation::Group)))
        })
    }
    pub fn display_icon(&self) -> &str {
        if self.icon.is_empty() && self.blocks.has_content() {
            "builtin:page-text"
        } else {
            &self.icon
        }
    }
    pub fn cover_y(&self) -> f32 {
        f32::from(self.cover_position.unwrap_or(50).min(100)) / 100.
    }
    pub fn font_family(&self) -> &'static str {
        match self.font {
            1 => "Georgia",
            2 => "Consolas",
            _ => "Segoe UI Variable Display",
        }
    }
    pub fn mark_edited(&mut self) {
        self.edited = Some(now());
    }
    pub fn edited_label(&self) -> String {
        let Some(time) = self.edited else {
            return String::new();
        };
        let age = now().saturating_sub(time);
        match age {
            0..60 => "Edited just now".into(),
            60..3600 => format!("Edited {}m ago", age / 60),
            3600..86400 => format!("Edited {}h ago", age / 3600),
            _ => format!("Edited {}d ago", age / 86400),
        }
    }

    pub fn name(&self) -> &str {
        if self.title.trim().is_empty() {
            "New page"
        } else {
            &self.title
        }
    }

    // A click sets every selected, visible task to the clicked task's next state.
    // An unrelated selection does not affect a single checkbox click.
    pub fn toggle_tasks(
        &mut self,
        index: usize,
        selected: Option<crate::selection::Selection>,
    ) -> bool {
        let Some(Kind::Todo(done)) = self.blocks.get(index).map(|b| b.kind) else {
            return false;
        };
        if self.locked || self.hidden(index) {
            return false;
        }
        let range = selected
            .map(|s| {
                let ((a, _), (b, _)) = s.ordered();
                a.saturating_sub(1)..b.min(self.blocks.len())
            })
            .filter(|range| range.contains(&index));
        if let Some(range) = range {
            let hidden = self.hidden_rows();
            for i in range {
                if !hidden[i] && matches!(self.blocks[i].kind, Kind::Todo(_)) {
                    self.blocks[i].kind = Kind::Todo(!done);
                }
            }
        } else {
            self.blocks[index].kind = Kind::Todo(!done);
        }
        true
    }

    pub fn shortcut(&self, index: usize, value: &str) -> Option<(Kind, Option<u32>)> {
        use crate::reference::{BLOCK_KEYS, NUMBER_SUFFIXES};
        let row = &self.blocks[index];
        if row.kind != Kind::Text && (!row.kind.is_frame() || row.level == u16::MAX) {
            return None;
        }
        if crate::reference::CODE_FENCES.contains(&value) {
            return Some((Kind::Code, None));
        }
        if let Some((_, kind)) = BLOCK_KEYS.iter().find(|(prefix, _)| *prefix == value) {
            return (*kind != row.kind).then_some((*kind, None));
        }
        let digits = NUMBER_SUFFIXES
            .iter()
            .find_map(|suffix| value.strip_suffix(suffix))?;
        if digits.is_empty()
            || !digits
                .chars()
                .all(|c| c.is_ascii_digit() || ('０'..='９').contains(&c))
        {
            return None;
        }
        let n = digits
            .chars()
            .map(|c| {
                if c.is_ascii_digit() {
                    c
                } else {
                    char::from(b'0' + (c as u32 - '０' as u32) as u8)
                }
            })
            .collect::<String>()
            .parse::<u32>()
            .ok()?;
        let mut expected = 1_u32;
        for b in self.blocks[..index]
            .iter()
            .rev()
            .filter(|b| b.level <= row.level)
        {
            if b.level != row.level || b.kind != Kind::Numbered {
                break;
            }
            expected = expected.checked_add(b.start_index.unwrap_or(1))?;
            if b.start_index.is_some() {
                break;
            }
        }
        if n == expected {
            Some((Kind::Numbered, None))
        } else if expected == 1 {
            Some((Kind::Numbered, Some(n)))
        } else {
            None
        }
    }

    // A typed prefix in a frame changes its first line, preserving the frame
    // identity, color, icon, and the level of any existing children.
    pub fn nest_shortcut(&mut self, index: usize, mut child: Block) -> Option<usize> {
        let parent = self.blocks.get_mut(index)?;
        if !parent.kind.is_frame() {
            return None;
        }
        child.level = parent.level.checked_add(1)?;
        parent.text.clear();
        parent.marks = Default::default();
        let divider = child.kind == Kind::Divider;
        let level = child.level;
        self.blocks.insert(index + 1, child);
        if divider {
            self.blocks.insert(
                index + 2,
                Block {
                    level,
                    ..Default::default()
                },
            );
        }
        Some(index + 1 + usize::from(divider))
    }

    pub fn paste_lines(
        &mut self,
        index: usize,
        text: &str,
        marks: &crate::rich_text::Marks,
    ) -> usize {
        let mut lines = text.split('\n');
        self.blocks[index].text = lines.next().unwrap_or_default().to_string();
        let mut start = self.blocks[index].text.len();
        self.blocks[index].marks = marks.slice(0..start);
        let kind = self.blocks[index].kind.next();
        let row = &self.blocks[index];
        let level = row.level.saturating_add(u16::from(row.kind.is_frame()));
        let before = self.blocks.len();
        self.blocks.splice(
            index + 1..index + 1,
            lines.map(|line| {
                start += 1;
                let segment = marks.slice(start..start + line.len());
                start += line.len();
                Block {
                    kind,
                    text: line.to_owned(),
                    threads: Vec::new(),
                    key: Default::default(),
                    color: None,
                    callout_icon: None,
                    image_layout: None,
                    image: None,
                    presentation: None,
                    marks: segment,
                    code: None,
                    table: None,
                    target: None,
                    start_index: None,
                    style: Default::default(),
                    level,
                }
            }),
        );
        index + self.blocks.len() - before
    }

    pub fn insert_picture(
        &mut self,
        index: usize,
        range: std::ops::Range<usize>,
        image: crate::notion::media::Picture,
    ) -> usize {
        // Keep the existing paragraph ID so a paste never replaces a remote block.
        let at = if range.end == 0 {
            index
        } else if range.start == 0 && range.end == self.blocks[index].text.len() {
            self.blocks[index].text.clear();
            self.blocks[index].marks = Default::default();
            index
        } else {
            self.split(index, range)
        };
        let level = self.blocks[at].level;
        self.blocks.insert(
            at,
            Block {
                image: Some(image),
                level,
                ..Default::default()
            },
        );
        at + 1
    }

    pub fn split(&mut self, index: usize, selection: std::ops::Range<usize>) -> usize {
        let end = self.tree_end(index);
        let row = &mut self.blocks[index];
        let tail = row.text[selection.end..].to_owned();
        let marks = row.marks.slice(selection.end..row.text.len());
        row.text.truncate(selection.start);
        row.marks = row.marks.slice(0..selection.start);
        if row.text.is_empty() && tail.is_empty() {
            if row.level > 0 {
                self.indent(index, index, true);
                return index;
            }
            if row.kind != Kind::Text {
                row.kind = Kind::Text;
                row.style = Default::default();
                row.start_index = None;
                return index;
            }
        }
        let child =
            (row.toggle_open() == Some(true) || row.kind == Kind::Callout) && row.level < u16::MAX;
        let level = row.level + u16::from(child);
        let at = if child { index + 1 } else { end };
        let kind = row.kind.next();
        self.blocks.insert(
            at,
            Block {
                kind,
                threads: Vec::new(),
                key: Default::default(),
                color: None,
                callout_icon: None,
                image_layout: None,
                image: None,
                presentation: None,
                text: tail,
                code: None,
                table: None,
                target: None,
                start_index: None,
                style: Default::default(),
                marks,
                level,
            },
        );
        at
    }

    pub fn join_next(&mut self, field: usize) -> Option<(usize, usize)> {
        if field >= self.blocks.len() {
            return None;
        }
        let next = self.blocks[field].kind;
        if self.blocks[field].presentation.is_some()
            || self.blocks[field].image.is_some()
            || self.hidden(field)
            || (!next.editable() && next != Kind::Divider)
        {
            return None;
        }
        if self.blocks[field].kind == Kind::Divider {
            self.blocks.remove(field);
            if self.blocks.is_empty() {
                self.blocks.push(Block::default())
            }
            return Some((field, usize::MAX));
        }
        self.blocks[field].kind = Kind::Text;
        self.blocks[field].style = Default::default();
        self.blocks[field].start_index = None;
        self.merge(field + 1)
    }

    // Field zero is the page title. All other fields correspond to blocks.
    pub fn merge(&mut self, field: usize) -> Option<(usize, usize)> {
        if field == 0 {
            return None;
        }
        let index = field - 1;
        if self.blocks[index].presentation.is_some() || self.blocks[index].image.is_some() {
            return None;
        }
        if self.blocks[index].level > 0 {
            self.indent(index, index, true);
            return Some((field, 0));
        }
        if self.blocks[index].kind != Kind::Text {
            self.blocks[index].kind = Kind::Text;
            self.blocks[index].style = Default::default();
            self.blocks[index].start_index = None;
            return Some((field, 0));
        }
        if index == 0 && self.blocks.len() == 1 && self.blocks[0].text.is_empty() {
            return Some((0, self.title.len()));
        }
        if index > 0 && self.blocks[index - 1].kind == Kind::Divider {
            self.blocks.remove(index - 1);
            return Some((field - 1, 0));
        }
        if index > 0
            && (self.hidden(index - 1)
                || !self.blocks[index - 1].has_field()
                || self.blocks[index - 1].image.is_some())
        {
            return None;
        }
        let row = self.blocks.remove(index);
        self.normalize_levels();
        let prior = if index == 0 {
            &mut self.title
        } else {
            let prior = &mut self.blocks[index - 1];
            prior.threads.extend(row.threads);
            prior.marks.append(prior.text.len(), row.marks);
            &mut prior.text
        };
        let pos = prior.len();
        prior.push_str(&row.text);
        if self.blocks.is_empty() {
            self.blocks.push(Block::default());
        }
        Some((field - 1, pos))
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct CommandUse {
    pub name: String,
    pub frequency: u64,
    pub at: u64,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Workspace {
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub(crate) markdown_files: crate::local_files::Index,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub(crate) pending_pages: std::collections::BTreeMap<usize, crate::notion::PendingPage>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) new_page_parent: Option<String>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub excluded: std::collections::BTreeSet<String>,
    #[serde(default)]
    pub pause_imports: bool,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub notion: std::collections::BTreeMap<usize, crate::notion::Link>,
    #[serde(default)]
    pub(crate) preferences: crate::ui::Preferences,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub recent_colors: Vec<crate::block::Color>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub threads: std::collections::BTreeMap<u64, crate::discussion::Thread>,
    #[serde(default)]
    pub code_preferences: crate::code::Code,
    #[serde(default)]
    pub(crate) callout_defaults: crate::block::CalloutDefaults,
    #[serde(default)]
    pub large_quotes: bool,
    #[serde(default)]
    pub commands: Vec<CommandUse>,
    pub pages: Vec<Page>,
    pub recent: Vec<usize>,
    #[serde(default)]
    pub recent_emojis: Vec<String>,
    #[serde(default)]
    pub media: crate::emoji::Preferences,
    #[serde(default)]
    pub hide_setup: bool,
    #[serde(default = "expanded_by_default")]
    pub search_preview: bool,
    #[serde(default = "expanded_by_default")]
    pub search_filters: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub saved_search: Option<crate::search::Filters>,
    #[serde(default)]
    pub filter_order: crate::search::Order,
    #[serde(default)]
    pub hide_beta: bool,
    #[serde(default)]
    pub tabs: Vec<usize>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub(crate) library_tabs: std::collections::BTreeMap<usize, crate::ui::LibraryView>,
    #[serde(default)]
    pub active_tab: Option<usize>,
    #[serde(default)]
    pub pinned: usize,
    #[serde(default)]
    pub(crate) groups: Vec<crate::tabs::Group<()>>,
    #[serde(default)]
    pub active_group: usize,
    #[serde(default)]
    pub sidebar_width: Option<f32>,
    #[serde(default = "expanded_by_default")]
    pub sidebar_expanded: bool,
    #[serde(default)]
    pub navigation: crate::navigation::Navigation,
    #[serde(default)]
    pub(crate) inbox: crate::ui::InboxPreferences,
}

fn expanded_by_default() -> bool {
    true
}
impl Workspace {
    pub fn record_command(&mut self, name: &str) {
        if let Some(item) = self.commands.iter_mut().find(|x| x.name == name) {
            item.frequency = item.frequency.saturating_add(1);
            item.at = now()
        } else {
            self.commands.push(CommandUse {
                name: name.to_owned(),
                frequency: 1,
                at: now(),
            });
        }
    }
    pub fn start_page(&self) -> usize {
        self.recent
            .first()
            .copied()
            .or_else(|| self.pages.iter().position(|p| !p.trashed))
            .expect("workspace needs a live page")
    }
    pub fn initial_tabs(&self) -> (Vec<usize>, usize) {
        let current = self.start_page();
        let mut tabs: Vec<_> = self
            .tabs
            .iter()
            .copied()
            .filter(|&i| i < self.pages.len() && !self.pages[i].trashed)
            .collect();
        if tabs.is_empty() {
            tabs = self.recent.iter().copied().skip(1).take(6).collect();
            tabs.insert(3.min(tabs.len()), current);
        }
        if let Some(active) = self.active_tab.filter(|&i| i < tabs.len()) {
            return (tabs, active);
        }
        if !tabs.contains(&current) {
            tabs.push(current);
        }
        let active = tabs.iter().position(|i| *i == current).unwrap_or(0);
        (tabs, active)
    }

    pub fn read(path: &Path) -> Result<Self> {
        if !path.try_exists()? {
            return Ok(Self::blank());
        }
        let mut data: Self =
            serde_json::from_slice(&fs::read(path)?).context("Invalid workspace JSON")?;
        data.validate()?;
        data.recover_presentation(path);
        Ok(data)
    }
    pub(crate) fn validate(&mut self) -> Result<()> {
        let data = self;
        ensure!(
            data.pages.iter().any(|p| !p.trashed)
                && data.recent.iter().all(|i| data.live(*i))
                && data.pages.iter().all(|p| (!p.purged || p.trashed)
                    && !p.blocks.is_empty()
                    && p.blocks.iter().all(|b| b.marks.valid_for(&b.text)
                        && match &b.table {
                            Some(t) => b.kind == Kind::Table && t.valid(),
                            None => b.kind != Kind::Table,
                        })),
            "Invalid page references"
        );
        for page in &mut data.pages {
            page.normalize_with_defaults(Some(&data.callout_defaults));
        }
        ensure!(data.navigation.valid(), "Invalid sidebar configuration");
        ensure!(data.valid_structure(), "Invalid page hierarchy");
        Ok(())
    }
    pub fn write(&self, path: &Path) -> Result<()> {
        fs::create_dir_all(path.parent().context("Missing workspace directory")?)?;
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        fs::rename(tmp, path)?;
        Ok(())
    }
    pub fn visit(&mut self, id: usize) {
        if self.pages[id].trashed {
            return;
        }
        self.recent.retain(|i| *i != id);
        self.recent.insert(0, id);
    }
    pub fn search(&self, query: &str) -> Vec<usize> {
        let q = query.trim().to_lowercase();
        let visited: std::collections::HashSet<_> = self.recent.iter().copied().collect();
        self.recent
            .iter()
            .copied()
            .chain((0..self.pages.len()).filter(|id| !visited.contains(id)))
            .filter(|&id| !self.pages[id].trashed)
            .filter(|i| {
                let p = &self.pages[*i];
                p.name().to_lowercase().contains(&q)
                    || p.blocks.inspect(|rows| {
                        rows.iter().any(|b| {
                            if matches!(
                                b.presentation,
                                Some(crate::notion::Presentation::Card { .. })
                            ) {
                                return self.visible_text(b).to_lowercase().contains(&q);
                            }
                            b.marks.plain_text(&b.text).to_lowercase().contains(&q)
                                || b.table.as_ref().is_some_and(|t| {
                                    t.rows.iter().flatten().any(|c| {
                                        c.marks.plain_text(&c.text).to_lowercase().contains(&q)
                                    })
                                })
                        })
                    })
            })
            .collect()
    }

    pub(crate) fn blank() -> Self {
        Self::with_pages(vec![Page {
            blocks: vec![Block::default()].into(),
            ..Default::default()
        }])
    }

    pub(crate) fn sample() -> Self {
        use Kind::*;
        let make = |icon: &str, title: &str, favorite: bool, rows: &[(Kind, &str)]| self::Page {
            title: title.into(),
            icon: icon.into(),
            cover: String::new(),
            cover_position: None,
            width_override: None,
            favorite,
            wide: false,
            small: false,
            locked: false,
            trashed: false,
            purged: false,
            trash_parent: None,
            font: 0,
            toc: None,
            edited: None,
            created: Some(now()),
            comments: Vec::new(),
            hide_discussions: false,
            minimal_comments: false,
            meeting_note: false,
            blocks: rows
                .iter()
                .map(|(kind, s)| Block {
                    kind: *kind,
                    text: s.to_string(),
                    ..Default::default()
                })
                .collect(),
        };
        let pages = vec![
            make(
                "👋",
                "Getting Started",
                true,
                &[
                    (
                        Text,
                        "Welcome to Notion Phoenix. Your pages save on this device, even when you’re offline.",
                    ),
                    (Todo(true), "Open your first page"),
                    (Todo(false), "Click anywhere in this list and start typing"),
                    (Todo(false), "Press Enter to add another item"),
                    (
                        Todo(false),
                        "Type / on a new line and try a table, code block or equation",
                    ),
                    (Subheading, "Make it yours"),
                    (
                        Text,
                        "Use the sidebar to jump between pages. Press Ctrl + K to find a page or search your notes.",
                    ),
                    (Bullet, "Click the star to add a page to Favorites."),
                    (Bullet, "Press Ctrl + N to create a new page."),
                    (Subheading, "Bring in a Notion page"),
                    (
                        Text,
                        "Choose Connect Notion in the title bar or open Settings → Notion sync. Your local pages stay private. New Notion links sync supported edits automatically. You can pause uploads in Settings.",
                    ),
                    (Text, ""),
                ],
            ),
            make(
                "🗓️",
                "Weekly plan",
                true,
                &[
                    (Subheading, "Monday"),
                    (Todo(false), "Review the project brief"),
                    (Todo(false), "Book a study room"),
                    (Subheading, "Tuesday"),
                    (Todo(false), "Sketch three concepts"),
                ],
            ),
            make(
                "💡",
                "Ideas",
                false,
                &[
                    (Bullet, "Make a photo journal for the summer"),
                    (Bullet, "Start a neighborhood book exchange"),
                ],
            ),
            make(
                "",
                "Meeting notes",
                false,
                &[
                    (Subheading, "Agenda"),
                    (Bullet, "What changed this week?"),
                    (Bullet, "Next steps"),
                ],
            ),
            make(
                "📚",
                "Reading list",
                true,
                &[
                    (Todo(false), "The Left Hand of Darkness"),
                    (Todo(false), "The Dispossessed"),
                ],
            ),
            make("🌱", "Personal", false, &[(Text, "")]),
            make(
                "",
                "Projects",
                false,
                &[(Subheading, "In progress"), (Bullet, "Portfolio website")],
            ),
            make("🔗", "Links", false, &[(Text, "")]),
        ];
        Self::with_pages(pages)
    }
    fn with_pages(pages: Vec<Page>) -> Self {
        Self {
            markdown_files: Default::default(),
            pending_pages: Default::default(),
            new_page_parent: None,
            excluded: Default::default(),
            pause_imports: false,
            notion: Default::default(),
            threads: Default::default(),
            preferences: Default::default(),
            recent_colors: Default::default(),
            code_preferences: Default::default(),
            callout_defaults: Default::default(),
            large_quotes: false,
            recent: (0..pages.len()).collect(),
            recent_emojis: Vec::new(),
            media: Default::default(),
            hide_setup: true,
            search_preview: true,
            search_filters: true,
            saved_search: None,
            filter_order: Default::default(),
            hide_beta: false,
            tabs: vec![],
            library_tabs: Default::default(),
            commands: Vec::new(),
            active_tab: None,
            pinned: 0,
            groups: vec![],
            active_group: 0,
            sidebar_width: None,
            sidebar_expanded: true,
            navigation: {
                let mut nav = crate::navigation::Navigation::default();
                nav.current_mut()
                    .remove(crate::navigation::Section::Upcoming);
                nav
            },
            inbox: Default::default(),
            pages,
        }
    }
}

pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn callout_paste_split_and_exit_preserve_the_outline() {
        let mut w = Workspace::sample();
        let p = &mut w.pages[0];
        p.blocks = vec![
            Block {
                kind: Kind::Callout,
                ..Default::default()
            },
            Block::default(),
        ]
        .into();
        p.normalize_with_defaults(Some(&w.callout_defaults));
        let at = p.paste_lines(0, "first\nsecond\nthird", &Default::default());
        assert_eq!(at, 2);
        assert_eq!(p.tree_end(0), 3);
        assert_eq!(p.split(0, 0..0), 1);
        assert_eq!(p.content_index(0), 1);
        assert_eq!(p.blocks[1].text, "first");
        assert_eq!(p.tree_end(0), 4);
        p.blocks.drain(1..4);
        assert_eq!(p.split(0, 0..0), 0);
        p.normalize_levels();
        assert_eq!(p.blocks[0].kind, Kind::Text);
        assert!(p.blocks[0].color.is_none() && p.blocks[0].callout_icon.is_none());
    }

    #[test]
    fn quote_paste_and_nested_shortcuts_preserve_identity_and_siblings() {
        let mut page = Page {
            blocks: vec![
                Block {
                    kind: Kind::Quote,
                    ..Default::default()
                },
                Block::default(),
            ]
            .into(),
            ..Default::default()
        };
        let key = page.blocks[0].key;
        page.paste_lines(0, "one\ntwo\nthree", &Default::default());
        assert_eq!(page.tree_end(0), 3);
        assert_eq!(page.content_index(0), 0);
        assert_eq!(page.shortcut(0, "| "), None);
        assert_eq!(page.shortcut(0, "## "), Some((Kind::Subheading, None)));
        let child = Block {
            kind: Kind::Subheading,
            ..Default::default()
        };
        assert_eq!(page.nest_shortcut(0, child), Some(1));
        assert_eq!(page.content_index(0), 1);
        assert_eq!(page.blocks[0].key, key);
        assert_eq!(page.blocks[2].text, "two");
        assert_eq!(page.tree_end(0), 4);
        assert_eq!(page.nest_shortcut(2, Block::default()), None);
    }

    #[test]
    fn mixed_empty_frames_skip_to_first_editable_title() {
        let mut page = Page {
            blocks: [Kind::Quote, Kind::Callout, Kind::Quote, Kind::Text]
                .into_iter()
                .enumerate()
                .map(|(level, kind)| Block {
                    level: level as u16,
                    kind,
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        };
        assert_eq!(page.content_index(0), 3);
        page.blocks[2].text = "Stop".into();
        assert_eq!(page.content_index(0), 2);
        page.blocks.truncate(1);
        assert_eq!(page.content_index(0), 0);
    }

    #[test]
    fn selected_tasks_respect_folds_reverse_selection_and_locks() {
        let mut p = Page {
            blocks: [
                Kind::Todo(false),
                Kind::Toggle(false),
                Kind::Todo(false),
                Kind::Todo(true),
                Kind::Todo(false),
                Kind::Todo(false),
            ]
            .into_iter()
            .map(|kind| Block {
                kind,
                ..Default::default()
            })
            .collect(),
            ..Default::default()
        };
        p.blocks[2].level = 1;
        let selected = Some(crate::selection::Selection {
            anchor: (5, 0),
            head: (1, 0),
        });
        assert!(p.toggle_tasks(0, selected));
        assert_eq!(p.blocks[1].kind, Kind::Toggle(false));
        assert_eq!(p.blocks[2].kind, Kind::Todo(false));
        assert_eq!(p.blocks[3].kind, Kind::Todo(true));
        assert_eq!(p.blocks[4].kind, Kind::Todo(true));
        assert_eq!(p.blocks[5].kind, Kind::Todo(false));
        assert!(p.toggle_tasks(4, selected));
        assert!(p.toggle_tasks(5, selected));
        assert_eq!(p.blocks[0].kind, Kind::Todo(false));
        assert_eq!(p.blocks[5].kind, Kind::Todo(true));
        p.locked = true;
        assert!(!p.toggle_tasks(5, None));
        assert_eq!(p.blocks[5].kind, Kind::Todo(true));
    }

    #[test]
    fn todo_continues_then_exits() {
        let mut p = Workspace::sample().pages.remove(0);
        let end = p.blocks[1].text.len();
        let i = p.split(1, end..end);
        assert_eq!(p.blocks[i].kind, Kind::Todo(false));
        assert_eq!(p.split(i, 0..0), i);
        assert_eq!(p.blocks[i].kind, Kind::Text);
    }
    #[test]
    fn adjacent_text_edits_preserve_structural_blocks() {
        for kind in [Kind::Breadcrumb, Kind::Contents, Kind::Equation] {
            let mut page = Page {
                blocks: vec![
                    Block::default(),
                    Block {
                        kind,
                        ..Default::default()
                    },
                    Block::default(),
                ]
                .into(),
                ..Default::default()
            };
            assert_eq!(page.join_next(1), None);
            assert_eq!(page.merge(3), None);
            assert_eq!(page.blocks.len(), 3);
            assert_eq!(page.blocks[1].kind, kind);
        }
    }
    #[test]
    fn outline_preference_round_trips_legacy_switches_and_auto() {
        for toc in [Some(true), Some(false), None] {
            let page = Page {
                toc,
                ..Default::default()
            };
            let data = serde_json::to_string(&page).unwrap();
            assert_eq!(data.contains("\"toc\""), toc.is_some());
            assert_eq!(serde_json::from_str::<Page>(&data).unwrap().toc, toc);
        }
    }
    #[test]
    fn merge_keeps_utf8_cursor_and_empty_body() {
        let mut p = Page {
            title: "示例".into(),
            blocks: vec![Block {
                text: "📝".into(),
                ..Default::default()
            }]
            .into(),
            ..Default::default()
        };
        assert_eq!(p.merge(1), Some((0, 6)));
        assert_eq!(p.title, "示例📝");
        assert_eq!(p.blocks.len(), 1);
    }
    #[test]
    fn multiline_paste_keeps_blank_lines_and_following_blocks() {
        let mut p = Workspace::sample().pages.remove(0);
        let next = p.blocks[2].text.clone();
        assert_eq!(p.paste_lines(1, "One\n\nThree\n", &Default::default()), 4);
        assert_eq!(p.blocks[3].text, "Three");
        assert_eq!(p.blocks[4].kind, Kind::Todo(false));
        assert!(p.blocks[4].text.is_empty());
        assert_eq!(p.blocks[5].text, next);
    }

    #[test]
    fn rich_text_survives_split_merge_and_multiline_paste() {
        use crate::rich_text::{Format, Marks};
        let mut page = Workspace::sample().pages.remove(0);
        let mut marks = Marks::default();
        marks.toggle(0..6, Format::Italic);
        page.paste_lines(0, "é🦀", &marks);
        page.split(0, 2..2);
        assert!(page.blocks[1].marks.active(0..4, Format::Italic));
        page.blocks[1].kind = Kind::Text;
        assert_eq!(page.merge(2), Some((1, 2)));
        assert_eq!(page.blocks[0].text, "é🦀");
        assert_eq!(page.blocks[0].marks, marks);
        marks.replace(2..2, 2, Marks::default());
        page.paste_lines(0, "é\n\n🦀", &marks);
        assert!(page.blocks[1].marks.is_empty());
        assert!(page.blocks[2].marks.active(0..4, Format::Italic));
    }
    #[test]
    fn trash_keeps_page_data_and_valid_tabs() {
        let mut w = Workspace::sample();
        let (tabs, active) = w.initial_tabs();
        assert_eq!(tabs[active], w.recent[0]);
        let first = w.recent[0];
        let name = w.pages[first].title.clone();
        for id in w.recent.clone() {
            w.trash(id);
        }
        assert_eq!(w.recent.len(), 1);
        assert!(w.search(&name).is_empty());
        w.restore(first);
        assert_eq!(w.search(&name), vec![first]);
    }
    #[test]
    fn duplicate_tabs_and_legacy_files_restore() {
        let mut w = Workspace::sample();
        w.tabs = vec![1, 1, 3];
        w.active_tab = Some(1);
        w.pinned = 1;
        let mut data = serde_json::to_value(&w).unwrap();
        let loaded: Workspace = serde_json::from_value(data.clone()).unwrap();
        assert_eq!(loaded.initial_tabs(), (vec![1, 1, 3], 1));
        assert_eq!(loaded.pinned, 1);
        for key in ["active_tab", "pinned", "groups", "active_group", "commands"] {
            data.as_object_mut().unwrap().remove(key);
        }
        let legacy: Workspace = serde_json::from_value(data).unwrap();
        let (tabs, active) = legacy.initial_tabs();
        assert_eq!(tabs[active], legacy.recent[0]);
        assert_eq!(legacy.pinned, 0);
    }
    #[test]
    fn first_launch_has_one_blank_page() {
        let path = std::env::temp_dir().join(format!("{}.json", uuid::Uuid::new_v4()));
        let ws = Workspace::read(&path).unwrap();
        assert_eq!(ws.pages.len(), 1);
        assert!(ws.pages[0].title.is_empty() && ws.pages[0].blocks[0].empty_placeholder());
        assert_eq!(ws.initial_tabs(), (vec![0], 0));
        assert!(ws.notion.is_empty());
    }

    #[test]
    fn storage_and_search() {
        let mut w = Workspace::sample();
        let path = std::env::temp_dir().join(format!("nori-test-{}.json", std::process::id()));
        w.write(&path).unwrap();
        w.visit(2);
        w.visit(2);
        w.write(&path).unwrap();
        let loaded = Workspace::read(&path).unwrap();
        assert_eq!(loaded.search("JOURNAL"), [2]);
        assert_eq!(loaded.recent, w.recent);
        fs::remove_file(path).unwrap();
    }
}

#[cfg(test)]
mod shortcut_tests {
    use super::{Block, Kind, Page};
    #[test]
    fn literal_transforms_and_continuation() {
        let mut p = Page {
            blocks: vec![Block::default(); 3].into(),
            ..Default::default()
        };
        for (key, kind) in [
            ("> ", Kind::Toggle(true)),
            ("[X] ", Kind::Todo(true)),
            ("#### ", Kind::Heading4),
            ("| ", Kind::Quote),
            ("---", Kind::Divider),
        ] {
            assert_eq!(p.shortcut(0, key), Some((kind, None)))
        }
        assert_eq!(p.shortcut(0, "１３。"), Some((Kind::Numbered, Some(13))));
        p.blocks[0].kind = Kind::Numbered;
        p.blocks[0].start_index = Some(13);
        p.blocks[1].kind = Kind::Numbered;
        assert_eq!(p.shortcut(2, "15) "), Some((Kind::Numbered, None)));
        assert_eq!(p.shortcut(2, "4. "), None);
        assert_eq!(p.shortcut(2, ". "), None);
    }
}
