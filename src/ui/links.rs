//! Inline link editing. Resolution stays local and never fetches a pasted URL.
use super::*;
use crate::{block::BlockId, editor::valid_link};

pub(crate) struct Links {
    pub query: Entity<TextInput>,
    pub title: Entity<TextInput>,
    pub layer: PopupLayer<usize>,
    pub panel: ScrollHandle,
    pub remove: ScrollHandle,
    anchor: Option<Bounds<Pixels>>,
    pub(super) from_toolbar: bool,
    original: Option<String>,
    pub selected: usize,
    results: Vec<ResultRow>,
    title_start: usize,
}

pub(super) struct ResultRow {
    pub(super) title: String,
    caption: String,
    pub(super) page: Option<usize>,
    destination: Option<String>,
}

impl ResultRow {
    fn page(workspace: &Workspace, id: usize) -> Self {
        Self {
            title: workspace.pages[id].name().into(),
            caption: workspace.page_path(id),
            page: Some(id),
            destination: Some(format!("nori://local/page/{id}")),
        }
    }

    pub(super) fn resolve(workspace: &Workspace, url: &str) -> Option<Self> {
        if let Some(key) = BlockId::parse(url) {
            let (page, index) = workspace.locate(key)?;
            let block = &workspace.pages[page].blocks[index];
            let text = workspace.visible_text(block);
            return Some(Self {
                title: text
                    .lines()
                    .next()
                    .filter(|v| !v.is_empty())
                    .unwrap_or(LINK_UNKNOWN)
                    .into(),
                caption: LINK_BLOCK.into(),
                page: Some(page),
                destination: Some(url.into()),
            });
        }
        let id = url.strip_prefix("nori://local/page/")?.parse().ok()?;
        workspace.live(id).then(|| Self::page(workspace, id))
    }

    fn search(workspace: &Workspace, text: &str) -> Vec<Self> {
        let text = text.trim();
        if text.is_empty() {
            return workspace
                .recent
                .iter()
                .copied()
                .filter(|&id| workspace.live(id))
                .take(LINK_RECENTS)
                .map(|id| Self::page(workspace, id))
                .collect();
        }
        if let Some(target) = Self::resolve(workspace, text) {
            return vec![target];
        }
        let web = valid_link(text) && !text.starts_with("nori:");
        let mut rows = Vec::new();
        if !web && !text.contains("://") {
            rows.extend(
                workspace
                    .search(text)
                    .into_iter()
                    .take(LINK_RESULTS)
                    .map(|id| Self::page(workspace, id)),
            );
        }
        rows.push(Self {
            title: text.into(),
            page: None,
            caption: if web { LINK_WEB } else { LINK_INVALID }.into(),
            destination: web.then(|| text.into()),
        });
        rows
    }
}

impl Links {
    pub fn new(w: &mut Window, cx: &mut Context<Nori>) -> Self {
        let query = cx.new(|cx| TextInput::menu_input(PASTE_LINK, cx));
        let title = cx.new(|cx| TextInput::menu_input("", cx));
        for (editing_title, field) in [(false, &query), (true, &title)] {
            cx.subscribe_in(field, w, move |s, _, event, w, cx| {
                if s.editor_state.link_field.is_some() {
                    s.link_input(editing_title, event, w, cx);
                }
            })
            .detach();
        }
        Self {
            query,
            title,
            layer: Default::default(),
            panel: Default::default(),
            remove: Default::default(),
            anchor: None,
            from_toolbar: false,
            original: None,
            selected: 0,
            results: Vec::new(),
            title_start: 0,
        }
    }

    fn default_title(&self, workspace: &Workspace) -> String {
        let url = self.original.as_deref().unwrap_or_default();
        ResultRow::resolve(workspace, url).map_or_else(|| url.to_owned(), |row| row.title)
    }
}

