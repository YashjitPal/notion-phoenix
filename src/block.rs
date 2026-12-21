//! Local block identity and block-level color operations.
use super::*;
use crate::{reference::*, rich_text::Format};
use serde::{Deserialize, Serialize};
use std::{
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BlockId(u64);
impl Default for BlockId {
    fn default() -> Self {
        // An index would invalidate links on reorder. Allocate once per block,
        // even for legacy workspaces and multiple inserts in one clock tick.
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64;
        let prev = NEXT
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |old| {
                Some(now.max(old + 1))
            })
            .unwrap();
        Self(now.max(prev + 1))
    }
}
impl BlockId {
    const PREFIX: &'static str = "nori://local/block/";
    pub fn link(self) -> String {
        format!("{}{:016x}", Self::PREFIX, self.0)
    }
    pub fn parse(value: &str) -> Option<Self> {
        let id = value.strip_prefix(Self::PREFIX)?;
        if id.len() != 16 || !id.bytes().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        u64::from_str_radix(id, 16).ok().map(Self)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "usize")]
pub struct Color(usize);
impl TryFrom<usize> for Color {
    type Error = &'static str;
    fn try_from(n: usize) -> Result<Self, Self::Error> {
        COLOR_NAMES
            .get(n)
            .map(|_| Self(n))
            .ok_or("Invalid block color")
    }
}

