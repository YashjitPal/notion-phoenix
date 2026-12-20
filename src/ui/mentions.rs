//! Native renderer for inline references, and Notion's desktop mention menu.
use super::*;
use crate::mention::{self, Mention, Mode, Target};
use jiff::Zoned;
use std::time::Duration;

pub(crate) struct Object {
    pub start: usize,
    pub width: Pixels,
    element: AnyElement,
}
pub(crate) fn objects(marks: &crate::rich_text::Marks, w: &Window, cx: &App) -> Vec<Object> {
    if marks.mentions().next().is_none() {
        return Vec::new();
    }
    let Some(owner) = w.root::<Nori>().flatten() else {
        return Vec::new();
    };
    let space = &owner.read(cx).workspace;
    let style = w.text_style();
    let font = style.font_size.to_pixels(w.rem_size());
    let height = w.line_height();
    marks
        .mentions()
        .map(|(start, m)| {
            let label = m.display(space).replace('\n', " ");
            let (icon, linked) = match m.target {
                Target::Page(id) => (
                    space.pages.get(id).map(|p| {
                        icons::page_symbol(p.display_icon(), f32::from(font)).into_any_element()
                    }),
                    true,
                ),
                Target::Heading(key) => {
                    let level = space.locate(key).and_then(|(p, i)| {
                        TOC_RANKS
                            .iter()
                            .position(|kind| *kind == space.pages[p].blocks[i].kind)
                    });
                    let name = level
                        .and_then(|level| BASIC_BLOCKS.iter().find(|row| row.2 == TOC_RANKS[level]))
                        .map_or("link", |row| row.1);
                    (Some(icon(name, font.into()).into_any_element()), true)
                }
                Target::Date(when) if when.remind => (
                    Some(icon("pick-recent", font.into()).into_any_element()),
                    false,
                ),
                _ => (None, false),
            };
            let mut run = style.to_run(label.len());
            if linked {
                run.font.weight = FontWeight::MEDIUM;
            }
            let line = w
                .text_system()
                .shape_line(label.clone().into(), font, &[run], None);
            let icon_size = if icon.is_some() {
                font + px(MENU_PAD)
            } else {
                px(0.)
            };
            let width = (line.width + icon_size + px(2.)).min(w.viewport_size().width);
            let element = row()
                .w(width)
                .h(height)
                .gap(px(MENU_PAD))
                .cursor_pointer()
                .when(linked, |el| {
                    el.font_weight(FontWeight::MEDIUM).hover(|el| {
                        el.bg(gpui::rgba(TOKEN_TINT))
                            .rounded(px(TOKEN_RADIUS))
                            .shadow(vec![BoxShadow {
                                color: gpui::rgba(TOKEN_TINT).into(),
                                inset: false,
                                spread_radius: px(TOKEN_SPREAD),
                                offset: point(px(0.), px(0.)),
                                blur_radius: px(0.),
                            }])
                    })
                })
                .when(!linked, |el| el.text_color(rgb(LABEL)))
                .when_some(icon, |el, icon| el.child(icon))
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .when(linked, |el| {
                            el.border_b_1().border_color(crate::theme::border())
                        })
                        .child(label),
                )
                .into_any_element();
            Object {
                start,
                width,
                element,
            }
        })
        .collect()
}