impl Nori {
    pub(crate) fn edit_link(&mut self, i: usize, w: &mut Window, cx: &mut Context<Self>) {
        if i == 0 || self.page().locked || i >= self.fields.len() {
            return;
        }
        let field = self.format_field(i).clone();
        let f = field.read(cx);
        let mut range = f.selected_range.clone();
        let existing = f
            .marks
            .link_at(range.start)
            .filter(|(span, _)| span.end >= range.end);
        if let Some((span, _)) = &existing {
            range = span.clone();
            field.update(cx, |f, cx| f.select(range.clone(), w, cx));
        }
        if range.is_empty() {
            return;
        }
        let f = field.read(cx);
        let title = f.content[range.clone()].to_owned();
        self.links.anchor = link_anchor(f);
        self.links.from_toolbar = false;
        self.links.original = existing.map(|(_, url)| url);
        self.links.title_start = self
            .editor_state
            .history
            .get(&self.id())
            .map_or(0, |h| h.len());
        self.links.selected = 0;
        self.editor_state.bar.hide();
        self.editor_state.link_field = Some(i);
        let editing = self.links.original.is_some();
        let query = self.links.original.clone().unwrap_or_else(|| {
            if valid_link(title.trim()) {
                title.trim().into()
            } else {
                String::new()
            }
        });
        self.links.results = if editing {
            vec![]
        } else {
            ResultRow::search(&self.workspace, &query)
        };
        let default_title = self.links.default_title(&self.workspace);
        self.links.query.update(cx, |f, cx| {
            f.placeholder(if editing { EDIT_LINK } else { PASTE_LINK });
            f.set(query, w, cx);
            if !editing {
                f.select(0..f.content.len(), w, cx);
            }
        });
        self.links.title.update(cx, |f, cx| {
            f.placeholder(default_title);
            f.set(title, w, cx);
            if editing {
                f.select(0..f.content.len(), w, cx);
            }
        });
        cx.notify();
    }

    fn update_link_title(&mut self, finished: bool, w: &mut Window, cx: &mut Context<Self>) {
        let Some(i) = self.editor_state.link_field else {
            return;
        };
        if self.links.original.is_none() || self.page().locked || i >= self.fields.len() {
            return;
        }
        let mut value = self.links.title.read(cx).content.to_string();
        if value.is_empty() {
            if !finished {
                return;
            }
            value = self.links.default_title(&self.workspace);
            self.links
                .title
                .update(cx, |f, cx| f.set(value.clone(), w, cx));
        }
        let field = self.format_field(i).clone();
        let f = field.read(cx);
        let range = f.selected_range.clone();
        if range.is_empty() || f.content[range.clone()] == value {
            return;
        }
        field.update(cx, |f, cx| f.rename_link(&value, w, cx));
        let id = self.id();
        let history = self.editor_state.history.entry(id).or_default();
        history.continue_title = history.len() > self.links.title_start;
        if let Some(at) = self.tables.rich.filter(|at| at.block + 1 == i) {
            self.sync_cell(at, true, cx);
        } else {
            self.editor_state.previous = Some((i, range));
            let block = &mut self.page_mut().blocks[i - 1];
            block.text = field.read(cx).content.to_string();
            block.marks = field.read(cx).marks.clone();
            self.page_mut().mark_edited();
            self.save(cx);
        }
    }

    fn close_link(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.update_link_title(true, w, cx);
        if let Some(i) = self
            .editor_state
            .link_field
            .take()
            .filter(|i| *i < self.fields.len())
        {
            self.format_field(i).read(cx).focus_handle(cx).focus(w, cx);
            self.selection_changed(i, w, cx);
        }
        cx.notify();
    }

