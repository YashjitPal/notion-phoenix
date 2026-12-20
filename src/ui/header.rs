use super::tab_icons::{self, Grid, Line};
use super::*;
use crate::emoji::{self, DATA};
mod picker;
use picker::Choices;

#[derive(Default, Clone, Copy, PartialEq)]
enum Picker {
    #[default]
    Emoji,
    Icon,
    Custom,
}

impl Picker {
    fn for_symbol(value: &str) -> Self {
        if value.starts_with("icon:") {
            Self::Icon
        } else if value.starts_with("file:") {
            Self::Custom
        } else {
            Self::Emoji
        }
    }
}

struct PickerResults {
    mode: Picker,
    query: SharedString,
    grid: std::rc::Rc<Grid>,
}
#[derive(Default)]
pub(crate) struct Header {
    pub(super) title: bool,
    pub backlinks: super::backlinks::Backlinks,
    pub(super) showing_links: bool,
    over: bool,
    cover_over: bool,
    cover_fade: Tween,
    cover_bounds: ScrollHandle,
    pub(crate) reposition_button: ScrollHandle,
    pub(crate) position_save: ScrollHandle,
    cover_overflow: Option<f32>,
    position: Option<f32>,
    drag: Option<(Pixels, f32)>,
    fade: Tween,
    mode: Picker,
    choices: Option<Choices>,
    choice_index: usize,
    origin: Bounds<Pixels>,
    sub_layer: PopupLayer,
    pub choice_panel: ScrollHandle,
    pub options: ScrollHandle,
    pub shuffle: ScrollHandle,
    pub remove: ScrollHandle,
    pub tabs: [ScrollHandle; 3],
    pub nav: ScrollHandle,
    pub filter: ScrollHandle,
    pub clear: ScrollHandle,
    pub ask: ScrollHandle,
    focus_visible: bool,
    results: std::cell::RefCell<Option<PickerResults>>,
    previous: Option<FocusHandle>,
    toggle: (Tween, Tween),
    pub(crate) icon: ScrollHandle,
    callout_anchor: Bounds<Pixels>,
    pub(crate) controls: ScrollHandle,
    pub(crate) picker: ScrollHandle,
    pub(crate) grid: ScrollHandle,
}

pub(super) fn page_icon_metrics(symbol: &str) -> (f32, f32) {
    match Picker::for_symbol(symbol) {
        Picker::Custom => (140., 80.),
        _ => (PAGE_EMOJI, PAGE_ICON_OVERLAP),
    }
}

#[cfg(test)]
#[core::prelude::v1::test]
fn uploaded_artwork_has_its_own_header_box() {
    assert_eq!(page_icon_metrics("file:/picture.png"), (140., 80.));
    assert_eq!(page_icon_metrics("🥝"), (78., 42.));
    assert_eq!(page_icon_metrics("icon:book"), (78., 42.));
}

