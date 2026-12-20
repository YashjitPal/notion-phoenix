use super::*;
use crate::page_menu::{Command as C, Entry, children, commands};
use std::time::Duration;

#[derive(Default)]
pub(crate) struct PageActions {
    switches: std::collections::HashMap<C, (Tween, Tween)>,
    root: Option<usize>,
    child: Option<usize>,
    inline: bool,
    leaf: Option<usize>,
    pub(super) hover: Option<Task<()>>,
    pub(super) pending: Option<(usize, usize)>,
    pub(super) last: Option<Point<Pixels>>,
    pub(crate) grip: Option<Bounds<Pixels>>,
    pub(crate) branch: ScrollHandle,
    pub(crate) leaf_panel: ScrollHandle,
    pub(crate) version: usize,
    pub(crate) versions: ScrollHandle,
}
impl PageActions {
    pub(crate) fn reset(&mut self) {
        *self = Self::default()
    }
    pub(crate) fn cancel_hover(&mut self) {
        self.hover = None;
        self.pending = None;
    }
}

fn separator() -> Div {
    div()
        .mx(px(MENU_PAD))
        .my(px(MENU_PAD))
        .h(px(1.))
        .flex_shrink_0()
        .bg(rgb(BORDER))
}
pub(super) fn caption(label: &'static str) -> Div {
    div()
        .flex_shrink_0()
        .pt(px(CAPTION_TOP))
        .pb(px(CAPTION_BOTTOM))
        .px(px(MENU_INSET))
        .text_color(rgb(LABEL))
        .font_weight(FontWeight(CAPTION_WEIGHT))
        .text_size(px(CAPTION_FONT))
        .line_height(px(CAPTION_FONT * MENU_LINE_PCT / 100.))
        .child(label)
}
pub(super) fn toggle(on: bool, motion: &mut (Tween, Tween), w: &mut Window, cx: &App) -> Div {
    let t = motion.0.animate(f32::from(on), SWITCH_BG_MS, w, cx);
    let x = motion.1.animate(f32::from(on), SWITCH_KNOB_MS, w, cx);
    let mut color = rgba(SWITCH_OFF);
    let target = rgb(SWITCH_ON);
    // Interpolate premultiplied sRGB to match the browser's translucent track.
    let alpha = color.a + (1. - color.a) * t;
    let mix = |from: f32, to: f32| (from * color.a * (1. - t) + to * t) / alpha;
    color.r = mix(color.r, target.r);
    color.g = mix(color.g, target.g);
    color.b = mix(color.b, target.b);
    color.a = alpha;
    row()
        .w(px(SWITCH_WIDTH))
        .h(px(SWITCH_HEIGHT))
        .p(px(SWITCH_PAD))
        .rounded_full()
        .flex_shrink_0()
        .bg(color)
        .child(
            div()
                .relative()
                .left(px((SWITCH_SHIFT - 2. * SWITCH_PAD) * x))
                .size(px(SWITCH_HEIGHT - 2. * SWITCH_PAD))
                .rounded_full()
                .bg(rgb(0xffffff)),
        )
}
fn advance(index: Option<usize>, delta: isize, n: usize) -> Option<usize> {
    if n == 0 {
        return None;
    }
    Some(match index {
        Some(i) => (i as isize + delta).rem_euclid(n as isize) as usize,
        None if delta < 0 => n - 1,
        None => 0,
    })
}
fn root_popup(p: Option<Popup>) -> bool {
    matches!(p, Some(Popup::Options | Popup::Appearance | Popup::More))
}
pub(super) fn on_path(prev: Point<Pixels>, next: Point<Pixels>, panel: Bounds<Pixels>) -> bool {
    if panel.size.width == px(0.) || prev.x == next.x {
        return false;
    }
    let x = if prev.x >= panel.right() {
        panel.right()
    } else {
        panel.left()
    };
    let d = f32::from(x - prev.x) / f32::from(next.x - prev.x);
    if d < 1. {
        return false;
    }
    let y = prev.y + (next.y - prev.y) * d;
    panel.top() <= y && y <= panel.bottom()
}