    pub(crate) fn confirm_link(
        &mut self,
        value: Option<String>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(i) = self.editor_state.link_field else {
            return;
        };
        if self.page().locked
            || i >= self.fields.len()
            || value.as_deref().is_some_and(|v| !valid_link(v))
        {
            return;
        }
        self.update_link_title(true, w, cx);
        self.format_field(i).update(cx, |field, cx| {
            field
                .marks
                .apply(field.selected_range.clone(), |s| s.link.clone_from(&value));
            cx.notify();
        });
        self.commit_marks(i, cx);
        if self.links.original.is_some()
            && let Some(url) = value
        {
            self.links.original = Some(url.clone());
            self.links.title_start = self
                .editor_state
                .history
                .get(&self.id())
                .map_or(0, |h| h.len());
            self.links.results.clear();
            self.links.query.update(cx, |f, cx| f.set(url, w, cx));
            let default_title = self.links.default_title(&self.workspace);
            self.links.title.update(cx, |f, cx| {
                f.placeholder(default_title);
                f.select(0..f.content.len(), w, cx);
            });
            cx.notify();
        } else {
            self.close_link(w, cx);
        }
    }

    fn focus_link_query(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.update_link_title(true, w, cx);
        self.links
            .query
            .update(cx, |f, cx| f.select(0..f.content.len(), w, cx));
        cx.notify();
    }

    pub(crate) fn link_key(
        &mut self,
        e: &KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.links.title.read(cx).composing() || self.links.query.read(cx).composing() {
            return false;
        }
        match e.keystroke.key.as_str() {
            "escape" => self.close_link(w, cx),
            "/" if e.keystroke.modifiers.control => self.focus_link_query(w, cx),
            "tab" if self.links.original.is_some() && self.links.results.is_empty() => {
                if self.links.title.read(cx).focus_handle(cx).is_focused(w) {
                    self.focus_link_query(w, cx)
                } else {
                    self.links
                        .title
                        .update(cx, |f, cx| f.select(0..f.content.len(), w, cx));
                    cx.notify();
                }
            }
            _ => return false,
        }
        true
    }

    fn link_input(&mut self, title: bool, event: &Edit, w: &mut Window, cx: &mut Context<Self>) {
        match event {
            Edit::Change if title => self.update_link_title(false, w, cx),
            Edit::Change => {
                let text = self.links.query.read(cx).content.trim();
                self.links.results = if self.links.original.is_some() && text.is_empty() {
                    vec![]
                } else {
                    ResultRow::search(&self.workspace, text)
                };
                self.links.selected = 0;
                self.links.panel.set_offset(Point::default());
            }
            Edit::Step(dir) if !title => {
                let count = self
                    .links
                    .results
                    .iter()
                    .take_while(|r| r.destination.is_some())
                    .count();
                if count > 0 {
                    self.links.selected =
                        (self.links.selected as isize + dir).rem_euclid(count as isize) as usize;
                }
            }
            Edit::Submit if title || self.links.results.is_empty() => self.close_link(w, cx),
            Edit::Submit => {
                if let Some(url) = self
                    .links
                    .results
                    .get(self.links.selected)
                    .and_then(|r| r.destination.clone())
                {
                    self.confirm_link(Some(url), w, cx);
                }
            }
            _ => return,
        }
        cx.notify();
    }