pub(super) fn page_header(
    p: &Page,
    h: &mut Header,
    context: Option<(&Workspace, usize)>,
    inset: f32,
    right: f32,
    w: &mut Window,
    cx: &mut Context<Nori>,
) -> Stateful<Div> {
    let visible = (h.over || h.title || h.showing_links) && !cx.has_active_drag();
    let fade = h.fade.animate(f32::from(visible), HEADER_FADE, w, cx);
    let has_icon = !p.icon.is_empty();
    let has_cover = !p.cover.is_empty();
    let mut header = column()
        .id("page-header")
        .flex_shrink_0()
        .on_hover(cx.listener(|s, over: &bool, _, cx| {
            s.header.over = *over;
            cx.notify();
        }));
    if has_cover {
        let height = ((f32::from(w.viewport_size().height) - tab_height(w)) * PAGE_COVER_VH / 100.)
            .max(PAGE_EMOJI);
        let path = emoji::local_path(&p.cover);
        let mut cover = row()
            .id("page-cover")
            .track_scroll(&h.cover_bounds)
            .relative()
            .h(px(height))
            .ml(px(-inset))
            .mr(px(-right))
            .flex_shrink_0()
            .on_hover(cx.listener(|s, over: &bool, _, cx| {
                s.header.cover_over = *over;
                cx.notify();
            }));
        if let Some(path) = path.as_ref() {
            cover = cover.child(
                img(path.clone())
                    .id("cover-picture")
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ObjectFit::Cover)
                    .object_position_y(h.position.unwrap_or(p.cover_y())),
            );
        } else if let Ok(color) = u32::from_str_radix(&p.cover, 16) {
            cover = cover.bg(rgb(color));
        }
        let show = h.position.is_some() || (h.cover_over && !cx.has_active_drag());
        let alpha = h.cover_fade.animate(f32::from(show), 200., w, cx);
        let mut bar = pictures::strip()
            .absolute()
            .top(px(12.))
            .right(px(12.))
            .opacity(alpha)
            .text_color(rgb(LABEL))
            .text_size(px(CAPTION_FONT));
        let action = |id: &'static str| button(id).h(px(24.)).rounded(px(4.));
        let separator = || {
            div()
                .h(px(16.))
                .w(px(1.))
                .mx(px(4.))
                .rounded(px(2.))
                .bg(rgb(PRIMARY_BORDER))
        };
        if let Some(position) = h.position.filter(|_| !p.locked) {
            cover = cover.child(
                div()
                    .id("cover-drag")
                    .absolute()
                    .inset_0()
                    .flex()
                    .justify_center()
                    .items_center()
                    .cursor(CursorStyle::OpenHand)
                    .child(
                        div()
                            .rounded(px(5.))
                            .px(px(10.))
                            .py(px(4.))
                            .bg(rgba(0x00000088))
                            .text_color(rgb(0xffffff))
                            .child("Drag image to reposition"),
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |s, e: &MouseDownEvent, _, _| {
                            s.header.drag = Some((e.position.y, position));
                        }),
                    )
                    .on_mouse_move(cx.listener(move |s, e: &MouseMoveEvent, _, cx| {
                        if e.pressed_button == Some(MouseButton::Left)
                            && let Some((y, initial)) = s.header.drag
                        {
                            let overflow = s.header.cover_overflow.unwrap_or(height).max(1.);
                            s.header.position = Some(
                                (initial + f32::from(y - e.position.y) / overflow).clamp(0., 1.),
                            );
                            cx.notify();
                        }
                    }))
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|s, _, _, _| s.header.drag = None),
                    )
                    .on_mouse_up_out(
                        MouseButton::Left,
                        cx.listener(|s, _, _, _| s.header.drag = None),
                    ),
            );
            bar = bar
                .child(
                    action("cover-save")
                        .track_scroll(&h.position_save)
                        .child("Save position")
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.header.drag = None;
                            if let Some(y) = s.header.position.take()
                                && !s.page().locked
                            {
                                s.page_mut().cover_position = Some((y * 100.).round() as u8);
                                s.save(cx);
                            }
                            cx.notify();
                        })),
                )
                .child(action("cover-cancel").child("Cancel").on_click(cx.listener(
                    |s, _, _, cx| {
                        s.header.position = None;
                        s.header.drag = None;
                        cx.notify();
                    },
                )));
            cover = cover.child(bar);
        } else if show || alpha > 0. {
            if !p.locked {
                bar = bar.child(action("change-cover").child("Change").on_click(cx.listener(
                    |s, e: &ClickEvent, w, cx| {
                        s.menu_anchor = e.position();
                        s.show(Popup::Cover, w, cx);
                    },
                )));
                if let Some(source) = path.clone() {
                    let width = f32::from(h.cover_bounds.bounds().size.width);
                    bar = bar
                        .child(separator())
                        .child(
                            action("cover-reposition")
                                .track_scroll(&h.reposition_button)
                                .child("Reposition")
                                .on_click(cx.listener(move |s, _, _, cx| {
                                    s.header.position = Some(s.page().cover_y());
                                    s.header.cover_overflow = image::image_dimensions(&source)
                                        .ok()
                                        .map(|(x, y)| width * y as f32 / x.max(1) as f32 - height);
                                    cx.notify();
                                })),
                        )
                        .child(separator());
                }
            }
            if let Some(source) = path {
                bar = bar.child(
                    action("cover-download")
                        .w(px(24.))
                        .px_0()
                        .justify_center()
                        .child(pictures::glyph("Download"))
                        .tip("Download", None, TipPlacement::Above, 0.)
                        .on_click(cx.listener(move |_, _, w, cx| {
                            let source = source.clone();
                            let file = format!(
                                "cover.{}",
                                source.extension().and_then(|e| e.to_str()).unwrap_or("png")
                            );
                            let picker = cx.prompt_for_new_path(
                                &std::env::home_dir().unwrap_or_default(),
                                Some(&file),
                            );
                            cx.spawn_in(w, async move |this, cx| {
                                let Ok(result) = picker.await else { return };
                                let Some(result) = result.transpose() else {
                                    return;
                                };
                                let saved = result.and_then(|dest| {
                                    let mut from = std::fs::File::open(source)?;
                                    let mut to = std::fs::File::create_new(dest)?;
                                    std::io::copy(&mut from, &mut to)?;
                                    Ok(())
                                });
                                let _ = this.update(cx, |s, cx| {
                                    s.toasts.post(if saved.is_ok() {
                                        "Cover downloaded"
                                    } else {
                                        "Could not save the cover. Choose a new file name."
                                    });
                                    cx.notify();
                                });
                            })
                            .detach();
                        })),
                );
            }
            if !p.locked || emoji::local_path(&p.cover).is_some() {
                cover = cover.child(bar);
            }
        }
        header = header.child(cover);
    }
    if has_icon {
        // Desktop page headers use separate image and emoji boxes.
        let (size, overlap) = page_icon_metrics(&p.icon);
        let top = if has_cover { -overlap } else { PAGE_INSET };
        header = header.child(
            row()
                .id("page-icon")
                .relative()
                .mt(px(top))
                .ml(px(PAGE_ICON_START))
                .size(px(size))
                .flex_shrink_0()
                .track_scroll(&h.icon)
                .justify_center()
                .items_center()
                .rounded(px(size * 0.25))
                .when(!p.locked, |el| {
                    el.cursor_pointer()
                        .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
                        .on_click(cx.listener(|s, _, w, cx| s.open_icon_picker(w, cx)))
                })
                .child(icons::page_symbol(p.display_icon(), size)),
        );
    }
    let top = if has_icon {
        HEADER_AFTER_ICON
    } else if has_cover {
        HEADER_AFTER_COVER
    } else {
        HEADER_TOP
    };
    let mut actions = row()
        .id("page-controls")
        .h(px(HEADER_ACTION_H))
        .ml(px(-1.))
        .flex_shrink_0()
        .track_scroll(&h.controls)
        .opacity(fade)
        .text_color(rgb(MUTED));
    let action = |label: &'static str, glyph: &'static str| {
        button(label)
            .h(px(HEADER_ACTION_H))
            .px(px(6.))
            .gap(px(4.))
            .flex_shrink_0()
            .rounded(px(MENU_RADIUS))
            .text_size(px(MENU_FONT))
            .child(icon(glyph, 16.).text_color(rgb(MUTED)))
            .child(label)
    };
    if (visible || fade > 0.)
        && let Some((space, id)) = context
    {
        actions = actions.children(h.backlinks.control(space, id, cx));
    }
    if (visible || fade > 0.) && !p.locked {
        if !has_icon {
            actions = actions.child(action(ADD_ICON, "add-emoji").on_click(cx.listener(
                |s, _, w, cx| {
                    s.page_mut().icon = emoji::random();
                    s.save(cx);
                    s.open_icon_picker(w, cx)
                },
            )));
        }
        if !has_cover {
            actions = actions.child(action(ADD_COVER, "add-cover").on_click(cx.listener(
                |s, _, _, cx| {
                    let index = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .subsec_nanos() as usize
                        % COVER_COLORS.len();
                    s.page_mut().cover = format!("{:06x}", COVER_COLORS[index]);
                    s.save(cx);
                },
            )));
        }
        if p.comments.is_empty() || p.hide_discussions {
            actions = actions.child(
                action(ADD_COMMENT, "add-comment")
                    .on_click(cx.listener(|s, _, w, cx| s.show(Popup::Comments, w, cx))),
            );
        }
    }
    header.child(actions.mt(px(top)).mb(px(HEADER_BOTTOM)))
}