impl Nori {
    pub(crate) fn duplicate(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let id = self.duplicate_page(self.id(), cx);
        self.open(id, false, w, cx);
    }
    fn page_commands(&self, cx: &App) -> Vec<Entry> {
        commands(
            self.action_query.read(cx).content.as_str(),
            self.page().locked,
        )
    }
    fn branch_parent(&self) -> Option<C> {
        match self.popup {
            Some(Popup::Appearance) => Some(C::Layout),
            Some(Popup::More) => Some(C::More),
            _ => None,
        }
    }
    fn set_branch(&mut self, cmd: C, keyboard: bool) {
        self.page_actions.cancel_hover();
        self.page_actions.leaf = None;
        self.page_actions.inline = false;
        self.page_actions.child = keyboard.then_some(0);
        self.popup = Some(match cmd {
            C::Layout => Popup::Appearance,
            C::More => Popup::More,
            _ => Popup::Options,
        });
    }
    fn hover_command(
        &mut self,
        depth: usize,
        index: usize,
        cmd: C,
        pos: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        let state = &mut self.page_actions;
        let previous = state.last.replace(pos);
        if depth == 2 {
            state.cancel_hover();
            if state.leaf != Some(index) {
                state.leaf = Some(index);
                cx.notify()
            }
            return;
        }
        let active = if depth == 0 { state.root } else { state.child };
        let open = if depth == 0 {
            self.popup != Some(Popup::Options)
        } else {
            state.inline
        };
        let opening = cmd.nested() && cmd.allowed(self.page().locked);
        let state = &mut self.page_actions;
        if active == Some(index) && open == opening {
            state.cancel_hover();
            return;
        }
        if state.pending == Some((depth, index)) {
            return;
        }
        let bounds = if depth == 0 {
            state.branch.bounds()
        } else {
            state.leaf_panel.bounds()
        };
        let aiming = open && previous.is_some_and(|p| on_path(p, pos, bounds));
        state.cancel_hover();
        if !aiming {
            if depth == 0 {
                state.root = Some(index)
            } else {
                state.child = Some(index)
            }
            cx.notify();
        }
        if !open && !opening {
            return;
        }
        let delay = if aiming {
            EXTENSION_AIM_MS
        } else if opening {
            EXTENSION_OPEN_MS
        } else {
            EXTENSION_CLOSE_MS
        };
        let timer = cx
            .background_executor()
            .timer(Duration::from_millis(delay as u64));
        state.pending = Some((depth, index));
        state.hover = Some(cx.spawn(async move |weak, cx| {
            timer.await;
            let _ = weak.update(cx, |s, cx| {
                if !root_popup(s.popup) || s.page_actions.pending.take() != Some((depth, index)) {
                    return;
                }
                if depth == 0 {
                    s.page_actions.root = Some(index);
                    s.set_branch(if opening { cmd } else { C::Link }, false);
                } else if s.popup == Some(Popup::Appearance) {
                    s.page_actions.child = Some(index);
                    s.page_actions.inline = opening;
                    s.page_actions.leaf = None;
                }
                cx.notify()
            });
        }));
    }

    pub(crate) fn page_action_key(
        &mut self,
        key: &str,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.popup == Some(Popup::Versions) {
            if matches!(key, "down" | "up") {
                let count = self
                    .editor_state
                    .history
                    .get(&self.id())
                    .map_or(0, |h| h.len());
                self.page_actions.version = self
                    .page_actions
                    .version
                    .saturating_add_signed(if key == "down" { 1 } else { -1 })
                    .min(count);
                self.page_actions
                    .versions
                    .scroll_to_item(self.page_actions.version);
                cx.notify();
                return true;
            }
            return false;
        }
        if !root_popup(self.popup) {
            return false;
        }
        if matches!(key, "left" | "escape") && self.popup != Some(Popup::Options) {
            self.page_actions.cancel_hover();
            if self.page_actions.inline {
                self.page_actions.inline = false;
                self.page_actions.leaf = None;
            } else {
                self.popup = Some(Popup::Options);
                self.page_actions.child = None;
            }
            cx.notify();
            return true;
        }
        if key == "right" && self.action_query.read(cx).content.is_empty() {
            self.page_actions.cancel_hover();
            if let Some(parent) = self.branch_parent() {
                if self.page_actions.child.is_none() {
                    self.page_actions.child = Some(0)
                } else if self
                    .page_actions
                    .child
                    .and_then(|i| children(parent, self.page().locked).get(i).copied())
                    == Some(C::Inline)
                {
                    self.page_actions.inline = true;
                    self.page_actions.leaf = Some(usize::from(self.page().minimal_comments));
                }
            } else if let Some(entry) = self
                .page_actions
                .root
                .and_then(|i| self.page_commands(cx).get(i).copied())
                && entry.command.nested()
                && entry.command.allowed(self.page().locked)
            {
                self.set_branch(entry.command, true);
            } else {
                return false;
            }
            cx.notify();
            return true;
        }
        false
    }