    pub(super) fn link_menu(
        &mut self,
        i: usize,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let frame = self.links.layer.frame(i, w, cx);
        let bounds = if self.links.from_toolbar {
            self.editor_state.bar.link.bounds()
        } else {
            self.links
                .anchor
                .or_else(|| link_anchor(self.format_field(i).read(cx)))
                .unwrap_or_else(|| {
                    Bounds::new(
                        point(w.viewport_size().width / 2., px(tab_height(w))),
                        Size::default(),
                    )
                })
        };
        let editing = self.links.original.is_some();
        let focused = self.links.query.read(cx).focus_handle(cx).is_focused(w);
        let mut panel = MenuFrame::OPAQUE
            .panel()
            .id("edit-link")
            .track_scroll(&self.links.panel)
            .occlude()
            .w(px(LINK_WIDTH))
            .max_w(w.viewport_size().width - px(MENU_PAD * 2.))
            .max_h(w.viewport_size().height - px(MENU_PAD * 2.))
            .overflow_y_scroll();
        if editing {
            panel = panel.child(actions::caption(LINK_DESTINATION));
        }
        let preview = self
            .links
            .original
            .as_deref()
            .filter(|_| !focused)
            .and_then(|url| ResultRow::resolve(&self.workspace, url));
        let mut input = input_box(focused, preview.is_some()).id("link-url");
        if let Some(row) = preview
            && let Some(id) = row.page
        {
            input = input
                .cursor_pointer()
                .child(icons::page_symbol(
                    &self.workspace.pages[id].icon,
                    LINK_PREVIEW_ICON,
                ))
                .gap(px(LINK_PREVIEW_GAP))
                .child(div().truncate().child(row.title))
                .on_click(cx.listener(|s, _, w, cx| s.focus_link_query(w, cx)));
        } else {
            input = input
                .cursor(CursorStyle::IBeam)
                .child(div().flex_1().min_w_0().child(self.links.query.clone()))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|s, _, w, cx| {
                        s.update_link_title(true, w, cx);
                        s.links.query.read(cx).focus_handle(cx).focus(w, cx);
                        cx.notify();
                    }),
                );
        }
        panel = panel.child(
            input
                .mt(px(if editing {
                    MENU_FIELD_PAD
                } else {
                    LINK_NEW_TOP
                }))
                .mb(px(MENU_FIELD_PAD + MENU_PAD * 2. - MENU_GAP)),
        );
        if !self.links.results.is_empty() {
            if !editing && self.links.query.read(cx).content.trim().is_empty() {
                panel = panel.child(actions::caption(LINK_RECENT_LABEL));
            }
            for (index, result) in self.links.results.iter().enumerate() {
                let mut item = row()
                    .id(("link-result", index))
                    .flex_shrink_0()
                    .min_h(px(MENU_CAPTION_ROW))
                    .rounded(px(MENU_RADIUS))
                    .gap(px(MENU_ICON_GAP))
                    .px(px(MENU_INSET))
                    .py(px(MENU_PAD));
                if let Some(url) = result.destination.clone() {
                    item =
                        item.cursor_pointer()
                            .when(index == self.links.selected, |el| el.bg(rgb(HOVER)))
                            .on_mouse_move(cx.listener(move |s, _, _, cx| {
                                if s.links.selected != index {
                                    s.links.selected = index;
                                    cx.notify();
                                }
                            }))
                            .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
                            .on_click(cx.listener(move |s, _, w, cx| {
                                s.confirm_link(Some(url.clone()), w, cx)
                            }));
                } else {
                    item = item.text_color(rgb(MUTED));
                }
                item = if let Some(id) = result.page {
                    item.child(page_icon(self.workspace.pages[id].display_icon()))
                } else {
                    item.child(icon("access-web", SIDE_GLYPH))
                };
                panel = panel.child(
                    item.child(
                        column()
                            .min_w_0()
                            .flex_1()
                            .child(div().truncate().child(result.title.clone()))
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(CAPTION_FONT))
                                    .line_height(px(CAPTION_FONT * MENU_LINE_PCT / 100.))
                                    .text_color(rgb(LABEL))
                                    .child(result.caption.clone()),
                            ),
                    ),
                );
            }
        } else if editing {
            panel = panel
                .child(actions::caption(LINK_TITLE))
                .child(
                    input_box(
                        self.links.title.read(cx).focus_handle(cx).is_focused(w),
                        false,
                    )
                    .mt(px(MENU_FIELD_PAD))
                    .mb(px(LINK_TITLE_BOTTOM + MENU_PAD))
                    .cursor(CursorStyle::IBeam)
                    .child(div().flex_1().min_w_0().child(self.links.title.clone())),
                )
                .child(div().h(px(1.)).flex_shrink_0().bg(crate::theme::border()))
                .child(
                    MenuFrame::OPAQUE
                        .item("remove-link")
                        .mt(px(MENU_PAD))
                        .track_scroll(&self.links.remove)
                        .child(icon("trash-delete", SIDE_GLYPH))
                        .child(REMOVE_LINK)
                        .on_click(cx.listener(|s, _, w, cx| s.confirm_link(None, w, cx))),
                );
        }
        div()
            .id("link-overlay")
            .absolute()
            .inset_0()
            .child(
                div()
                    .id("link-dismiss")
                    .absolute()
                    .inset_0()
                    .occlude()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|s, _, w, cx| s.close_link(w, cx)),
                    ),
            )
            .child(
                anchored()
                    .attach(bounds, Anchor::BottomCenter)
                    .anchor(Anchor::TopCenter)
                    .offset(point(
                        px(0.),
                        px(if self.links.from_toolbar {
                            FORMAT_LINK_GAP
                        } else {
                            LINK_GAP
                        }),
                    ))
                    .snap_to_window_with_margin(px(MENU_PAD))
                    .child(self.links.layer.wrap(
                        panel,
                        Origin::Vertical(bounds.center().y),
                        frame,
                    )),
            )
    }
}