impl Color {
    const GROUP: usize = COLOR_NAMES.len() / 2;
    pub fn named(name: &str) -> Option<Self> {
        COLOR_NAMES.iter().position(|&v| v == name).map(Self)
    }
    pub fn label(self) -> &'static str {
        COLOR_NAMES[self.0]
    }
    pub fn background(self) -> bool {
        self.0 >= Self::GROUP
    }
    pub fn tint(self) -> Option<usize> {
        (self.0 % Self::GROUP).checked_sub(1)
    }
    pub fn foreground(self) -> Option<u32> {
        self.tint()
            .filter(|_| !self.background())
            .map(|index| BLOCK_TINTS[index].0)
    }
    pub fn fill(self) -> Option<u32> {
        self.tint()
            .filter(|_| self.background())
            .map(|index| TINTS[index].2)
    }
    pub fn format(self) -> Format {
        if self.background() {
            Format::Background(self.tint())
        } else {
            Format::Foreground(self.tint())
        }
    }
    pub fn from_format(format: Format) -> Option<Self> {
        let (base, index) = match format {
            Format::Background(i) => (Self::GROUP, i),
            Format::Foreground(i) => (0, i),
            _ => return None,
        };
        Some(Self(base + index.map_or(0, |i| i + 1)))
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct CalloutDefaults {
    icon: Option<String>,
    color: Option<Color>,
}

impl CalloutDefaults {
    pub fn initialize(&self, block: &mut Block) {
        if block.callout_icon.is_none() {
            block.callout_icon = Some(
                self.icon
                    .as_deref()
                    .unwrap_or(CALLOUT_DEFAULT_ICON)
                    .to_owned(),
            );
            block
                .color
                .get_or_insert(self.color.unwrap_or(Color(CALLOUT_DEFAULT_COLOR)));
        }
    }
}

impl Block {
    pub fn clear_callout(&mut self) {
        if self.callout_icon.take().is_some()
            && self.text.is_empty()
            && self.color == Some(Color(CALLOUT_DEFAULT_COLOR))
        {
            self.color = None;
        }
    }
    pub fn callout_symbol(&self) -> &str {
        self.callout_icon.as_deref().unwrap_or(CALLOUT_DEFAULT_ICON)
    }
}

impl Workspace {
    pub fn set_callout_icon(&mut self, page: usize, key: BlockId, icon: String) -> bool {
        let Some(page) = self.pages.get_mut(page).filter(|p| !p.locked && !p.trashed) else {
            return false;
        };
        let Some(block) = page
            .blocks
            .iter_mut()
            .find(|b| b.key == key && b.kind == Kind::Callout)
        else {
            return false;
        };
        if !icon.starts_with("file:") {
            self.callout_defaults.icon = Some(icon.clone());
        }
        block.callout_icon = Some(icon);
        page.mark_edited();
        true
    }
}

impl Workspace {
    pub fn locate(&self, key: BlockId) -> Option<(usize, usize)> {
        self.pages
            .iter()
            .enumerate()
            .filter(|(_, p)| !p.trashed)
            .find_map(|(page, p)| {
                p.blocks
                    .iter()
                    .position(|b| b.key == key)
                    .map(|i| (page, i))
            })
    }
    pub fn last_color(&self) -> Color {
        self.recent_colors
            .first()
            .copied()
            .unwrap_or(Color(DEFAULT_HIGHLIGHT))
    }
    pub fn remember_color(&mut self, color: Color) {
        if self.recent_colors.is_empty() {
            self.recent_colors.push(Color(DEFAULT_HIGHLIGHT));
        }
        self.recent_colors.retain(|c| *c != color);
        self.recent_colors.insert(0, color);
        self.recent_colors.truncate(COLOR_RECENT_LIMIT as usize);
    }
}

impl Block {
    pub fn toggle_open(&self) -> Option<bool> {
        match (self.kind, self.style) {
            (Kind::Toggle(open), _) => Some(open),
            (kind, crate::list::BlockStyle::ToggleHeading(open)) if kind.is_heading() => Some(open),
            _ => None,
        }
    }

    pub fn set_toggle_open(&mut self, open: bool) {
        if self.toggle_open().is_some() {
            if self.kind.is_heading() {
                self.style = crate::list::BlockStyle::ToggleHeading(open);
            } else {
                self.kind = Kind::Toggle(open);
            }
        }
    }

    pub(crate) fn empty_placeholder(&self) -> bool {
        self == &Self {
            key: self.key,
            ..Default::default()
        }
    }
}

impl Page {
    pub fn set_block_color(&mut self, index: usize, color: Color, repeat: bool) {
        if self.blocks[index].media_kind().is_some() {
            return;
        }
        if repeat {
            let old = &mut self.blocks[index].color;
            *old = if *old == Some(color) {
                None
            } else {
                Some(color)
            };
            return;
        }
        if !color.background() {
            // The text-color command clears both annotation channels and
            // nested block colors. Background changes keep text annotations.
            let end = self.tree_end(index);
            for b in &mut self.blocks[index..end] {
                if b.kind == Kind::Page {
                    continue;
                }
                b.marks.clear_colors();
                b.color = None;
                if let Some(table) = &mut b.table {
                    for cell in table.rows.iter_mut().flatten() {
                        cell.marks.clear_colors();
                    }
                }
            }
        }
        self.blocks[index].color = Some(color);
    }
    pub fn reveal_block(&mut self, i: usize) {
        let mut level = self.blocks[i].level;
        for b in self.blocks[..i].iter_mut().rev() {
            if level == 0 {
                break;
            }
            if b.level < level {
                b.set_toggle_open(true);
                level = b.level;
            }
        }
    }
}

impl Nori {
    pub(crate) fn set_block_color(
        &mut self,
        field: usize,
        color: Color,
        repeat: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if field == 0
            || self.page().locked
            || self
                .page()
                .blocks
                .get(field - 1)
                .is_none_or(|b| !colorable(b.kind) || b.media_kind().is_some())
        {
            return;
        }
        let selection = self.fields[field].read(cx).selected_range.clone();
        self.editor_state.previous = Some((field, selection.clone()));
        if !repeat {
            self.workspace.remember_color(color);
        }
        self.page_mut().set_block_color(field - 1, color, repeat);
        let changed = &self.page().blocks[field - 1];
        if changed.kind == Kind::Callout
            && let Some(color) = changed.color
        {
            self.workspace.callout_defaults.color = Some(color);
        }
        self.page_mut().mark_edited();
        self.popup = None;
        self.save(cx);
        self.rebuild(w, cx);
        self.focus_field(field, selection.end, w, cx);
    }
    pub(crate) fn copy_block_link(&mut self, i: usize, w: &mut Window, cx: &mut Context<Self>) {
        let Some(block) = self.page().blocks.get(i) else {
            return;
        };
        let link = block.key.link();
        // Persist newly assigned identifiers before exporting the reference.
        self.save(cx);
        if self.error.is_some() {
            return;
        }
        crate::clipboard::write(cx, ClipboardItem::new_string(link));
        if self.popup.take().is_some() {
            self.focus.focus(w, cx);
        }
        self.toasts.post("Local block link copied");
        cx.notify()
    }
    pub(crate) fn visit_block(
        &mut self,
        key: BlockId,
        new_tab: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((id, index)) = self.workspace.locate(key) else {
            self.toasts.post("Block not found");
            cx.notify();
            return;
        };
        self.workspace.pages[id].reveal_block(index);
        self.open(id, new_tab, w, cx);
        self.scroll.scroll_to_item(index + 2);
        self.editor_state.halo = Some(key);
        let timer = cx
            .background_executor()
            .timer(Duration::from_millis(BLOCK_HALO_MS as u64));
        self.editor_state.clear_halo = Some(cx.spawn(async move |weak, cx| {
            timer.await;
            let _ = weak.update(cx, |s, cx| {
                s.editor_state.halo = None;
                cx.notify()
            });
        }));
    }
    pub(crate) fn open_result(
        &mut self,
        id: usize,
        new_tab: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(key) = BlockId::parse(self.query.read(cx).content.trim()) {
            self.visit_block(key, new_tab, w, cx)
        } else {
            self.open(id, new_tab, w, cx)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Block, BlockId, Color, Format, Page, Workspace};
    use crate::{
        editor::{editor_command, valid_link},
        workspace::Kind,
    };
    #[test]
    fn legacy_callout_and_explicit_removal_round_trip() {
        let mut ws = Workspace::sample();
        ws.pages[0].blocks = vec![
            Block {
                kind: Kind::Callout,
                ..Default::default()
            },
            Block {
                kind: Kind::Callout,
                color: Color::named("Red text"),
                ..Default::default()
            },
            Block {
                kind: Kind::Callout,
                callout_icon: Some(String::new()),
                ..Default::default()
            },
        ]
        .into();
        let path =
            std::env::temp_dir().join(format!("nori-legacy-callout-{}.json", std::process::id()));
        let mut data = serde_json::to_value(ws).unwrap();
        data.as_object_mut().unwrap().remove("callout_defaults");
        std::fs::write(&path, serde_json::to_vec(&data).unwrap()).unwrap();
        let restored = Workspace::read(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        let blocks = &restored.pages[0].blocks;
        assert_eq!(
            blocks[0].callout_icon.as_deref(),
            Some(super::CALLOUT_DEFAULT_ICON)
        );
        assert_eq!(blocks[0].color, Color::named("Gray background"));
        assert_eq!(blocks[1].color, Color::named("Red text"));
        assert!(blocks[2].callout_symbol().is_empty() && blocks[2].color.is_none());
    }

    #[test]
    fn icon_edits_follow_reordering_and_reject_stale_targets() {
        let mut ws = Workspace::sample();
        let id = ws.add_child(0, None, "Note".into());
        ws.pages[id].blocks[0].kind = Kind::Callout;
        let key = ws.pages[id].blocks[0].key;
        ws.pages[id].tree_action(0, 0, "duplicate");
        ws.pages[id].tree_action(0, 0, "moveDown");
        assert!(ws.set_callout_icon(id, key, "icon:star".into()));
        assert!(ws.set_callout_icon(id, key, "file:local.png".into()));
        ws.pages[id].normalize_with_defaults(Some(&ws.callout_defaults));
        assert_eq!(ws.pages[id].blocks[1].callout_symbol(), "file:local.png");
        assert_eq!(ws.pages[id].blocks[0].callout_symbol(), "icon:star");
        ws.pages[id].locked = true;
        assert!(!ws.set_callout_icon(id, key, String::new()));
        ws.pages[id].locked = false;
        ws.pages[id].trashed = true;
        assert!(!ws.set_callout_icon(id, key, String::new()));
        ws.pages[id].trashed = false;
        ws.pages[id].blocks[1].kind = Kind::Text;
        assert!(!ws.set_callout_icon(id, key, String::new()));
        ws.pages[id].blocks.pop();
        assert!(!ws.set_callout_icon(id, key, String::new()));
        assert_eq!(ws.callout_defaults.icon.as_deref(), Some("icon:star"));
    }

    #[test]
    fn local_links_track_identity() {
        let mut w = Workspace::sample();
        let source = w.add_child(0, None, "source".into());
        let dest = w.add_child(0, None, "dest".into());
        w.pages[source].blocks[0].text = "alpha".into();
        let key = w.pages[source].blocks[0].key;
        assert!(valid_link(&key.link()));
        assert_eq!(BlockId::parse(&key.link()), Some(key));
        assert!(!valid_link(&format!("{}x", key.link())));
        assert_eq!(
            editor_command(
                "l",
                gpui::Modifiers {
                    alt: true,
                    shift: true,
                    ..Default::default()
                }
            ),
            Some("copyLinkToBlock")
        );
        w.pages[source].tree_action(0, 0, "duplicate");
        assert_ne!(w.pages[source].blocks[1].key, key);
        w.pages[source].tree_action(0, 0, "moveDown");
        assert_eq!(w.locate(key), Some((source, 1)));
        assert!(w.move_blocks(source, 1, 1, dest));
        assert_eq!(w.locate(key), Some((dest, 0)));
        let copy = w.duplicate_tree(dest);
        assert_ne!(w.pages[copy].blocks[0].key, key);
        w.trash(dest);
        assert_eq!(w.locate(key), None);
        w.restore(dest);
        assert_eq!(w.locate(key), Some((dest, 0)));
        let rebuilt: Workspace = serde_json::from_slice(&serde_json::to_vec(&w).unwrap()).unwrap();
        assert_eq!(rebuilt.locate(key), Some((dest, 0)));
    }
    #[test]
    fn palette_persistence_and_resets() {
        let mut w = Workspace::sample();
        assert_eq!(w.last_color().label(), "Yellow background");
        for name in [
            "Red text",
            "Green text",
            "Blue background",
            "Purple background",
            "Orange text",
            "Pink text",
            "Green text",
        ] {
            let c = Color::named(name).unwrap();
            w.remember_color(c);
            assert_eq!(Color::from_format(c.format()), Some(c));
        }
        assert_eq!(w.recent_colors.len(), 5);
        assert_eq!(w.last_color().label(), "Green text");
        assert!(serde_json::from_str::<Color>("20").is_err());
        let mut page = Page {
            blocks: vec![
                Block {
                    kind: Kind::Toggle(false),
                    ..Default::default()
                },
                Block {
                    text: "hi".into(),
                    level: 1,
                    color: Some(w.last_color()),
                    ..Default::default()
                },
                Block {
                    color: Some(w.last_color()),
                    ..Default::default()
                },
            ]
            .into(),
            ..Default::default()
        };
        page.blocks[1].marks.apply(0..2, |style| {
            style.bold = true;
            style.threads.push(3);
            style.color = Some(2);
            style.background = Some(6);
        });
        page.set_block_color(0, Color::named("Blue background").unwrap(), false);
        assert!(
            page.blocks[1]
                .marks
                .active(0..2, Format::Foreground(Some(2)))
        );
        page.set_block_color(0, Color::named("Orange text").unwrap(), false);
        let style = page.blocks[1].marks.style_at(0);
        assert!(
            style.bold
                && style.threads == [3]
                && style.color.is_none()
                && style.background.is_none()
        );
        assert!(page.blocks[1].color.is_none() && page.blocks[2].color.is_some());
        page.set_block_color(0, Color::named("Orange text").unwrap(), true);
        assert!(page.blocks[0].color.is_none());
        page.reveal_block(1);
        assert_eq!(page.blocks[0].kind, Kind::Toggle(true));
    }
}