    pub(crate) fn action_input(&mut self, e: &Edit, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(Popup::Block(i) | Popup::BlockSub(i, _)) = self.popup {
            self.block_input(i, e, w, cx);
            return;
        }
        if !root_popup(self.popup) {
            return;
        }
        self.page_actions.cancel_hover();
        let list = self.page_commands(cx);
        let sub = self.branch_parent();
        let parent = if self.page_actions.inline {
            Some(C::Inline)
        } else {
            sub
        };
        let options = parent
            .map(|c| children(c, self.page().locked))
            .unwrap_or_default();
        match e {
            Edit::Change => {
                self.popup = Some(Popup::Options);
                self.page_actions.reset();
                self.page_actions.root = (!self.action_query.read(cx).content.is_empty()
                    && !list.is_empty())
                .then_some(0);
                self.action_scroll.scroll_to_top_of_item(0);
            }
            Edit::Step(delta) if self.page_actions.inline => {
                self.page_actions.leaf = advance(self.page_actions.leaf, *delta, options.len());
            }
            Edit::Step(delta) if sub.is_some() && self.page_actions.child.is_some() => {
                let next = advance(self.page_actions.child, *delta, options.len());
                self.page_actions.child = next;
                if let Some(i) = next {
                    self.page_actions
                        .branch
                        .scroll_to_item(if sub == Some(C::Layout) {
                            if i < 3 { 1 } else { i + 1 }
                        } else {
                            i
                        });
                }
            }
            Edit::Step(delta) => {
                self.popup = Some(Popup::Options);
                self.page_actions.root = advance(self.page_actions.root, *delta, list.len());
                if let Some(i) = self.page_actions.root {
                    self.action_scroll.scroll_to_item(list[i].item)
                }
            }
            Edit::Submit | Edit::Split(_) => {
                let selected = if self.page_actions.inline {
                    self.page_actions.leaf.and_then(|i| options.get(i).copied())
                } else if let Some(i) = self.page_actions.child {
                    options.get(i).copied()
                } else {
                    self.page_actions
                        .root
                        .and_then(|i| list.get(i).map(|e| e.command))
                };
                if let Some(command) = selected {
                    self.run_page_action(command, w, cx)
                }
            }
            _ => {}
        }
        cx.notify()
    }

    fn run_page_action(&mut self, cmd: C, w: &mut Window, cx: &mut Context<Self>) {
        self.page_actions.cancel_hover();
        if cmd.disabled(self.page().locked).is_some() {
            return;
        }
        if cmd.nested() {
            if cmd == C::Inline {
                self.page_actions.inline = true;
                self.page_actions.leaf = Some(usize::from(self.page().minimal_comments));
            } else {
                self.set_branch(cmd, true)
            }
            cx.notify();
            return;
        }
        let stay = self.popup == Some(Popup::Appearance) || cmd == C::Lock;
        if !stay {
            self.popup = None;
            self.focus.focus(w, cx);
        }
        match cmd {
            C::Link => self.copy_local_link(cx),
            C::Contents => crate::clipboard::write(
                cx,
                ClipboardItem::new_string(self.page().markdown(&self.workspace.pages)),
            ),
            C::Duplicate => self.duplicate(w, cx),
            C::Move => self.open_page_input(
                Popup::Destination(crate::pages::Destination::Move(self.id())),
                w,
                cx,
            ),
            C::History => {
                self.page_actions.version = 0;
                self.show(Popup::Versions, w, cx)
            }
            C::Trash => self.trash_current(w, cx),
            C::Offline => self.toasts.post("All local pages are available offline"),
            C::Undo => self.history_step(false, w, cx),
            C::Present => self.presentation = Some(0),
            C::Import => self.import_page(w, cx),
            C::Export => self.export_page(w, cx),
            _ => {
                let page = self.page_mut();
                match cmd {
                    C::Lock => page.locked = !page.locked,
                    C::Small => page.small = !page.small,
                    C::Wide => {
                        page.wide = !page.full_width();
                        page.width_override = Some(page.wide);
                    }
                    C::ContentsList => page.toc = Some(!page.toc.unwrap_or(true)),
                    C::Discussions => page.hide_discussions = !page.hide_discussions,
                    C::Default | C::Minimal => page.minimal_comments = cmd == C::Minimal,
                    _ => {
                        if let Some(i) = cmd.font() {
                            page.font = i
                        } else {
                            return;
                        }
                    }
                }
                self.save(cx)
            }
        }
        cx.notify()
    }