impl Nori {
    pub(super) fn capture_emoji(&mut self, key: &str, w: &mut Window, cx: &mut Context<Self>) {
        if self.header_key(key, w, cx) {
            cx.stop_propagation();
            w.prevent_default();
        }
    }
    pub(crate) fn inline_picker(&mut self, field: usize, cx: &mut Context<Self>) {
        self.header.previous = Some(self.fields[field].focus_handle(cx));
        self.header.mode = Picker::Emoji;
        self.header.choices = None;
        self.header.focus_visible = true;
        self.header.grid = ScrollHandle::new();
        self.header.results.get_mut().take();
        self.selected = 0;
        self.popup = Some(Popup::InlineEmoji(field));
        cx.notify();
    }
    pub(super) fn react_to_selection(&mut self, i: usize, w: &mut Window, cx: &mut Context<Self>) {
        if self.page().locked || i == 0 || i >= self.fields.len() {
            return;
        }
        self.start_thread(i, false, w, cx);
        self.popup = Some(Popup::Reaction);
        self.header.previous = None;
        self.select_picker(Picker::Emoji, w, cx);
    }
    pub(super) fn pick_callout_icon(
        &mut self,
        key: crate::block::BlockId,
        anchor: Bounds<Pixels>,
        menu: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.page().locked {
            return;
        }
        let Some(index) = self
            .page()
            .blocks
            .iter()
            .position(|b| b.key == key && b.kind == Kind::Callout)
        else {
            return;
        };
        let value = self.page().blocks[index].callout_symbol();
        let mode = if menu {
            Picker::Emoji
        } else {
            Picker::for_symbol(value)
        };
        self.header.previous = if menu {
            Some(
                self.fields[self.page().content_index(index) + 1]
                    .read(cx)
                    .focus_handle(cx),
            )
        } else {
            w.focused(cx)
        };
        self.header.callout_anchor = anchor;
        self.show(Popup::CalloutIcon(key, menu), w, cx);
        self.select_picker(mode, w, cx);
    }