pub(crate) fn place(
    objects: Vec<Object>,
    layout: &TextLayout,
    w: &mut Window,
    cx: &mut App,
) -> Vec<AnyElement> {
    objects
        .into_iter()
        .filter_map(|mut object| {
            let at = layout.position_for_index(object.start)?;
            let bounds = Bounds::new(at, size(object.width, layout.line_height()));
            if !bounds.intersects(&w.content_mask().bounds) {
                return None;
            }
            object
                .element
                .layout_as_root(bounds.size.map(AvailableSpace::Definite), w, cx);
            object.element.prepaint_at(at, w, cx);
            Some(object.element)
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Choice {
    Pick(Target),
    Child,
    CreateIn,
    CreateUnder(usize),
    More(&'static str),
}
#[derive(Clone)]
pub(crate) struct Entry {
    pub action: Choice,
    pub label: String,
    section: Option<&'static str>,
    symbol: &'static str,
}
impl Entry {
    fn new(action: Choice, label: impl Into<String>, symbol: &'static str) -> Self {
        Self {
            action,
            label: label.into(),
            symbol,
            section: None,
        }
    }
}

#[derive(Default)]
pub(crate) struct MentionMenu {
    pub mode: Mode,
    pub items: Vec<Entry>,
    pub panel: ScrollHandle,
    pub expanded: Option<&'static str>,
    pub creating: bool,
    navigated: bool,
    original_title: String,
    anchor: Option<Bounds<Pixels>>,
}
impl MentionMenu {
    fn push_section(&mut self, title: &'static str, mut choices: Vec<Entry>) {
        if choices.is_empty() {
            return;
        }
        let limit = if title == MENTION_HEADINGS {
            MENTION_HEAD_LIMIT
        } else {
            MENTION_LIMIT
        } as usize;
        if self.expanded != Some(title) && choices.len() > limit {
            let more = choices.len() - limit;
            choices.truncate(limit);
            choices.push(Entry::new(
                Choice::More(title),
                MENTION_MORE.replace("{numberMore}", &more.to_string()),
                "more",
            ));
        }
        choices[0].section = Some(title);
        self.items.extend(choices);
    }

    fn refresh(&mut self, space: &Workspace, page: usize, input: &str) {
        let q = input.trim().to_lowercase();
        self.items.clear();
        let mut pages = Vec::new();
        let mut people = Vec::new();
        let mut dates = Vec::new();
        let mut headings = Vec::new();
        if self.creating
            || matches!(
                self.mode,
                Mode::All | Mode::Pages | Mode::Plus | Mode::Brackets
            )
        {
            for (id, p) in space.pages.iter().enumerate() {
                if !space.live(id) || (self.creating && p.locked) {
                    continue;
                }
                let title = p.name().to_lowercase();
                let Some(score) = crate::page_menu::score(&q, &title)
                    .filter(|s| *s >= MATCH_MIN)
                    .or_else(|| q.is_empty().then_some(0))
                else {
                    continue;
                };
                let recency = space
                    .recent
                    .iter()
                    .position(|&recent| recent == id)
                    .unwrap_or(usize::MAX);
                let pick = if self.creating {
                    Choice::CreateUnder(id)
                } else {
                    Choice::Pick(Target::Page(id))
                };
                pages.push((
                    (std::cmp::Reverse(score), recency, id),
                    Entry::new(pick, p.name(), "mention-page"),
                ));
            }
        }
        pages.sort_by_key(|item| item.0);
        let mut pages = pages.into_iter().map(|row| row.1).collect();
        if self.creating {
            self.push_section(RESULT_PAGES, pages);
            return;
        }
        if matches!(self.mode, Mode::All | Mode::Person) && ("you".contains(&q) || q == "me") {
            people.push(Entry::new(
                Choice::Pick(Target::Person),
                "You",
                "mention-person",
            ));
        }
        if matches!(self.mode, Mode::All | Mode::Dates) {
            for (label, when) in mention::dates(&q, &Zoned::now()) {
                dates.push(Entry::new(
                    Choice::Pick(Target::Date(when)),
                    label,
                    "pick-recent",
                ));
            }
        }
        if matches!(self.mode, Mode::All | Mode::Plus | Mode::Brackets) {
            for row in contents::entries(&space.pages[page].blocks) {
                let b = &space.pages[page].blocks[row.index];
                let label = b.marks.plain_text(&b.text);
                if !label.is_empty() && label.to_lowercase().contains(&q) {
                    let icon = BASIC_BLOCKS
                        .iter()
                        .find(|item| item.2 == b.kind)
                        .map_or("link", |item| item.1);
                    headings.push(Entry::new(
                        Choice::Pick(Target::Heading(b.key)),
                        label,
                        icon,
                    ));
                }
            }
        }
        let order = if q.is_empty() {
            MENTION_EMPTY_ORDER
        } else if !people.is_empty() && matches!(q.as_str(), "me" | "you") {
            MENTION_USER_ORDER
        } else {
            MENTION_SEARCH_ORDER
        };
        for &key in order {
            match key {
                "date" => self.push_section(MENTION_DATES, std::mem::take(&mut dates)),
                "page" => self.push_section(RESULT_PAGES, std::mem::take(&mut pages)),
                "heading" => self.push_section(MENTION_HEADINGS, std::mem::take(&mut headings)),
                "user" => self.push_section(MENTION_PEOPLE, std::mem::take(&mut people)),
                _ => {}
            }
        }
        if matches!(self.mode, Mode::All | Mode::Brackets | Mode::Plus) {
            let name = |plain: &str, named: &str| {
                if input.is_empty() {
                    plain.to_owned()
                } else {
                    named.replace("{filterText}", input)
                }
            };
            let mut child = Entry::new(
                Choice::Child,
                name(MENTION_CHILD, MENTION_CHILD_NAMED),
                "plus",
            );
            child.section = Some(if self.mode == Mode::All {
                MENTION_NEW
            } else {
                ""
            });
            self.items.push(child);
            self.items.push(Entry::new(
                Choice::CreateIn,
                name(MENTION_IN, MENTION_IN_NAMED),
                "new-tab",
            ));
        }
    }
}

impl Nori {
    pub(crate) fn follow_mention(
        &mut self,
        target: Target,
        other: bool,
        field: usize,
        at: usize,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match target {
            Target::Page(id) if self.workspace.live(id) => self.open(id, other, w, cx),
            Target::Heading(key) => self.visit_block(key, other, w, cx),
            Target::Page(_) => {
                self.toasts.post(LINK_UNKNOWN);
                cx.notify();
            }
            Target::Date(when) => self.open_date(when, field, at, w, cx),
            Target::Person => {
                self.toasts.post("You");
                cx.notify();
            }
        }
    }
    pub(crate) fn start_reminders(&mut self, cx: &mut Context<Self>) {
        if !self.primary {
            return;
        }
        cx.spawn(async move |this, cx| {
            let mut previous = Zoned::now().timestamp().as_second();
            loop {
                cx.background_executor()
                    .timer(Duration::from_secs((60 - previous.rem_euclid(60)) as u64))
                    .await;
                let now = Zoned::now().timestamp().as_second();
                if this
                    .update(cx, |s, cx| {
                        for message in s.workspace.reminders_due(previous, now) {
                            s.toasts.post(message);
                            cx.notify();
                        }
                    })
                    .is_err()
                {
                    break;
                }
                previous = now;
            }
        })
        .detach();
    }

    pub(crate) fn show_mentions(
        &mut self,
        field: usize,
        mode: Option<Mode>,
        cx: &mut Context<Self>,
    ) {
        if let Some(mode) = mode {
            self.mentions = MentionMenu {
                mode,
                ..Default::default()
            };
        }
        let page = self.id();
        let query = &self.slash.query;
        let former = self
            .mentions
            .items
            .get(self.selected)
            .filter(|_| self.mentions.navigated)
            .map(|e| e.action);
        self.mentions.expanded = None;
        self.mentions.refresh(&self.workspace, page, query);
        self.selected = self
            .mentions
            .items
            .iter()
            .position(|e| Some(e.action) == former)
            .unwrap_or(0);
        self.mentions.panel.scroll_to_item(self.selected);
        self.popup = Some(Popup::Mention(field));
        let hint = if query.is_empty() {
            self.mentions.mode.hint()
        } else {
            ""
        };
        self.fields[field].update(cx, |f, cx| {
            f.command_hint = Some(hint);
            cx.notify();
        });
        cx.notify();
    }

    pub(crate) fn mention_destinations(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(Popup::Mention(i)) = self.popup else {
            return;
        };
        self.mentions.creating = true;
        self.mentions.original_title = self.slash.query.trim_end_matches("]]").to_owned();
        self.page_ui.input.update(cx, |input, cx| {
            input.placeholder(PAGE_LINK_HINT);
            input.set(String::new(), w, cx);
            input.focus_at(0, w, cx);
        });
        self.mentions.anchor = self.mentions.anchor.or_else(|| self.command_anchor(i, cx));
        self.filter_parents(cx);
    }
    pub(crate) fn filter_parents(&mut self, cx: &mut Context<Self>) {
        self.selected = 0;
        self.mentions.expanded = None;
        let current = self.id();
        self.mentions.refresh(
            &self.workspace,
            current,
            &self.page_ui.input.read(cx).content,
        );
        self.mentions.panel.scroll_to_item(0);
        cx.notify();
    }
    fn choose_mention(&mut self, index: usize, w: &mut Window, cx: &mut Context<Self>) {
        let Some(Popup::Mention(field)) = self.popup else {
            return;
        };
        let Some(entry) = self.mentions.items.get(index).cloned() else {
            self.popup = None;
            cx.notify();
            return;
        };
        let mode = entry.action;
        let target = match mode {
            Choice::More(section) => {
                self.mentions.expanded = Some(section);
                let query = if self.mentions.creating {
                    &*self.page_ui.input.read(cx).content
                } else {
                    self.slash.query.as_str()
                };
                let page = self.id();
                self.mentions.refresh(&self.workspace, page, query);
                self.selected = index;
                self.mentions.panel.scroll_to_item(index);
                cx.notify();
                return;
            }
            Choice::CreateIn => return self.mention_destinations(w, cx),
            Choice::Child | Choice::CreateUnder(_) => {
                let (parent, title) = match mode {
                    Choice::CreateUnder(id) => (id, self.mentions.original_title.clone()),
                    _ => (self.id(), self.slash.query.clone()),
                };
                if !self.workspace.live(parent) || self.workspace.pages[parent].locked {
                    return;
                }
                let Some(id) = self.create_child_page(parent, None, title, cx) else {
                    return;
                };
                self.reveal_path(id);
                Target::Page(id)
            }
            Choice::Pick(target) => target,
        };
        let label = match target {
            Target::Date(when) => when.label(Zoned::now().date()),
            Target::Person => "@You".to_string(),
            Target::Page(id) => self.workspace.pages[id].name().to_owned(),
            Target::Heading(_) => entry.label,
        };
        self.accept_command(field, false, w, cx);
        let (text, marks) = self.fields[field].update(cx, |f, cx| {
            let at = f.selected_range.start;
            f.replace_object("\u{fffc}", None, w, cx);
            let end = f.selected_range.end;
            let token = Mention { target, label };
            f.marks.apply(at..end, |style| {
                style.mention = Some(Box::new(token.clone()));
                style.link = None;
                style.code = false;
            });
            f.select(end..end, w, cx);
            (f.content.to_string(), f.marks.clone())
        });
        let block = &mut self.page_mut().blocks[field - 1];
        block.text = text;
        block.marks = marks;
        self.page_mut().mark_edited();
        if self.editor_state.find.open {
            self.find_matches(cx);
        }
        self.save(cx);
    }
    pub(super) fn capture_mention(&mut self, key: &str, w: &mut Window, cx: &mut Context<Self>) {
        if self.mention_key(key, w, cx) {
            cx.stop_propagation();
            w.prevent_default();
        }
    }
    pub(crate) fn mention_key(
        &mut self,
        key: &str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(Popup::Mention(field)) = self.popup else {
            return false;
        };
        let len = self.mentions.items.len();
        match key {
            "escape" => {
                if self.mentions.creating {
                    self.mentions.creating = false;
                    self.fields[field].focus_handle(cx).focus(w, cx);
                    self.show_mentions(field, None, cx);
                } else {
                    self.popup = None;
                }
            }
            "up" | "down" if len > 0 => {
                self.mentions.navigated = true;
                self.selected = if key == "down" {
                    (self.selected + 1) % len
                } else {
                    (self.selected + len - 1) % len
                };
                self.mentions.panel.scroll_to_item(self.selected);
            }
            "enter" | "tab" => self.choose_mention(self.selected, w, cx),
            _ => return false,
        }
        cx.notify();
        true
    }
    pub(super) fn mention_menu(
        &mut self,
        field: usize,
        frame: MenuFrame,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        if let Some(bounds) = self.command_anchor(field, cx) {
            self.mentions.anchor = Some(bounds);
        }
        let Some(anchor) = self.mentions.anchor else {
            cx.on_next_frame(w, |_, _, cx| cx.notify());
            return div().id("mention-measure");
        };
        let mut list = column()
            .id("mention-rows")
            .flex_shrink(1.)
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.mentions.panel)
            .gap(px(MENU_GAP));
        if self.mentions.items.is_empty() {
            list = list.child(hint(MENTION_NONE).p(px(MENU_INSET)));
        }
        for (index, item) in self.mentions.items.iter().enumerate() {
            let icon = if let Choice::Pick(Target::Page(id)) | Choice::CreateUnder(id) = item.action
            {
                page_icon(self.workspace.pages[id].display_icon()).into_any_element()
            } else {
                icon(item.symbol, 20.).into_any_element()
            };
            let mut title = div()
                .truncate()
                .flex_1()
                .min_w_0()
                .child(item.label.clone());
            if matches!(item.action, Choice::More(_)) {
                title = title.text_color(rgb(LABEL));
            }
            let mut action = frame
                .item(("mention", index))
                .child(icon)
                .child(title)
                .when(index == self.selected, |el| el.bg(rgb(HOVER)))
                .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
                .on_mouse_move(cx.listener(move |s, _, _, cx| {
                    if s.selected != index {
                        s.selected = index;
                        cx.notify();
                    }
                }))
                .on_click(cx.listener(move |s, _, w, cx| s.choose_mention(index, w, cx)));
            if let Choice::Pick(Target::Date(when)) = item.action
                && when.remind
            {
                action = action.child(hint(MENTION_REMIND));
            }
            let mut group = column().flex_shrink_0();
            if let Some(section) = item.section {
                if index > 0 {
                    group = group
                        .mt(px(MENU_PAD))
                        .border_t_1()
                        .border_color(crate::theme::border())
                        .pt(px(MENU_PAD));
                }
                if !section.is_empty() {
                    group = group.child(
                        blocks::caption(section)
                            .when(index == 0, |el| el.mt(px(MENTION_FIRST_PAD))),
                    );
                }
            }
            list = list.child(group.child(action));
        }
        let shell = frame
            .panel()
            .id("mentions")
            .occlude()
            .on_mouse_down_out(cx.listener(move |s, _, _, cx| {
                if s.popup == Some(Popup::Mention(field)) {
                    s.popup = None;
                    cx.notify();
                }
            }))
            .w(px(MENTION_WIDTH))
            .max_h(w.viewport_size().height * (MENTION_VH / 100.))
            .when(self.mentions.creating, |el| {
                el.child(div().p(px(MENU_INSET)).child(self.page_ui.input.clone()))
            })
            .child(
                row()
                    .flex_shrink_0()
                    .text_size(px(CAPTION_FONT))
                    .bg(rgb(HOVER))
                    .rounded(px(MENTION_NOTICE_R))
                    .mt(px(MENTION_NOTICE_M))
                    .mx(px(MENTION_NOTICE_M))
                    .py(px(MENTION_NOTICE_Y))
                    .px(px(MENTION_NOTICE_X))
                    .text_color(rgb(LABEL))
                    .child(MENTION_OFFLINE),
            )
            .child(list);
        div().id("mention-overlay").absolute().inset_0().child(
            anchored()
                .attach(anchor, Anchor::BottomLeft)
                .anchor(Anchor::TopLeft)
                .offset(point(px(0.), px(MENTION_GAP)))
                .snap_to_window_with_margin(px(MENU_PAD))
                .child(self.popup_layers[0].wrap(
                    shell,
                    Origin::Vertical(anchor.center().y),
                    frame,
                )),
        )
    }
}