    fn action_row(
        &mut self,
        frame: MenuFrame,
        cmd: C,
        index: usize,
        depth: usize,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let &(_, _, label, glyph, key, _) = cmd.spec();
        let selected = match depth {
            0 => self.page_actions.root,
            1 => self.page_actions.child,
            _ => self.page_actions.leaf,
        };
        let p = self.page();
        let disabled = cmd.disabled(p.locked);
        let active = selected == Some(index);
        let mut row = frame
            .item(("page-command", cmd as usize))
            .when(active, |el| el.bg(rgb(HOVER)))
            .when_some(disabled, |el, hint| {
                el.tip(hint, None, TipPlacement::Above, TIP_DELAY)
                    .cursor_default()
                    .opacity(0.48)
            })
            .when(cmd == C::Present, |el| {
                el.tip(
                    ACTION_PRESENT_HINT,
                    Some(ACTION_PRESENT_TIP),
                    TipPlacement::Above,
                    TIP_DELAY,
                )
            })
            .on_mouse_move(cx.listener(move |s, e: &MouseMoveEvent, _, cx| {
                s.hover_command(depth, index, cmd, e.position, cx)
            }))
            .on_click(cx.listener(move |s, _, w, cx| {
                cx.stop_propagation();
                match depth {
                    0 => s.page_actions.root = Some(index),
                    1 => s.page_actions.child = Some(index),
                    _ => s.page_actions.leaf = Some(index),
                }
                s.run_page_action(cmd, w, cx)
            }))
            .when(!glyph.is_empty(), |el| {
                el.child(icon(glyph, SEARCH_BTN_ICON).text_color(rgb(TEXT)))
            })
            .child(div().flex_1().min_w_0().truncate().child(label));
        let flag = match cmd {
            C::Offline => Some(true),
            C::Lock => Some(p.locked),
            C::Small => Some(p.small),
            C::Wide => Some(p.full_width()),
            C::ContentsList => Some(p.toc.unwrap_or(true)),
            C::Discussions => Some(!p.hide_discussions),
            _ => None,
        };
        if let Some(on) = flag {
            let motion = self
                .page_actions
                .switches
                .entry(cmd)
                .or_insert_with(|| (Tween::default(), Tween::ease_out()));
            row = row.child(toggle(on, motion, w, cx))
        } else if cmd.nested() || cmd == C::Notify {
            row = row.child(icon("page-next", 16.))
        } else if !key.is_empty() {
            row = row.child(
                div()
                    .text_size(px(CAPTION_FONT))
                    .text_color(rgb(MUTED))
                    .flex_shrink_0()
                    .child(key),
            )
        } else if cmd.font() == Some(p.font)
            || (cmd == C::Minimal && p.minimal_comments)
            || (cmd == C::Default && !p.minimal_comments)
        {
            row = row.child(icon("sec-check", 16.).text_color(rgb(MENU_SELECTED_ICON)));
        }
        row
    }
    fn font_row(&mut self, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let mut fonts = row().flex_shrink_0().px(px(FONT_ROW_PAD)).justify_between();
        for (i, cmd) in [C::DefaultFont, C::Serif, C::Mono].into_iter().enumerate() {
            let selected = self.page().font == i;
            let amount = self.font_color[i].animate(f32::from(selected), FONT_MS, w, cx);
            let tint = Hsla::from(rgb(TEXT)).blend(Hsla::from(rgb(FONT_SELECTED).opacity(amount)));
            let font = ["Segoe UI Variable Display", "Georgia", "Consolas"][i];
            let size = [FONT_DEFAULT, FONT_SERIF, FONT_MONO][i];
            let top = [FONT_DEFAULT_TOP, 0., FONT_MONO_TOP][i];
            let sample = row()
                .h(px(FONT_SAMPLE_H))
                .relative()
                .top(px(top))
                .font_family(font)
                .text_size(px(size))
                .line_height(px(if i == 1 { FONT_SERIF_LINE } else { size }))
                .child("A")
                .child(
                    div()
                        .when(i == 2, |el| el.ml(px(FONT_MONO_TRACK)))
                        .child("g"),
                );
            fonts = fonts.child(
                column()
                    .id(("font", i))
                    .flex_1()
                    .items_center()
                    .cursor_pointer()
                    .rounded(px(FONT_RADIUS))
                    .p(px(FONT_SAMPLE_PAD))
                    .pt(px(FONT_PAD))
                    .text_color(tint)
                    .when(self.page_actions.child == Some(i), |el| el.bg(rgb(HOVER)))
                    .tip(FONT_TOOLTIPS[i], None, TipPlacement::Below, FONT_TIP_MS)
                    .on_mouse_move(cx.listener(move |s, e: &MouseMoveEvent, _, cx| {
                        s.hover_command(1, i, cmd, e.position, cx)
                    }))
                    .child(sample)
                    .child(
                        div()
                            .mt(px(FONT_LABEL_GAP))
                            .text_size(px(CAPTION_FONT))
                            .line_height(px(CAPTION_FONT))
                            .child(cmd.spec().2),
                    )
                    .on_click(cx.listener(move |s, _, w, cx| {
                        cx.stop_propagation();
                        s.run_page_action(cmd, w, cx)
                    })),
            );
        }
        fonts
    }