    pub(super) fn open_icon_picker(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.page().locked {
            return;
        }
        let mode = Picker::for_symbol(&self.page().icon);
        self.header.previous = w.focused(cx);
        self.show(Popup::Icons, w, cx);
        self.select_picker(mode, w, cx);
    }
    pub(super) fn pick_workspace_icon(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.header.previous = w.focused(cx);
        self.settings.picking = true;
        let mode = Picker::for_symbol(&self.workspace.preferences.icon);
        self.select_picker(mode, w, cx)
    }
    fn dismiss_picker(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let reaction = self.popup == Some(Popup::Reaction);
        if self.workspace_picker() {
            self.settings.picking = false
        } else {
            self.popup = None
        }
        self.page_ui.input.update(cx, |q, _| q.menu_filter = false);
        self.header.results.get_mut().take();
        self.header.choices = None;
        self.header.sub_layer = Default::default();
        if reaction {
            self.discard_thread(w, cx);
            return;
        }
        self.header
            .previous
            .take()
            .unwrap_or_else(|| self.focus.clone())
            .focus(w, cx);
        cx.notify()
    }
    fn select_picker(&mut self, mode: Picker, w: &mut Window, cx: &mut Context<Self>) {
        self.header.results.get_mut().take();
        self.header.mode = mode;
        self.header.choices = None;
        self.header.focus_visible = false;
        self.selected = 0;
        self.header.grid = ScrollHandle::new();
        self.page_ui.input.update(cx, |q, cx| {
            q.menu_filter = true;
            q.placeholder(PICK_FILTER);
            q.set(String::new(), w, cx);
            if mode != Picker::Custom {
                q.focus_at(0, w, cx);
            }
        });
        if mode == Picker::Custom {
            self.focus.focus(w, cx);
        }
        cx.notify();
    }
    fn set_page_icon(&mut self, value: String, w: &mut Window, cx: &mut Context<Self>) {
        if !self.workspace_picker() && self.page().locked {
            return;
        }
        self.workspace
            .media
            .record(&value, &mut self.workspace.recent_emojis);
        if let Some(Popup::InlineEmoji(field)) = self.popup {
            self.header.previous = None;
            self.header.results.get_mut().take();
            self.header.choices = None;
            self.header.sub_layer = Default::default();
            self.accept_command(field, false, w, cx);
            self.replace_inline(field, &value, w, cx);
            self.save(cx);
            return;
        }
        if self.popup == Some(Popup::Reaction) {
            self.comment.update(cx, |f, cx| f.set(value, w, cx));
            self.page_ui.input.update(cx, |q, _| q.menu_filter = false);
            self.header.results.get_mut().take();
            self.header.choices = None;
            self.header.sub_layer = Default::default();
            self.submit_thread(w, cx);
            return;
        }
        self.write_symbol(value);
        self.dismiss_picker(w, cx);
        self.save(cx)
    }
    fn write_symbol(&mut self, value: String) {
        if let Some(Popup::CalloutIcon(key, _)) = self.popup {
            self.workspace.set_callout_icon(self.id(), key, value);
        } else if self.workspace_picker() {
            self.workspace.preferences.icon = value
        } else {
            self.page_mut().icon = value
        }
    }
    fn shuffle_symbol(&mut self, cx: &mut Context<Self>) {
        if self.workspace_picker() || !self.page().locked {
            let symbol = if self.header.mode == Picker::Emoji {
                emoji::random()
            } else {
                let color = self.workspace.media.color().unwrap_or_else(|| {
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .subsec_nanos() as usize
                        % MEDIA_PALETTE.len()
                });
                picker::icon_value(tab_icons::random_key(), color)
            };
            self.write_symbol(symbol);
            self.save(cx);
        }
    }
    // Filtering thousands of English keywords is independent of scrolling,
    // hover, focus rings and the popup entrance animation.
    fn header_grid(&self, cx: &App) -> std::rc::Rc<Grid> {
        let query: SharedString = if matches!(self.popup, Some(Popup::InlineEmoji(_))) {
            self.slash.query.clone().into()
        } else {
            self.page_ui.input.read(cx).content.clone()
        };
        let mode = self.header.mode;
        let mut cache = self.header.results.borrow_mut();
        if let Some(prev) = cache.as_ref()
            && mode == prev.mode
            && query == prev.query
        {
            return prev.grid.clone();
        }
        let grid = std::rc::Rc::new(self.build_header_grid(query.trim()));
        *cache = Some(PickerResults {
            mode,
            query,
            grid: grid.clone(),
        });
        grid
    }
    fn build_header_grid(&self, query: &str) -> Grid {
        let prefs = &self.workspace.media;
        if self.header.mode == Picker::Icon {
            return Grid::build(query, &prefs.recent_icons);
        }
        let mut grid = Grid::default();
        if query.is_empty() {
            grid.section(
                PICK_RECENT,
                self.workspace.recent_emojis.iter().filter_map(|key| {
                    DATA.positions
                        .get_key_value(key)
                        .map(|(key, _)| key.as_str())
                }),
            );
            for (name, keys) in &DATA.groups {
                grid.section(name, keys.iter().map(String::as_str));
            }
        } else {
            for (label, keys) in emoji::filtered(query, prefs, PICK_COLS as usize) {
                grid.section(label, keys.into_iter())
            }
        }
        grid
    }
    fn icon_value(&self, key: &'static str) -> String {
        if self.header.mode == Picker::Icon {
            picker::icon_value(key, self.workspace.media.color().unwrap_or_default())
        } else {
            emoji::variation(key, self.workspace.media.tone()).to_owned()
        }
    }
    pub(crate) fn header_input(&mut self, event: &Edit, w: &mut Window, cx: &mut Context<Self>) {
        if self.header.choices.is_some() {
            return;
        }
        match event {
            Edit::Change => {
                self.selected = 0;
                self.header.focus_visible = false;
                self.header.grid.set_offset(Point::default());
            }
            Edit::Collapse(right) => self.navigate_grid(if *right { 1 } else { -1 }, 0, cx),
            Edit::Step(d) => self.navigate_grid(0, *d, cx),
            Edit::Submit => self.submit_grid(w, cx),
            _ => return,
        }
        cx.notify()
    }
    pub(crate) fn header_key(&mut self, key: &str, w: &mut Window, cx: &mut Context<Self>) -> bool {
        if key == "escape" && self.popup.is_none() && self.header.position.take().is_some() {
            self.header.drag = None;
            cx.notify();
            return true;
        }
        if !self.workspace_picker()
            && !matches!(
                self.popup,
                Some(
                    Popup::Icons
                        | Popup::CalloutIcon(..)
                        | Popup::Reaction
                        | Popup::InlineEmoji(_)
                        | Popup::Cover
                )
            )
        {
            return false;
        }
        if self.header.choices.is_some() {
            self.choices_key(key, w, cx);
            return true;
        }
        if key == "escape" {
            self.dismiss_picker(w, cx);
            return true;
        }
        if matches!(self.popup, Some(Popup::InlineEmoji(_))) && !self.slash.emoji_visible() {
            return false;
        }
        if self.popup == Some(Popup::Cover) || self.header.mode == Picker::Custom {
            return false;
        }
        match key {
            "up" | "down" => {
                self.header_input(&Edit::Step(if key == "down" { 1 } else { -1 }), w, cx)
            }
            "left" | "right"
                if self.page_ui.input.read(cx).content.is_empty() || self.header.focus_visible =>
            {
                self.navigate_grid(if key == "right" { 1 } else { -1 }, 0, cx);
                cx.notify()
            }
            "enter" => self.submit_grid(w, cx),
            _ => return false,
        }
        true
    }
    fn image_file(&mut self, cover: bool, w: &mut Window, cx: &mut Context<Self>) {
        let id = self.id();
        let prompt = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Choose image".into()),
        });
        let workspace_icon = self.workspace_picker();
        let callout = match self.popup {
            Some(Popup::CalloutIcon(key, _)) => Some(key),
            _ => None,
        };
        self.dismiss_picker(w, cx);
        cx.spawn_in(w, async move |weak, cx| {
            let Ok(Ok(Some(paths))) = prompt.await else {
                return;
            };
            let Some(path) = paths.first() else {
                return;
            };
            let value = format!("file:{}", path.display());
            let supported = emoji::local_path(&value).is_some()
                && path.extension().is_some_and(|ext| {
                    matches!(
                        ext.to_string_lossy().to_lowercase().as_str(),
                        "jpg" | "jpeg" | "webp" | "png" | "gif"
                    )
                });
            let _ = weak.update(cx, |s, cx| {
                if !supported {
                    s.toasts
                        .post("Choose a PNG, JPEG, GIF or WebP file on this PC");
                    cx.notify();
                    return;
                }
                if workspace_icon {
                    s.workspace.preferences.icon = value;
                    s.save(cx);
                    return;
                }
                if s.id() != id || s.page().locked {
                    return;
                }
                if let Some(key) = callout {
                    if !s.workspace.set_callout_icon(id, key, value) {
                        return;
                    }
                } else if cover {
                    s.page_mut().cover_position = None;
                    s.page_mut().cover = value;
                } else {
                    s.page_mut().icon = value;
                }
                s.save(cx);
            });
        })
        .detach();
    }
}
