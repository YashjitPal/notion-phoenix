//! Page blocks own their target. Link-to-page blocks only refer to a target.
//! Page IDs are append-only workspace indexes, including while in Trash.
use super::*;
use crate::reference::*;
use std::collections::{HashMap, HashSet};

#[derive(Copy, Clone, PartialEq)]
pub enum Destination {
    Move(usize),
    Blocks(usize, usize),
    Link(usize),
}

pub type RowKey = (usize, usize, usize);
pub struct PageUi {
    pub expanded: HashSet<RowKey>,
    pub hover: Option<RowKey>,
    pub fades: HashMap<RowKey, Tween>,
    pub turns: HashMap<RowKey, Tween>,
    pub input: Entity<TextInput>,
}

impl PageUi {
    pub fn new(w: &mut Window, cx: &mut Context<Nori>) -> Self {
        let input = cx.new(|cx| TextInput::new(String::new(), "", true, cx));
        cx.subscribe_in(&input, w, |s, _, event, w, cx| {
            if matches!(s.popup, Some(Popup::Mention(_))) && s.mentions.creating {
                if matches!(event, Edit::Change) {
                    s.filter_parents(cx);
                }
                return;
            }
            if matches!(
                s.popup,
                Some(Popup::Icons | Popup::CalloutIcon(..) | Popup::Reaction)
            ) || s.workspace_picker()
            {
                s.header_input(event, w, cx);
                return;
            }
            if let Some(Popup::PageList(kind)) = s.popup {
                s.flyout_input(kind, event, w, cx);
                return;
            }
            if let Some(Popup::Sidebar(menu)) = s.popup {
                s.sidebar_input(menu, event, w, cx);
                return;
            }
            if !matches!(
                s.popup,
                Some(Popup::Rename(_) | Popup::Destination(_) | Popup::Language(_))
            ) {
                return;
            }
            match event {
                Edit::Submit => s.submit_page_input(w, cx),
                Edit::Change => {
                    s.selected = 0;
                    s.results_scroll.scroll_to_item(0);
                    cx.notify()
                }
                Edit::Step(dir) => {
                    let len = s.destinations(cx).len();
                    if len > 0 {
                        s.selected = (s.selected as isize + dir).rem_euclid(len as isize) as usize;
                        s.results_scroll.scroll_to_item(s.selected);
                        cx.notify();
                    }
                }
                _ => {}
            }
        })
        .detach();
        Self {
            expanded: Default::default(),
            hover: None,
            fades: Default::default(),
            turns: Default::default(),
            input,
        }
    }
}
impl Page {
    pub fn children(&self) -> impl Iterator<Item = usize> + '_ {
        self.blocks
            .iter()
            .filter(|b| b.kind == Kind::Page)
            .filter_map(|b| b.target)
    }
    fn attach(&mut self, id: usize, at: usize, level: u16) {
        let block = Block {
            kind: Kind::Page,
            target: Some(id),
            level,
            ..Default::default()
        };
        self.blocks.insert(at.min(self.blocks.len()), block);
        self.normalize_levels();
        self.mark_edited();
    }
}
impl Workspace {
    pub fn live(&self, id: usize) -> bool {
        self.pages.get(id).is_some_and(|p| !p.trashed)
    }
    pub fn parent_of(&self, id: usize) -> Option<usize> {
        self.pages
            .iter()
            .position(|page| page.children().any(|i| i == id))
    }
    pub fn page_path(&self, id: usize) -> String {
        std::iter::once(PRIVATE_ROOT)
            .chain(self.ancestors(id).into_iter().map(|p| self.pages[p].name()))
            .collect::<Vec<_>>()
            .join(" / ")
    }
    pub fn visible_text<'a>(&'a self, b: &'a Block) -> std::borrow::Cow<'a, str> {
        if let Some(t) = &b.table {
            return t.tsv(t.all(0)).into();
        }
        if let Some(crate::notion::Presentation::Card { kind, remote, .. }) = &b.presentation
            && kind == "child_page"
        {
            if let Some(id) = self.local_target(remote) {
                return self.pages[id].name().into();
            }
            return if b.text.trim().is_empty() {
                "New page".into()
            } else {
                b.text.as_str().into()
            };
        }
        if let Some(crate::notion::Presentation::Card { kind, label, .. }) = &b.presentation
            && (b.text == "[unsupported]" || b.text.is_empty())
        {
            if !label.is_empty() {
                return label.as_str().into();
            }
            return match kind.as_str() {
                "button" => "Button in Notion".into(),
                "unsupported" => "Open in Notion".into(),
                other => other.replace('_', " ").into(),
            };
        }
        b.target.and_then(|id| self.pages.get(id)).map_or_else(
            || b.marks.render_text(&b.text, Some(self)),
            |page| page.name().into(),
        )
    }
    pub fn roots(&self) -> Vec<usize> {
        let owned: HashSet<_> = self.pages.iter().flat_map(Page::children).collect();
        (0..self.pages.len())
            .filter(|i| self.live(*i) && !owned.contains(i))
            .collect()
    }
    pub fn ancestors(&self, mut id: usize) -> Vec<usize> {
        let mut result = vec![];
        while let Some(parent) = self.parent_of(id) {
            if result.len() >= self.pages.len() {
                break;
            }
            result.push(parent);
            id = parent;
        }
        result.reverse();
        result
    }
    pub fn valid_structure(&self) -> bool {
        let mut parent = vec![None; self.pages.len()];
        for (i, p) in self.pages.iter().enumerate() {
            for b in &p.blocks {
                if b.kind.is_page() != b.target.is_some() {
                    return false;
                }
                if let Some(t) = b.target {
                    if t >= parent.len() {
                        return false;
                    }
                    if b.kind == Kind::Page
                        && (parent[t].replace(i).is_some() || p.trashed != self.pages[t].trashed)
                    {
                        return false;
                    }
                }
            }
        }
        let mut done = vec![false; parent.len()];
        for i in 0..parent.len() {
            if done[i] {
                continue;
            }
            let mut path = vec![];
            let mut j = Some(i);
            while let Some(t) = j {
                if done[t] {
                    break;
                }
                if path.len() >= parent.len() {
                    return false;
                }
                path.push(t);
                j = parent[t];
            }
            for k in path {
                done[k] = true
            }
        }
        true
    }
    pub fn subtree(&self, id: usize) -> Vec<usize> {
        let mut stack = vec![id];
        let mut result = Vec::new();
        let mut seen = HashSet::new();
        while let Some(i) = stack.pop() {
            if seen.insert(i) {
                result.push(i);
                stack.extend(self.pages[i].children());
            }
        }
        result
    }
    fn detach(&mut self, id: usize) -> Option<(usize, usize, u16)> {
        let owner = self.parent_of(id)?;
        let p = &mut self.pages[owner];
        let at = p
            .blocks
            .iter()
            .position(|b| b.kind == Kind::Page && b.target == Some(id))?;
        let level = p.blocks.remove(at).level;
        if p.blocks.is_empty() {
            p.blocks.push(Block::default())
        }
        p.mark_edited();
        Some((owner, at, level))
    }
    pub fn add_child(&mut self, parent: usize, slot: Option<usize>, title: String) -> usize {
        let id = self.pages.len();
        self.pages.push(Page {
            created: Some(crate::workspace::now()),
            title,
            blocks: vec![Block::default()],
            ..Default::default()
        });
        let p = &mut self.pages[parent];
        if let Some(i) = slot {
            let level = p.blocks[i].level;
            p.blocks[i] = Block {
                key: p.blocks[i].key,
                kind: Kind::Page,
                target: Some(id),
                level,
                ..Default::default()
            };
            p.normalize_levels();
            p.mark_edited();
        } else {
            let at = p.blocks.len();
            p.attach(id, at, 0);
        }
        id
    }
    pub fn movable(&self, id: usize) -> bool {
        self.live(id)
            && self
                .parent_of(id)
                .is_none_or(|owner| !self.pages[owner].locked)
    }
    pub fn move_page(&mut self, id: usize, parent: Option<usize>) -> bool {
        if !self.movable(id) || self.parent_of(id) == parent {
            return false;
        }
        if let Some(dest) = parent
            && (!self.live(dest) || self.pages[dest].locked || self.subtree(id).contains(&dest))
        {
            return false;
        }
        self.detach(id);
        if let Some(dest) = parent {
            let p = &mut self.pages[dest];
            p.attach(id, p.blocks.len(), 0);
        }
        self.pages[id].mark_edited();
        true
    }
    // Block selections carry their descendants, including embedded page ownership.
    fn block_end(&self, from: usize, start: usize, last: usize) -> Option<usize> {
        let page = self.pages.get(from)?;
        if page.locked || start > last || last >= page.blocks.len() {
            return None;
        }
        let level = page.blocks[start].level;
        if page.blocks[start..=last].iter().any(|b| b.level < level) {
            return None;
        }
        Some(
            (last + 1..page.blocks.len())
                .find(|&i| page.blocks[i].level <= level)
                .unwrap_or(page.blocks.len()),
        )
    }
    pub fn block_destinations_excluded(
        &self,
        from: usize,
        start: usize,
        last: usize,
    ) -> HashSet<usize> {
        let mut exclude = HashSet::from([from]);
        if let Some(end) = self.block_end(from, start, last) {
            for b in &self.pages[from].blocks[start..end] {
                if b.kind == Kind::Page
                    && let Some(id) = b.target
                {
                    exclude.extend(self.subtree(id));
                }
            }
        }
        exclude
    }
    pub fn move_blocks(&mut self, from: usize, start: usize, last: usize, to: usize) -> bool {
        let Some(end) = self.block_end(from, start, last) else {
            return false;
        };
        if !self.live(from)
            || !self.live(to)
            || self.pages[to].locked
            || self
                .block_destinations_excluded(from, start, last)
                .contains(&to)
        {
            return false;
        }
        let source = &mut self.pages[from];
        let level = source.blocks[start].level;
        let mut moved = source.blocks.drain(start..end).collect::<Vec<_>>();
        if source.blocks.is_empty() {
            source.blocks.push(Block::default())
        }
        source.mark_edited();
        for b in &mut moved {
            b.level -= level
        }
        let dest = &mut self.pages[to];
        if dest.blocks.len() == 1 && dest.blocks[0].empty_placeholder() {
            dest.blocks.clear()
        }
        dest.blocks.extend(moved);
        dest.mark_edited();
        true
    }
    pub fn duplicate_tree(&mut self, id: usize) -> usize {
        self.copy_tree(id, true)
    }
    fn copy_tree(&mut self, id: usize, attach: bool) -> usize {
        let ids = self.subtree(id);
        let mapping: HashMap<_, _> = ids
            .iter()
            .enumerate()
            .map(|(i, &old)| (old, self.pages.len() + i))
            .collect();
        let root = mapping[&id];
        let parent = self.parent_of(id);
        for old in ids {
            let mut p = self.pages[old].clone();
            if old == id {
                p.title = format!("{} (copy)", p.name());
            }
            p.created = Some(crate::workspace::now());
            p.locked = false;
            p.favorite = false;
            p.mark_edited();
            for b in &mut p.blocks {
                b.key = Default::default();
                b.detach_threads();
                if let Some(&new_id) = b.target.and_then(|target| mapping.get(&target)) {
                    b.target = Some(new_id);
                }
            }
            self.pages.push(p)
        }
        if let Some(i) = parent.filter(|&i| attach && !self.pages[i].locked) {
            let p = &mut self.pages[i];
            let at = p
                .blocks
                .iter()
                .position(|b| b.kind == Kind::Page && b.target == Some(id))
                .unwrap();
            p.attach(root, at + 1, p.blocks[at].level);
        }
        root
    }
    pub fn trash(&mut self, id: usize) -> usize {
        let parent = self.detach(id);
        self.pages[id].trash_parent = parent;
        for p in self.subtree(id) {
            self.pages[p].trashed = true;
        }
        self.recent.retain(|&i| !self.pages[i].trashed);
        if self.recent.is_empty() {
            if let Some(i) = self.pages.iter().position(|p| !p.trashed) {
                self.recent.push(i);
            } else {
                self.recent.push(self.pages.len());
                self.pages.push(Page {
                    created: Some(crate::workspace::now()),
                    blocks: vec![Block::default()],
                    ..Default::default()
                });
            }
        }
        self.recent[0]
    }
    pub fn restore(&mut self, id: usize) {
        if !self.pages[id].trashed || self.pages[id].purged {
            return;
        }
        let root = self.ancestors(id).first().copied().unwrap_or(id);
        for p in self.subtree(root) {
            self.pages[p].trashed = false;
        }
        if let Some((parent, at, level)) = self.pages[root].trash_parent.take()
            && self.live(parent)
            && !self.pages[parent].locked
            && !self.subtree(root).contains(&parent)
        {
            self.pages[parent].attach(root, at, level);
        }
        self.visit(id);
    }
}