fn link_anchor(field: &TextInput) -> Option<Bounds<Pixels>> {
    let top = field.selection_origin()?.y;
    let bottom = field.comment_origin()?;
    Some(Bounds::new(
        point(bottom.x, top),
        size(px(0.), bottom.y - top),
    ))
}

fn input_box(focused: bool, preview: bool) -> Div {
    row()
        .flex_shrink_0()
        .mx(px(LINK_INSET - MENU_PAD))
        .h(px(if preview {
            LINK_HEIGHT
        } else {
            MENU_FIELD_HEIGHT
        }))
        .px(px(if preview { LINK_PAD_X } else { MENU_FIELD_X }))
        .py(px(if preview { LINK_PAD_Y } else { MENU_FIELD_Y }))
        .rounded(px(LINK_RADIUS))
        .text_size(px(LINK_FONT))
        .line_height(px(LINK_FONT * LINK_LINE_PCT / 100.))
        .bg(rgb(if preview { SIDE } else { CANVAS }))
        .border_1()
        .border_color(rgb(if focused { BLUE } else { PRIMARY_BORDER }))
}

#[cfg(test)]
mod tests {
    use super::{LINK_BLOCK, LINK_INVALID, LINK_WEB, ResultRow, Workspace};
    #[test]
    fn local_results_keep_visit_order_and_skip_deleted_pages() {
        let mut w = Workspace::sample();
        w.pages = vec![w.pages[0].clone(); 9];
        w.recent = vec![7, 4, 8, 1, 6, 2];
        w.pages[4].trashed = true;
        let rows = ResultRow::search(&w, "");
        assert_eq!(
            rows.iter().filter_map(|r| r.page).collect::<Vec<_>>(),
            [7, 8, 1]
        );
        let rows = ResultRow::search(&w, "gEtTinG");
        assert_eq!(
            rows.iter().filter_map(|r| r.page).collect::<Vec<_>>(),
            [7, 8, 1, 6, 2]
        );
        assert_eq!(rows.last().unwrap().caption, LINK_INVALID);
        assert!(rows.last().unwrap().destination.is_none());
        assert!(
            ResultRow::search(&w, "nori://local/page/4")[0]
                .destination
                .is_none()
        );
    }

    #[test]
    fn local_blocks_and_web_urls_bypass_title_search() {
        let mut w = Workspace::sample();
        let key = w.pages[0].blocks[0].key;
        let rows = ResultRow::search(&w, &key.link());
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].caption, LINK_BLOCK);
        assert_eq!(rows[0].title, w.pages[0].blocks[0].text);
        w.pages[0].trashed = true;
        assert!(ResultRow::search(&w, &key.link())[0].destination.is_none());
        let url = "https://example.com/a?name=test";
        let rows = ResultRow::search(&w, url);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].destination.as_deref(), Some(url));
        assert_eq!(rows[0].caption, LINK_WEB);
    }
}