    fn submenu(&mut self, parent: C, w: &mut Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let frame = MenuFrame::OPAQUE;
        let layout = parent == C::Layout;
        let mut panel = frame
            .panel()
            .id("page-submenu")
            .occlude()
            .w(px(if layout { APPEARANCE_WIDTH } else { MORE_WIDTH }))
            .max_h(w.viewport_size().height - px(2. * MENU_PAD))
            .overflow_y_scroll()
            .track_scroll(&self.page_actions.branch)
            .on_mouse_move(cx.listener(|s, _, _, _| {
                if s.page_actions.pending.is_some_and(|(d, _)| d == 0) {
                    s.page_actions.cancel_hover()
                }
            }))
            .on_click(|_, _, cx| cx.stop_propagation());
        if layout {
            panel = panel
                .child(caption(ACTION_FONTS))
                .child(self.font_row(w, cx))
                .child(separator())
                .child(caption(ACTION_APPEARANCE));
        }
        for (index, cmd) in children(parent, self.page().locked).into_iter().enumerate() {
            if cmd.font().is_none() {
                panel = panel.child(self.action_row(frame, cmd, index, 1, w, cx))
            }
        }
        panel
    }

    pub(super) fn action_filter(&self, popup: Popup, cx: &mut Context<Self>) -> Div {
        let empty = self.action_query.read(cx).content.is_empty();
        row()
            .h(px(30.))
            .flex_shrink_0()
            .mx(px(5.))
            .mt(px(MENU_INPUT_PAD - MENU_PAD))
            .mb(px(MENU_INPUT_PAD + MENU_PAD))
            .rounded(px(7.))
            .px(px(7.))
            .gap(px(6.))
            .border_2()
            .border_color(rgb(BLUE))
            .bg(rgb(0x2d2c2b))
            .child(icon("page-search", 16.))
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .line_height(px(20.))
                    .child(self.action_query.clone()),
            )
            .when(!empty, |el| {
                el.child(
                    button("clear-actions")
                        .size(px(18.))
                        .justify_center()
                        .px_0()
                        .child(icon("sec-remove", 14.))
                        .on_click(cx.listener(move |s, _, w, cx| {
                            cx.stop_propagation();
                            let grip = s.page_actions.grip;
                            s.show(popup, w, cx);
                            s.page_actions.grip = grip;
                        })),
                )
            })
    }

    pub(super) fn page_actions(
        &mut self,
        frame: MenuFrame,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let mut panel = MenuFrame::OPAQUE
            .panel()
            .id("page-options")
            .occlude()
            .w(px(ACTIONS_WIDTH))
            .max_h(px((f32::from(w.viewport_size().height) - tab_height(w))
                * ACTIONS_HEIGHT
                / 100.))
            .overflow_y_scroll()
            .track_scroll(&self.action_scroll)
            .on_click(|_, _, cx| cx.stop_propagation());
        let empty = self.action_query.read(cx).content.is_empty();
        panel = panel.child(self.action_filter(Popup::Options, cx));
        let list = self.page_commands(cx);
        for (index, entry) in list.iter().enumerate() {
            if let Some(label) = entry.header {
                if label.is_empty() {
                    panel = panel.child(separator());
                } else {
                    let mut header = caption(label);
                    if index > 0 {
                        header = header
                            .mt(px(MENU_PAD))
                            .border_t_1()
                            .border_color(rgb(BORDER))
                    }
                    panel = panel.child(header);
                }
            }
            panel = panel.child(self.action_row(frame, entry.command, index, 0, w, cx));
        }
        if list.is_empty() {
            panel = panel.child(caption(ACTION_EMPTY))
        }
        if empty {
            panel = panel.child(separator()).child(self.page_details())
        }
        let mut pair = row()
            .id("page-action-pair")
            .items_start()
            .max_h_full()
            .child(self.popup_layers[0].wrap(panel, Origin::TopRight, frame));
        if let Some(parent) = self.branch_parent()
            && let Some(entry) = list.iter().find(|r| r.command == parent)
            && let Some(mut origin) = self.action_scroll.bounds_for_item(entry.item)
        {
            origin.origin += self.action_scroll.offset();
            let branch = self.popup_layers[1].frame(self.popup.unwrap(), w, cx);
            let submenu = self.submenu(parent, w, cx);
            pair = pair.child(
                anchored()
                    .attach(origin, Anchor::LeftCenter)
                    .anchor(Anchor::RightCenter)
                    .child(self.popup_layers[1].wrap(submenu, Origin::Fade, branch)),
            );
            if self.page_actions.inline
                && parent == C::Layout
                && let Some(mut origin) = self.page_actions.branch.bounds_for_item(8)
            {
                origin.origin += self.page_actions.branch.offset();
                let leaf = self.popup_layers[2].frame(self.popup.unwrap(), w, cx);
                let mut choices = MenuFrame::OPAQUE
                    .panel()
                    .id("inline-comments")
                    .occlude()
                    .w(px(INLINE_WIDTH))
                    .track_scroll(&self.page_actions.leaf_panel)
                    .on_click(|_, _, cx| cx.stop_propagation());
                for (index, cmd) in children(C::Inline, false).into_iter().enumerate() {
                    choices = choices.child(self.action_row(frame, cmd, index, 2, w, cx));
                }
                pair = pair.child(
                    anchored()
                        .attach(origin, Anchor::LeftCenter)
                        .anchor(Anchor::RightCenter)
                        .child(self.popup_layers[2].wrap(choices, Origin::Fade, leaf)),
                );
            }
        }
        pair
    }

    fn page_details(&self) -> Div {
        let page = self.page();
        let mut words = 0;
        for b in &page.blocks {
            if let Some(table) = &b.table {
                words += table
                    .rows
                    .iter()
                    .flatten()
                    .map(|c| c.text.split_whitespace().count())
                    .sum::<usize>();
            } else {
                words += self.workspace.visible_text(b).split_whitespace().count();
            }
        }
        column()
            .p(px(MENU_INSET))
            .gap(px(3.))
            .text_color(rgb(MUTED))
            .text_size(px(CAPTION_FONT))
            .line_height(px(16.))
            .flex_shrink_0()
            .child(div().font_weight(FontWeight::MEDIUM).child(ACTION_METADATA))
            .child("You")
            .when(page.edited.is_some(), |el| el.child(page.edited_label()))
            .when(words > 0, |el| {
                el.child(if words == 1 {
                    "1 word".to_string()
                } else {
                    format!("{words} words")
                })
            })
    }

    pub(super) fn discussions(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let mut section = column()
            .id("page-discussions")
            .mt(px(12.))
            .gap(px(8.))
            .pb(px(12.))
            .border_b_1()
            .border_color(rgb(BORDER))
            .font_weight(FontWeight::NORMAL)
            .text_size(px(MENU_FONT))
            .line_height(px(21.))
            .cursor_pointer()
            .on_click(cx.listener(|s, _, w, cx| {
                cx.stop_propagation();
                s.show(Popup::Comments, w, cx)
            }));
        for text in &self.page().comments {
            section = section.child(
                row()
                    .items_start()
                    .gap(px(8.))
                    .child(
                        row()
                            .rounded_full()
                            .bg(rgb(HOVER))
                            .size(px(22.))
                            .justify_center()
                            .text_size(px(12.))
                            .child("Y"),
                    )
                    .child(
                        column()
                            .flex_1()
                            .min_w_0()
                            .child(div().font_weight(FontWeight::SEMIBOLD).child("You"))
                            .child(text.clone()),
                    ),
            );
        }
        section.child(div().text_color(rgb(MUTED)).child(ADD_COMMENT))
    }

    fn restore_version(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let steps = self.page_actions.version;
        if steps == 0 || self.page().locked {
            return;
        }
        let Some(snapshot) = self
            .editor_state
            .history
            .get(&self.id())
            .and_then(|history| history.snapshot(self.page(), steps))
        else {
            return;
        };
        let current = self.page_mut();
        current.title = snapshot.title;
        current.blocks = snapshot.blocks;
        current.mark_edited();
        self.popup = None;
        self.rebuild(w, cx);
        self.focus.focus(w, cx);
        self.save(cx);
    }

    pub(super) fn versions(&self, w: &Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let history = self.editor_state.history.get(&self.id());
        let count = history.map_or(0, |h| h.len());
        let at = self.page_actions.version.min(count);
        let snapshot = history.and_then(|h| h.snapshot(self.page(), at));
        let page = snapshot.as_ref().unwrap_or(self.page());
        let mut list = column()
            .id("versions")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.page_actions.versions);
        for i in 0..=count {
            list = list.child(
                button(("version", i))
                    .flex_shrink_0()
                    .px(px(10.))
                    .when(at == i, |el| el.bg(rgb(HOVER)))
                    .child(if i == 0 {
                        "Current version".into()
                    } else {
                        format!("{} edit{} ago", i, if i == 1 { "" } else { "s" })
                    })
                    .on_click(cx.listener(move |s, _, _, cx| {
                        cx.stop_propagation();
                        s.page_actions.version = i;
                        cx.notify()
                    })),
            );
        }
        let mut preview = column()
            .id(("version-preview", at))
            .flex_1()
            .h_full()
            .min_w_0()
            .overflow_y_scroll()
            .gap(px(8.))
            .p(px(32.))
            .bg(rgb(CANVAS))
            .font_family(page.font_family())
            .text_size(px(16.))
            .child(
                div()
                    .text_size(px(30.))
                    .font_weight(FontWeight::BOLD)
                    .child(page.name().to_owned()),
            );
        for block in &page.blocks {
            let text = if let Some(table) = &block.table {
                table
                    .rows
                    .iter()
                    .map(|row| {
                        row.iter()
                            .map(|c| c.text.as_str())
                            .collect::<Vec<_>>()
                            .join("   ")
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            } else {
                self.workspace.visible_text(block).into_owned()
            };
            preview = preview.child(
                div()
                    .ml(px(18. * f32::from(block.level)))
                    .flex_shrink_0()
                    .when(
                        matches!(
                            block.kind,
                            Kind::Heading | Kind::Heading3 | Kind::Subheading | Kind::Heading4
                        ),
                        |el| el.text_size(px(20.)).font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(text),
            );
        }
        let aside = column()
            .w(px(244.))
            .h_full()
            .p(px(12.))
            .gap(px(8.))
            .child(
                row()
                    .justify_between()
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .child(C::History.spec().2),
                    )
                    .child(tool("sec-remove").on_click(cx.listener(|s, _, w, cx| {
                        s.popup = None;
                        s.focus.focus(w, cx);
                        cx.notify()
                    }))),
            )
            .child(caption("This session"))
            .child(list)
            .when(at > 0 && !self.page().locked, |el| {
                el.child(
                    button("restore-version")
                        .bg(rgb(BLUE))
                        .justify_center()
                        .child("Restore this version")
                        .on_click(cx.listener(Self::restore_click)),
                )
            });
        let view = w.viewport_size();
        row()
            .id("dismiss-history")
            .absolute()
            .inset_0()
            .occlude()
            .justify_center()
            .bg(rgba(0x00000065))
            .on_click(cx.listener(|s, _, w, cx| {
                s.popup = None;
                s.focus.focus(w, cx);
                cx.notify()
            }))
            .child(
                row()
                    .id("version-reader")
                    .w((view.width - px(80.)).min(px(1100.)))
                    .h(view.height - px(90.))
                    .rounded(px(POPUP_RADIUS))
                    .overflow_hidden()
                    .bg(rgb(POPOVER))
                    .shadow(popup_shadow())
                    .child(preview)
                    .child(aside)
                    .on_click(|_, _, cx| cx.stop_propagation()),
            )
    }
    fn restore_click(&mut self, _: &ClickEvent, w: &mut Window, cx: &mut Context<Self>) {
        self.restore_version(w, cx)
    }
}