impl Nori {
    // Avoid replaying a patch from before a reparent or a background rename.
    pub(crate) fn invalidate_external_changes(&mut self, cx: &App) {
        let id = self.id();
        let previous = self.shared.read(cx);
        self.editor_state.history.retain(|&i, _| {
            i == id
                || previous
                    .pages
                    .get(i)
                    .zip(self.workspace.pages.get(i))
                    .is_some_and(|(a, b)| a.title == b.title && a.blocks == b.blocks)
        });
    }
    pub(crate) fn open_row(
        &mut self,
        id: usize,
        recent: bool,
        point: Point<Pixels>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.workspace.live(id) {
            return;
        }
        self.menu_anchor = point;
        self.show(Popup::Row(id, recent), w, cx)
    }
    pub(crate) fn open_page_input(&mut self, popup: Popup, w: &mut Window, cx: &mut Context<Self>) {
        let (value, hint) = match popup {
            Popup::Language(_) => (String::new(), LANG_HINT),
            Popup::Rename(i) => (self.workspace.pages[i].title.clone(), "New page"),
            Popup::Destination(Destination::Move(_) | Destination::Blocks(..)) => {
                (String::new(), "Move to")
            }
            Popup::Destination(Destination::Link(_)) => (String::new(), PAGE_LINK_HINT),
            _ => return,
        };
        self.show(popup, w, cx);
        self.page_ui.input.update(cx, |f, cx| {
            f.menu_filter = false;
            f.placeholder(hint);
            let len = value.len();
            f.set(value, w, cx);
            f.select(0..len, w, cx)
        });
    }
    pub(crate) fn destinations(&self, cx: &App) -> Vec<Option<usize>> {
        if matches!(self.popup, Some(Popup::Language(_))) {
            let q = self.page_ui.input.read(cx).content.trim().to_lowercase();
            return LANGUAGES
                .iter()
                .enumerate()
                .filter_map(|(i, name)| name.to_lowercase().contains(&q).then_some(Some(i)))
                .collect();
        }
        let Some(Popup::Destination(mode)) = self.popup else {
            return vec![];
        };
        let q = self.page_ui.input.read(cx).content.trim().to_lowercase();
        let moving = match mode {
            Destination::Move(i) => Some(i),
            Destination::Link(_) | Destination::Blocks(..) => None,
        };
        let mut result = Vec::new();
        let parent = moving.and_then(|i| self.workspace.parent_of(i));
        if parent.is_some() && PRIVATE_ROOT.to_lowercase().contains(&q) {
            result.push(None)
        }
        let exclude: HashSet<_> = match mode {
            Destination::Blocks(first, last) => {
                self.workspace
                    .block_destinations_excluded(self.id(), first, last)
            }
            _ => moving
                .map(|i| self.workspace.subtree(i))
                .unwrap_or_default()
                .into_iter()
                .collect(),
        };
        for i in self.workspace.search(&q) {
            let p = &self.workspace.pages[i];
            if !p.name().to_lowercase().contains(&q)
                || exclude.contains(&i)
                || parent == Some(i)
                || !matches!(mode, Destination::Link(_)) && p.locked
            {
                continue;
            }
            result.push(Some(i));
        }
        result
    }
    pub(crate) fn submit_page_input(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        match self.popup {
            Some(Popup::Rename(i)) if self.workspace.live(i) && !self.workspace.pages[i].locked => {
                let value = self.page_ui.input.read(cx).content.trim().to_owned();
                let p = &mut self.workspace.pages[i];
                p.title = value;
                p.mark_edited();
                self.popup = None;
                if self.id() == i {
                    self.rebuild(w, cx)
                }
                self.focus.focus(w, cx);
                self.save(cx)
            }
            Some(Popup::Language(i)) => {
                if let Some(&Some(index)) = self.destinations(cx).get(self.selected) {
                    self.set_code_option(i, Some(LANGUAGES[index]), w, cx)
                }
            }
            Some(Popup::Destination(mode)) => {
                if let Some(&target) = self.destinations(cx).get(self.selected) {
                    self.choose_destination(mode, target, w, cx);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn choose_destination(
        &mut self,
        mode: Destination,
        target: Option<usize>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match mode {
            Destination::Blocks(first, last) => {
                let Some(to) = target else { return };
                if !self.workspace.move_blocks(self.id(), first, last, to) {
                    return;
                }
                self.editor_state.history.remove(&self.id());
                self.editor_state.replay = true;
                self.toasts.post("Moved to page");
            }
            Destination::Move(id) => {
                if !self.workspace.move_page(id, target) {
                    return;
                }
                if let Some(parent) = target {
                    self.reveal_path(parent);
                }
                self.reveal_path(id);
            }
            Destination::Link(index) => {
                let Some(t) = target.filter(|&t| self.workspace.live(t)) else {
                    return;
                };
                if self.page().locked || index >= self.page().blocks.len() {
                    return;
                }
                let index = self.page_mut().command_slot(index);
                let row = &mut self.page_mut().blocks[index];
                *row = Block {
                    level: row.level,
                    target: Some(t),
                    kind: Kind::PageLink,
                    ..Default::default()
                };
                self.page_mut().mark_edited()
            }
        }
        self.finish_page_action(w, cx);
    }
    pub(crate) fn reveal_path(&mut self, id: usize) {
        let path = self.workspace.ancestors(id);
        if let Some(&root) = path.first() {
            self.workspace
                .navigation
                .current_mut()
                .set_open(crate::navigation::Section::Private, true);
            for parent in path {
                self.page_ui.expanded.insert((2, root, parent));
            }
        }
    }
    fn finish_page_action(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.popup = None;
        self.validate_tabs();
        let id = self.id();
        if self.shared.read(cx).pages.get(id) != Some(self.page())
            || self.fields.len() != self.page().blocks.len() + 1
        {
            self.rebuild(w, cx);
        }
        self.focus.focus(w, cx);
        self.save(cx)
    }
    // Notion creates its own child_page block when POST /pages succeeds.
    // Keep that relation in the queue until we can fetch the server's block.
    pub(crate) fn create_child_page(
        &mut self,
        parent: usize,
        slot: Option<usize>,
        title: String,
        cx: &App,
    ) -> Option<usize> {
        let Some(bot) = Self::workspace_bot(cx) else {
            return Some(self.workspace.add_child(parent, slot, title));
        };
        let linked = self
            .workspace
            .notion
            .get(&parent)
            .is_some_and(|l| l.bot == bot && l.database.is_none());
        let queued = self
            .workspace
            .pending_pages
            .get(&parent)
            .is_some_and(|p| p.bot == bot);
        if !linked && !queued {
            self.toasts
                .post("Choose a linked parent or send this page to Notion first.");
            return None;
        }
        if let Some(i) = slot
            && self.workspace.pages[parent].blocks[i].text.starts_with('/')
        {
            let page = &mut self.workspace.pages[parent];
            let key = page.blocks[i].key;
            page.blocks[i] = Block {
                key,
                ..Default::default()
            };
            page.mark_edited();
        }
        let id = self.workspace.pages.len();
        self.workspace.pages.push(Page {
            created: Some(crate::workspace::now()),
            title,
            blocks: vec![Block::default()],
            ..Default::default()
        });
        self.workspace
            .queue_destination(id, bot, Some(parent), true);
        Some(id)
    }

    pub(crate) fn duplicate_page(&mut self, id: usize, cx: &App) -> usize {
        let Some(bot) = Self::workspace_bot(cx) else {
            return self.workspace.duplicate_tree(id);
        };
        let first = self.workspace.pages.len();
        // Never attach a local-only block to a synced page. The remote parent
        // receives the new child automatically after creation.
        let root = self.workspace.copy_tree(id, false);
        let owner = self.workspace.notion.get(&id).and_then(|link| {
            self.workspace.notion.iter().find_map(|(&i, l)| {
                (l.bot == bot && l.children.contains(&link.remote) && self.workspace.live(i))
                    .then_some(i)
            })
        });
        let mut destinations = vec![(root, owner)];
        for i in first..self.workspace.pages.len() {
            let page = &mut self.workspace.pages[i];
            destinations.extend(
                page.children()
                    .filter(|&child| child >= first)
                    .map(|child| (child, Some(i))),
            );
            page.blocks.retain(|b| b.kind != Kind::Page);
            if page.blocks.is_empty() {
                page.blocks.push(Block::default());
            }
        }
        for (page, owner) in destinations {
            self.workspace
                .queue_destination(page, bot.clone(), owner, true);
        }
        root
    }

    pub(crate) fn new_child(
        &mut self,
        parent: usize,
        slot: Option<usize>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.workspace.live(parent) || self.workspace.pages[parent].locked {
            return;
        }
        let title = slot
            .map(|i| self.workspace.pages[parent].blocks[i].text.clone())
            .filter(|s| !s.starts_with('/'))
            .unwrap_or_default();
        let Some(id) = self.create_child_page(parent, slot, title, cx) else {
            return;
        };
        self.reveal_path(id);
        self.open(id, false, w, cx);
        self.focus_field(0, usize::MAX, w, cx)
    }
    pub(crate) fn row_actions(
        &self,
        id: usize,
        recent: bool,
    ) -> Vec<(&'static str, &'static str, &'static str, &'static str)> {
        let p = &self.workspace.pages[id];
        TREE_ACTIONS
            .iter()
            .copied()
            .filter(|(_, cmd, _, _)| match *cmd {
                "addtoFavorites" => !p.favorite,
                "removefromFavorites" => p.favorite,
                "removeFromRecents" => recent,
                "rename" => !p.locked,
                "moveToTrash" => !p.locked && self.workspace.movable(id),
                "moveTo" => self.workspace.movable(id),
                _ => true,
            })
            .collect()
    }
    pub(crate) fn row_action(
        &mut self,
        id: usize,
        cmd: &str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.popup = None;
        if !self.workspace.live(id) {
            return;
        }
        match cmd {
            "addtoFavorites" | "removefromFavorites" => {
                self.workspace.pages[id].favorite = cmd == "addtoFavorites"
            }
            "removeFromRecents" => {
                self.workspace.recent.retain(|&i| i != id);
            }
            "rename" => return self.open_page_input(Popup::Rename(id), w, cx),
            "moveTo" => {
                return self.open_page_input(Popup::Destination(Destination::Move(id)), w, cx);
            }
            "moveToTrash" => {
                let affected = self.workspace.subtree(id).contains(&self.id());
                self.trash_page(id, cx);
                self.validate_tabs();
                if affected {
                    self.activate(w, cx);
                    self.toasts.post("Moved to Trash");
                    return;
                }
                self.toasts.post("Moved to Trash");
            }
            "duplicate" => {
                let copy = self.duplicate_page(id, cx);
                self.reveal_path(copy);
                return self.open(copy, false, w, cx);
            }
            "openInNewTab" => return self.open(id, true, w, cx),
            "openInNewWindow" => {
                open_desktop(
                    self.shared.clone(),
                    self.file.clone(),
                    Some(Tab {
                        id,
                        ..Default::default()
                    }),
                    cx,
                )
                .detach_and_log_err(cx);
                cx.notify();
                return;
            }
            "copyLinkNavigableType" => {
                crate::clipboard::write(
                    cx,
                    ClipboardItem::new_string(format!("nori://local/page/{id}")),
                );
                self.toasts.post("Local page link copied");
                cx.notify();
                return;
            }
            _ => return,
        }
        self.finish_page_action(w, cx);
    }
    pub(crate) fn set_code_option(
        &mut self,
        i: usize,
        language: Option<&str>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.page().locked {
            return;
        }
        let Some(code) = self
            .page_mut()
            .blocks
            .get_mut(i)
            .and_then(|b| b.code.as_mut())
        else {
            return;
        };
        if let Some(lang) = language {
            code.language = lang.to_owned()
        } else {
            code.wrap = !code.wrap
        }
        let code = code.clone();
        self.workspace.code_preferences = code.clone();
        self.fields[i + 1].update(cx, |f, cx| {
            f.code = Some(code);
            f.focus_handle(cx).focus(w, cx);
            cx.notify()
        });
        self.popup = None;
        self.page_mut().mark_edited();
        self.save(cx)
    }
    pub(crate) fn page_keys(
        &mut self,
        e: &KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = e.keystroke.key.as_str();
        let command = crate::editor::editor_command(key, e.keystroke.modifiers);
        if self.presentation.is_some() {
            return false;
        }
        match self.popup {
            Some(Popup::Row(id, recent)) => {
                let list = self.row_actions(id, recent);
                match key {
                    "up" | "down" => {
                        let n = list.len();
                        self.selected = (self.selected + if key == "up" { n - 1 } else { 1 }) % n;
                        let separators = list
                            .windows(2)
                            .take(self.selected)
                            .filter(|pair| pair[0].0 != pair[1].0)
                            .count();
                        self.results_scroll
                            .scroll_to_item(self.selected + separators);
                    }
                    "enter" => {
                        if let Some(row) = list.get(self.selected) {
                            self.row_action(id, row.1, w, cx)
                        }
                    }
                    "escape" => self.popup = None,
                    _ => return false,
                }
            }
            Some(Popup::Ancestors) if matches!(key, "up" | "down" | "enter") => {
                let path = self.workspace.ancestors(self.id());
                let n = path.len().saturating_sub(2);
                if n == 0 {
                    self.popup = None;
                } else if key == "enter" {
                    self.open(
                        path[1 + self.selected.min(n - 1)],
                        e.keystroke.modifiers.control,
                        w,
                        cx,
                    );
                } else {
                    self.selected = (self.selected + if key == "up" { n - 1 } else { 1 }) % n;
                    self.results_scroll.scroll_to_item(self.selected);
                }
            }
            Some(
                Popup::Rename(_) | Popup::Destination(_) | Popup::Ancestors | Popup::Language(_),
            ) if key == "escape" => {
                self.popup = None;
                self.focus.focus(w, cx);
            }
            Some(Popup::Search | Popup::NewTab)
                if command == Some("copyLinkToPageInCommandSearch") =>
            {
                if let Some(&id) = self.results(cx).get(self.selected) {
                    crate::clipboard::write(
                        cx,
                        ClipboardItem::new_string(format!("nori://local/page/{id}")),
                    );
                    self.toasts.post("Local page link copied")
                }
            }
            None if command == Some("toggleFavorite") => self.toggle_favorite(cx),
            None if command == Some("openShareMenu") && self.library_view().is_none() => {
                self.open_share(w, cx)
            }
            None if command == Some("presentPage") => {
                self.presentation = Some(0);
            }
            None if command == Some("moveTo") => {
                if let Some(i) = self.focused_field(w, cx).filter(|&i| i > 0)
                    && !self.page().locked
                {
                    let (first, last) = self
                        .editor_state
                        .multi
                        .map(|m| {
                            let (a, b) = m.ordered();
                            (a.0 - 1, b.0 - 1)
                        })
                        .unwrap_or((i - 1, i - 1));
                    self.menu_anchor = self.fields[i]
                        .read(cx)
                        .text_bounds()
                        .map(|b| b.bottom_left())
                        .unwrap_or(self.menu_anchor);
                    self.open_page_input(
                        Popup::Destination(Destination::Blocks(first, last)),
                        w,
                        cx,
                    );
                }
            }
            None if command == Some("rename") => {
                if !self.page().locked {
                    self.menu_anchor = point(
                        px(self.panel.reserved + 8.),
                        px(crate::ui::tab_height(w) + 44.),
                    );
                    self.open_page_input(Popup::Rename(self.id()), w, cx)
                }
            }
            None if command == Some("goUp") => {
                if let Some(parent) = self.workspace.parent_of(self.id()) {
                    self.open(parent, false, w, cx)
                }
            }
            None if e.keystroke.modifiers.control
                && e.keystroke.modifiers.shift
                && !e.keystroke.modifiers.alt =>
            {
                let Some(i) = self.focused_field(w, cx).filter(|&i| i > 0) else {
                    return false;
                };
                let Some((_, kind)) = TURN_INTO
                    .iter()
                    .find(|(k, _)| k.strip_prefix("ctrl+shift+") == Some(key))
                else {
                    return false;
                };
                let block = match *kind {
                    "text" => Kind::Text,
                    "header" => Kind::Heading,
                    "sub_header" => Kind::Subheading,
                    "sub_sub_header" => Kind::Heading3,
                    "to_do" => Kind::Todo(false),
                    "bulleted_list" => Kind::Bullet,
                    "numbered_list" => Kind::Numbered,
                    "toggle" => Kind::Toggle(true),
                    "page" => Kind::Page,
                    "code" => Kind::Code,
                    _ => return false,
                };
                if let Some((name, _, _, _)) = BASIC_BLOCKS.iter().find(|k| k.2 == block) {
                    self.apply_block_action(i, name, w, cx)
                }
            }
            _ => return false,
        }
        cx.stop_propagation();
        w.prevent_default();
        cx.notify();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::{Block, Kind, Workspace};

    #[test]
    fn move_subtree_and_restore_position() {
        let mut w = Workspace::sample();
        let child = w.add_child(0, None, "Orchard".into());
        let leaf = w.add_child(child, None, "Pear".into());
        let sibling = w.add_child(0, None, "Sibling".into());
        assert!(!w.move_page(0, Some(leaf)));
        assert!(!w.move_page(child, Some(child)));
        assert!(w.valid_structure());
        assert_eq!(w.ancestors(leaf), [0, child]);
        assert!(!w.roots().contains(&leaf));
        w.visit(leaf);
        w.trash(child);
        assert!(!w.live(leaf));
        assert!(!w.search("Pear").contains(&leaf));
        assert_eq!(w.pages[0].children().collect::<Vec<_>>(), [sibling]);
        w.restore(child);
        assert_eq!(w.pages[0].children().collect::<Vec<_>>(), [child, sibling]);
        assert!(w.search("Pear").contains(&leaf));
        assert!(w.move_page(child, Some(1)));
        assert_eq!(w.ancestors(leaf), [1, child]);
        assert!(w.move_page(child, None));
        assert!(w.roots().contains(&child));
        assert!(w.valid_structure());
    }
    #[test]
    fn copy_owns_new_pages_and_keeps_external_links() {
        let mut w = Workspace::sample();
        let child = w.add_child(0, None, "Inside".into());
        for target in [child, 1] {
            w.pages[0].blocks.push(Block {
                kind: Kind::PageLink,
                target: Some(target),
                ..Default::default()
            });
        }
        let copy = w.duplicate_tree(0);
        let copy_child = w.pages[copy].children().next().unwrap();
        assert_ne!(copy_child, child);
        let refs = w.pages[copy]
            .blocks
            .iter()
            .filter_map(|b| b.target)
            .collect::<Vec<_>>();
        assert_eq!(refs, [copy_child, copy_child, 1]);
        w.pages[copy_child].title = "Changed".into();
        assert_eq!(w.pages[child].title, "Inside");
        assert!(w.valid_structure());
        w.pages[child].blocks.push(Block {
            kind: Kind::Page,
            target: Some(0),
            ..Default::default()
        });
        assert!(!w.valid_structure());
    }
    #[test]
    fn moving_blocks_preserves_descendants_and_prevents_cycles() {
        let mut w = Workspace::sample();
        let folder = w.add_child(0, None, "Folder".into());
        let other = w.add_child(1, None, "Other".into());
        w.pages[folder].blocks[0].kind = Kind::Toggle(true);
        let child = w.add_child(folder, None, "Child".into());
        w.pages[folder].blocks[1].level = 1;
        assert!(!w.move_blocks(folder, 0, 0, child));
        assert!(!w.move_blocks(folder, 0, 0, folder));
        assert!(w.move_blocks(folder, 0, 0, other));
        assert_eq!(w.ancestors(child), [1, other]);
        assert_eq!(w.pages[other].blocks[1].level, 1);
        assert!(w.pages[folder].blocks[0].empty_placeholder());
        assert!(w.valid_structure());
    }
    #[test]
    fn moving_between_locked_pages_is_rejected() {
        let mut w = Workspace::sample();
        let child = w.add_child(0, None, String::new());
        w.pages[0].locked = true;
        assert!(!w.move_page(child, None));
        assert!(!w.move_page(1, Some(0)));
        assert!(w.valid_structure())
    }
}
