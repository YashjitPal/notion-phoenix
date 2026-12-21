mod actions;
mod contents;
pub(crate) mod date_menu;
mod day_grid;
pub(crate) mod pictures;
pub(crate) use contents::Outline;
pub(crate) use date_menu::DateMenu;
mod files;
mod settings;
pub(crate) mod sync;
mod updates;
pub(crate) use sync::SyncPanel;
pub(crate) mod share;
mod toast;
mod zoom;
use crate::theme::{rgb, rgba};
#[cfg(test)]
pub(crate) use settings::{Field, StartPage};
pub(crate) use settings::{Preferences, Settings};
pub(crate) use share::Share;
pub(crate) use toast::Toaster;
mod application;
pub(crate) use application::ApplicationMenu;
mod calendar;
mod footer;
mod help;
mod library;
pub(crate) use footer::FooterState;
pub(crate) use help::HelpState;
pub(crate) use library::{Library, LibraryMenu, LibraryView};
mod dialog;
pub(crate) use calendar::CalendarUi;
pub(crate) use dialog::DialogState;
mod popup;
pub(crate) use actions::PageActions;
use popup::Origin;
pub(crate) use popup::PopupLayer;
mod attachments;
mod blocks;
mod callout;
mod columns;
mod database_views;
mod preview_tree;
use preview_tree::PreviewTree;
pub(crate) mod effects;
mod find_bar;
mod inbox;
mod threads;
mod trash;
pub(crate) use effects::Effects;
pub(crate) use inbox::{Inbox, InboxPreferences};
pub(crate) mod equations;
pub(crate) mod mentions;
pub(crate) use mentions::MentionMenu;
mod formatting;
pub(crate) mod hover;
mod links;
pub(crate) use links::Links;
mod backlinks;
pub(crate) mod gutter;
mod header;
pub(crate) use header::Header;
mod outliner;
mod page_navigation;
mod scrollbar;
mod search;
mod search_filters;
mod sidebar;
pub(crate) use outliner::Outliner;
mod sidebar_panel;
mod sidebar_tabs;
pub(crate) mod tab_icons;
use super::*;
use icons::{icon, page_icon};
pub(crate) use sidebar_panel::SidebarState;

mod tab_strip;
mod table_view;
use crate::reference::*;
use crate::tree::Placement;
const BLUE: u32 = 0x2383e2;

fn phoenix_logo(side: f32) -> impl IntoElement {
    use std::sync::{Arc, LazyLock};
    static LOGO: LazyLock<Arc<gpui::Image>> = LazyLock::new(|| {
        Arc::new(gpui::Image::from_bytes(
            gpui::ImageFormat::Png,
            include_bytes!("../assets/phoenix-96.png").to_vec(),
        ))
    });
    img(LOGO.clone()).size(px(side)).flex_shrink_0()
}

// The desktop reserves whole platform pixels for the tab view. Use the
// same boundary for the editor and every overlay anchored below the tabs.
pub(crate) fn tab_height(w: &Window) -> f32 {
    (TAB_HEIGHT * w.content_zoom()).ceil() / w.content_zoom()
}

fn row() -> Div {
    div().flex().items_center()
}
fn column() -> Div {
    div().flex().flex_col()
}
fn button(id: impl Into<ElementId>) -> Stateful<Div> {
    row()
        .id(id)
        .cursor_pointer()
        .rounded(px(5.))
        .px(px(6.))
        .h(px(28.))
        .gap(px(7.))
        .hover(|s| s.bg(rgb(HOVER)))
}
fn tool(name: &'static str) -> Stateful<Div> {
    button(name)
        .w(px(30.))
        .justify_center()
        .child(icon(name, 17.5))
}
fn spacer() -> Div {
    div()
        .flex_1()
        .h_full()
        .window_control_area(WindowControlArea::Drag)
}
fn hint(label: &'static str) -> Div {
    div()
        .text_size(px(11.))
        .line_height(px(18.))
        .px(px(4.))
        .rounded(px(4.))
        .text_color(rgb(0x999692))
        .bg(rgb(0x383836))
        .child(label)
}
#[derive(Clone, Copy)]
enum TipPlacement {
    Right,
    Command,
    Wrapped,
    Above,
    Below,
    Find,
    Actions,
    Search,
    Divider,
}

struct ControlTip {
    target: Bounds<Pixels>,
    placement: TipPlacement,
    label: SharedString,
    hint: Option<&'static str>,
}
impl Render for ControlTip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        use Anchor::*;
        let (outer, inner, x, y) = match self.placement {
            TipPlacement::Right => (RightCenter, LeftCenter, TIP_GAP, 0.),
            TipPlacement::Command => (RightCenter, LeftCenter, TIP_GAP, 0.),
            TipPlacement::Above => (TopCenter, BottomCenter, 0., -TIP_GAP),
            TipPlacement::Below | TipPlacement::Wrapped => (BottomCenter, TopCenter, 0., TIP_GAP),
            TipPlacement::Find => (BottomCenter, TopCenter, 0., FIND_TIP_GAP),
            TipPlacement::Search => (BottomLeft, TopLeft, 0., TIP_GAP),
            TipPlacement::Actions => (BottomCenter, TopCenter, 0., ACTIONS_TIP_GAP),
            TipPlacement::Divider => (RightCenter, LeftCenter, DIVIDER_TIP_GAP, 0.),
        };
        anchored()
            .attach(self.target, outer)
            .anchor(inner)
            .offset(point(px(x), px(y)))
            .snap_to_window_with_margin(px(MENU_PAD))
            .child(
                tooltip_style()
                    .when(
                        matches!(
                            self.placement,
                            TipPlacement::Command | TipPlacement::Wrapped
                        ),
                        |el| el.whitespace_normal().w(px(SLASH_TIP_WIDTH + 2. * TIP_X)),
                    )
                    .child(self.label.clone())
                    .when_some(self.hint, |el, hint| {
                        el.child(div().text_color(rgb(LABEL)).child(hint))
                    }),
            )
    }
}

trait ControlTooltip {
    fn tip(
        self,
        label: impl Into<SharedString>,
        hint: Option<&'static str>,
        side: TipPlacement,
        delay: f32,
    ) -> Self
    where
        Self: Sized,
    {
        self.tracked_tip(ScrollHandle::new(), label, hint, side, delay)
    }
    fn tracked_tip(
        self,
        bounds: ScrollHandle,
        label: impl Into<SharedString>,
        hint: Option<&'static str>,
        side: TipPlacement,
        delay: f32,
    ) -> Self;
}
impl ControlTooltip for Stateful<Div> {
    fn tracked_tip(
        self,
        bounds: ScrollHandle,
        label: impl Into<SharedString>,
        hint: Option<&'static str>,
        side: TipPlacement,
        delay: f32,
    ) -> Self {
        let label = label.into();
        self.track_scroll(&bounds)
            .tooltip_show_delay(std::time::Duration::from_millis(delay as u64))
            .tooltip(move |w, cx| {
                let mut target = bounds.bounds();
                if matches!(side, TipPlacement::Divider) {
                    target =
                        Bounds::new(point(target.left(), w.mouse_position().y), Size::default());
                }
                cx.new(|_| ControlTip {
                    target,
                    placement: side,
                    label: label.clone(),
                    hint,
                })
                .into()
            })
    }
}

fn tooltip_style() -> Div {
    column()
        .whitespace_nowrap()
        .items_center()
        .px(px(TIP_X))
        .py(px(TIP_Y))
        .rounded(px(TIP_RADIUS))
        .bg(gpui::rgb(TIP_BG))
        .text_color(gpui::rgb(TEXT))
        .font_family("Segoe UI Variable Display")
        .text_size(px(TIP_FONT))
        .line_height(px(TIP_FONT * TIP_LINE))
        .shadow(vec![
            BoxShadow {
                offset: point(px(0.), px(4.)),
                blur_radius: px(12.),
                spread_radius: px(-2.),
                color: rgba(0x00000014).into(),
                inset: false,
            },
            BoxShadow {
                offset: Point::default(),
                blur_radius: px(0.),
                spread_radius: px(1.),
                color: rgba(0xffffff0d).into(),
                inset: true,
            },
        ])
}
fn popup_shadow() -> Vec<BoxShadow> {
    shadow_layers(if crate::theme::is_light() {
        LIGHT_POPUP_SHADOWS
    } else {
        POPUP_SHADOWS
    })
}
fn shadow_layers<const N: usize>(layers: [(f32, f32, f32, f32, u32); N]) -> Vec<BoxShadow> {
    layers
        .into_iter()
        .rev()
        .map(|(x, y, blur, spread, color)| BoxShadow {
            offset: point(px(x), px(y)),
            color: gpui::rgba(color).into(),
            blur_radius: px(blur),
            spread_radius: px(spread),
            inset: false,
        })
        .collect()
}
fn menu() -> Div {
    column()
        .p(px(MENU_PAD))
        .rounded(px(POPUP_RADIUS))
        .bg(rgb(POPOVER))
        .shadow(popup_shadow())
        .text_size(px(MENU_FONT))
}

#[derive(Clone, Copy)]
struct MenuFrame {
    opacity: f32,
}

impl MenuFrame {
    const OPAQUE: Self = Self { opacity: 1. };
    fn panel(self) -> Div {
        menu()
            .opacity(self.opacity)
            .gap(px(MENU_GAP))
            .p(px(MENU_PAD))
            .text_size(px(MENU_FONT))
            .line_height(px(MENU_FONT * MENU_LINE_PCT / 100.))
    }

    fn item(self, id: impl Into<ElementId>) -> Stateful<Div> {
        button(id)
            .flex_shrink_0()
            .h(px(MENU_ROW))
            .rounded(px(MENU_RADIUS))
            .gap(px(MENU_ICON_GAP))
            .px(px(MENU_INSET))
    }
}

impl Nori {
    fn tab_nav_width(&self, start: f32) -> f32 {
        start
            + TAB_NAV_END
            + 2. * TAB_CONTROL
            + TAB_NAV_GAP
            + if self.groups.len() > 1 {
                TAB_CONTROL + TAB_NAV_GAP
            } else {
                0.
            }
    }

    fn titlebar(&mut self, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let current = &self.tabs[self.active];
        let room = f32::from(w.viewport_size().width)
            - self.panel.reserved
            - if self.panel.docked() {
                0.
            } else {
                WINDOWS_APP_SLOT + 30. + INBOX_BUTTON + 30. + PEEK_ACTION_GAP
            };
        let groups = self.groups.len() > 1;
        let start = if self.panel.docked() {
            TAB_NAV_START
        } else {
            TAB_NAV_COMPACT
        };
        let nav_width = self.tab_nav_width(start);
        let (ink, dim, hover, beta_hover) = if crate::theme::is_light() {
            (
                TAB_LIGHT_INK,
                TAB_LIGHT_DIM,
                TAB_LIGHT_HOVER,
                TAB_LIGHT_BETA_HOVER,
            )
        } else {
            (
                TAB_DARK_INK,
                TAB_DARK_DIM,
                TAB_DARK_HOVER,
                TAB_DARK_BETA_HOVER,
            )
        };
        let linked = self.workspace.notion.get(&self.id());
        let pending = self.sync.local_edits == Some(self.id());
        let account = cx
            .try_global::<crate::spaces::Catalog>()
            .is_some_and(|c| c.current().bot.is_some());
        let sync_label = if self.sync.checking {
            "Connecting…"
        } else if !self.sync.connected {
            if account {
                if self.primary {
                    "Reconnect Notion"
                } else {
                    "Notion workspace"
                }
            } else {
                BETA_LABEL
            }
        } else if notion::cooldown().is_some() {
            "Notion busy · retrying"
        } else if self.sync.offline_retry {
            "Offline · retrying"
        } else if self.sync.creating == Some(self.id()) {
            "Creating page…"
        } else if self.sync.paused.contains_key(&self.id()) {
            "Check sync"
        } else if self.workspace.pending_pages.contains_key(&self.id()) {
            let request = &self.workspace.pending_pages[&self.id()];
            if !request.explicit
                && self.page().title.is_empty()
                && self.page().blocks.iter().all(|b| b.empty_placeholder())
            {
                "New in Notion"
            } else if request.waiting_for.is_some() {
                "Waiting for parent"
            } else {
                "Queued for Notion"
            }
        } else if linked.is_some_and(|l| l.recover_from_notion) {
            "Refreshing…"
        } else if linked.is_some_and(|l| !l.automatic) {
            if pending {
                "Sync off · edits saved locally"
            } else {
                "Sync off"
            }
        } else if linked.is_some() && self.page().locked {
            "Sync locked"
        } else if self.sync.uploading == Some(self.id()) {
            "Sending…"
        } else if pending {
            if self.sync.busy {
                "Queued"
            } else {
                "Sync pending"
            }
        } else if self.sync.refreshing == Some(self.id()) {
            "Refreshing…"
        } else if self.sync.retry.contains_key(&self.id()) {
            "Retrying…"
        } else if self.sync.pulling || !self.sync.batch.is_empty() {
            "Downloading…"
        } else if linked.is_some() && self.workspace.pause_imports {
            "Downloads paused"
        } else if linked.is_some() {
            "Synced"
        } else {
            "Local page"
        };
        let mut run = w.text_style().to_run(sync_label.len());
        run.font = font("Segoe UI Variable Display");
        let beta_width = f32::from(
            w.text_system()
                .shape_line(sync_label.into(), px(BETA_FONT), &[run], None)
                .width(),
        )
        .ceil()
            + BETA_START
            + BETA_END
            + 2. * (BETA_GAP + BETA_GLYPH);
        let caption = if cfg!(target_os = "windows") {
            self.workspace.preferences.zoom.caption_width()
        } else {
            0.
        };
        let space = room - caption - TAB_CAPTION_GAP;
        let show_nav = space >= nav_width + PLUS_WIDTH + TAB_MIN;
        let show_plus = space >= PLUS_WIDTH + TAB_MIN;
        let free =
            space - if show_nav { nav_width } else { 0. } - if show_plus { PLUS_WIDTH } else { 0. };
        let beta = self.primary && !self.workspace.hide_beta && free >= beta_width + TAB_MIN;
        let available = free - if beta { beta_width } else { 0. };
        let control = |name: &'static str, enabled: bool| {
            row()
                .id(name)
                .size(px(TAB_CONTROL))
                .flex_shrink_0()
                .rounded(px(TAB_CONTROL_R))
                .justify_center()
                .when(enabled, |el| {
                    el.cursor_pointer().hover(move |el| el.bg(rgba(hover)))
                })
                .when(!enabled, |el| el.opacity(TAB_DISABLED))
                .child(icon(name, TAB_GLYPH).text_color(gpui::rgb(if enabled { ink } else { dim })))
        };
        let mut nav = row()
            .h_full()
            .flex_shrink_0()
            .pl(px(start))
            .pr(px(TAB_NAV_END))
            .gap(px(TAB_NAV_GAP));
        for (forward, name, label, enabled) in [
            (false, "left", TAB_BACK, !current.back.is_empty()),
            (true, "right", TAB_FORWARD, !current.forward.is_empty()),
        ] {
            nav = nav.child(
                control(name, enabled)
                    .tracked_tip(
                        self.app_menu.arrows[usize::from(forward)].clone(),
                        label,
                        None,
                        TipPlacement::Below,
                        TIP_DELAY,
                    )
                    .when(enabled, |el| {
                        el.on_click(cx.listener(move |s, e: &ClickEvent, w, cx| {
                            s.follow_history(forward, 0, e.modifiers().control, w, cx)
                        }))
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener(move |s, _, w, cx| {
                                cx.stop_propagation();
                                s.show_history(forward, w, cx)
                            }),
                        )
                        .on_mouse_down(
                            MouseButton::Middle,
                            cx.listener(move |s, _, w, cx| {
                                cx.stop_propagation();
                                s.show_history(forward, w, cx)
                            }),
                        )
                    }),
            );
        }
        if groups {
            nav = nav.child(control("tab-group", true).on_click(cx.listener(
                |s, e: &ClickEvent, w, cx| {
                    s.menu_anchor = e.position();
                    s.menu_selection = None;
                    s.show(Popup::Groups, w, cx)
                },
            )));
        }
        let tabs = self.tab_strip(available, w, cx);
        let mut bar = row()
            .h(px(tab_height(w)))
            .flex_shrink_0()
            .bg(rgb(CANVAS))
            .relative()
            .child(
                div()
                    .absolute()
                    .bottom_0()
                    .w_full()
                    .h(px(TAB_RULE))
                    .bg(rgb(BORDER)),
            )
            .text_color(rgb(LABEL))
            .text_size(px(TAB_FONT))
            .when(!self.panel.docked(), |el| {
                el.child(self.app_button(cx))
                    .child(self.open_sidebar_button(cx))
                    .child(self.side_actions(cx))
            })
            .when(show_nav, |el| el.child(nav))
            .child(tabs)
            .when(show_plus, |el| {
                el.child(
                    control("plus", true)
                        .mx(px((PLUS_WIDTH - TAB_CONTROL) / 2.))
                        .tip(TAB_NEW, None, TipPlacement::Below, TIP_DELAY)
                        .on_click(cx.listener(|s, _, w, cx| s.show(Popup::NewTab, w, cx))),
                )
            })
            .child(spacer())
            .child(
                div()
                    .w(px(TAB_CAPTION_GAP))
                    .flex_shrink_0()
                    .window_control_area(WindowControlArea::Drag),
            )
            .when(beta, |el| {
                el.child(
                    row()
                        .id("desktop-beta")
                        .track_scroll(&self.app_menu.beta)
                        .flex_shrink_0()
                        .pl(px(BETA_START))
                        .pr(px(BETA_END))
                        .gap(px(BETA_GAP))
                        .h(px(BETA_H))
                        .rounded(px(BETA_R))
                        .hover(move |el| el.bg(rgba(beta_hover)))
                        .text_size(px(BETA_FONT))
                        .line_height(px(BETA_FONT))
                        .whitespace_nowrap()
                        .child(
                            row()
                                .id("beta-info")
                                .cursor_pointer()
                                .gap(px(BETA_GAP))
                                .child(phoenix_logo(BETA_GLYPH))
                                .child(sync_label)
                                .on_click(cx.listener(|s, _, w, cx| s.open_sync_settings(w, cx))),
                        )
                        .child(
                            row()
                                .id("hide-beta")
                                .group("beta-dismiss")
                                .cursor_pointer()
                                .size(px(BETA_GLYPH))
                                .justify_center()
                                .rounded(px(BETA_CLOSE_R))
                                .text_color(gpui::rgb(dim))
                                .hover(move |el| el.bg(rgba(beta_hover)).text_color(rgb(LABEL)))
                                .child(
                                    icon("beta-dismiss", BETA_CLOSE_SIZE)
                                        .text_color(gpui::rgb(dim))
                                        .group_hover("beta-dismiss", |el| {
                                            el.text_color(rgb(LABEL))
                                        }),
                                )
                                .tracked_tip(
                                    self.app_menu.beta_close.clone(),
                                    BETA_CLOSE,
                                    None,
                                    TipPlacement::Below,
                                    TIP_DELAY,
                                )
                                .on_click(cx.listener(|s, _, _, cx| {
                                    s.workspace.hide_beta = true;
                                    s.save(cx)
                                })),
                        ),
                )
            });
        // macOS and Linux provide native window decorations.
        if !cfg!(target_os = "windows") {
            return bar;
        }
        for (name, area) in [
            ("min", WindowControlArea::Min),
            (
                if w.is_maximized() { "restore" } else { "max" },
                WindowControlArea::Max,
            ),
            ("close", WindowControlArea::Close),
        ] {
            bar = bar.child(
                row()
                    .w(px(caption / 3.))
                    .h_full()
                    .flex_shrink_0()
                    .justify_center()
                    .window_control_area(area)
                    .hover(move |s| s.bg(rgb(if name == "close" { 0xc42b1c } else { HOVER })))
                    .child(icon(name, 13. / w.content_zoom()).text_color(gpui::rgb(ink))),
            );
        }
        bar
    }

    fn toolbar(&mut self, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let active = self.editor_state.suggesting && !self.page().locked;
        let phase =
            self.editor_state
                .suggest_fade
                .animate(if active { 1. } else { 0. }, SUGGEST_MS, w, cx);
        let p = self.page();

        let room = self.document_width(w);
        row()
            .h(px(TOPBAR_HEIGHT))
            .flex_shrink_0()
            .pl(px(7.))
            .pr(px(9.))
            .text_color(rgb(TEXT))
            .child(self.breadcrumbs(room, cx))
            .child(spacer())
            .when(phase > 0., |el| {
                let (fills, close) = if crate::theme::is_light() {
                    (SUGGEST_LIGHT_FILLS, SUGGEST_LIGHT_CLOSE)
                } else {
                    (SUGGEST_DARK_FILLS, SUGGEST_DARK_CLOSE)
                };
                el.child(
                    row()
                        .id("stop-suggest")
                        .relative()
                        .left(px((1. - phase) * SUGGEST_SHIFT))
                        .opacity(phase)
                        .h(px(SUGGEST_HEIGHT))
                        .px(px(SUGGEST_X))
                        .mr(px(SUGGEST_GAP))
                        .gap(px(SUGGEST_GAP))
                        .rounded(px(SUGGEST_RADIUS))
                        .bg(rgba(fills[0]))
                        .text_color(rgb(MENU_SELECTED_ICON))
                        .hover(move |el| el.bg(rgba(fills[1])))
                        .active(move |el| el.bg(rgba(fills[2])))
                        .cursor_pointer()
                        .child(
                            icon("format-suggest", SIDE_GLYPH).text_color(rgb(MENU_SELECTED_ICON)),
                        )
                        .when(room > 585., |e| {
                            let mut run = w.text_style().to_run(SUGGEST_LABEL.len());
                            run.font = font("Segoe UI Variable Display");
                            let width = w
                                .text_system()
                                .shape_line(SUGGEST_LABEL.into(), px(SUGGEST_FONT), &[run], None)
                                .width()
                                .ceil();
                            e.child(
                                div()
                                    .whitespace_nowrap()
                                    .overflow_hidden()
                                    .w(width * phase)
                                    .text_size(px(SUGGEST_FONT))
                                    .child(SUGGEST_LABEL),
                            )
                        })
                        .child(icon("find-close", ICON_SM).text_color(gpui::rgb(close)))
                        .tip(
                            FORMAT_SUGGEST_OFF,
                            Some(FORMAT_SUGGEST_KEY),
                            TipPlacement::Below,
                            TIP_DELAY,
                        )
                        .on_click(cx.listener(|s, _, _, cx| {
                            if s.editor_state.suggesting {
                                s.toggle_suggest(cx)
                            }
                        })),
                )
            })
            .when(p.locked, |el| {
                el.child(
                    button("unlock")
                        .child(icon("page-lock", 14.))
                        .child("Locked")
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.page_mut().locked = false;
                            s.save(cx)
                        })),
                )
            })
            .when(room > 585., |el| {
                el.child(
                    div()
                        .mr(px(8.))
                        .text_color(rgb(MUTED))
                        .child(p.edited_label()),
                )
            })
            .child(self.share_button(cx))
            .child(self.top_link(cx))
            .when(
                self.workspace
                    .notion
                    .get(&self.id())
                    .is_some_and(|l| l.database.is_none())
                    || !self.workspace.threads.is_empty()
                        && (p.blocks.iter().flat_map(Block::thread_ids).any(|id| {
                            self.workspace
                                .threads
                                .get(&id)
                                .is_some_and(|t| !t.posts.is_empty())
                        }) || self.workspace.threads.values().any(|t| {
                            t.home == self.id() && !t.posts.is_empty() && !t.posts[0].suggestion
                        })),
                |el| {
                    el.child(
                        tool("thread-count")
                            .flex_shrink_0()
                            .tip("Comments", None, TipPlacement::Below, GRIP_TIP_MS)
                            .on_click(cx.listener(|s, _, w, cx| s.show(Popup::ThreadList, w, cx))),
                    )
                },
            )
            .child(self.top_favorite(cx))
            .child(
                button("more")
                    .size(px(TOP_ACTION_SIZE))
                    .p_0()
                    .justify_center()
                    .child(icon("more", SIDE_GLYPH))
                    .when(self.popup.is_none() && !cx.has_active_drag(), |el| {
                        el.tip(ACTIONS_TIP, None, TipPlacement::Actions, ACTIONS_TIP_DELAY)
                    })
                    .flex_shrink_0()
                    .on_click(cx.listener(|s, _, w, cx| s.show(Popup::Options, w, cx))),
            )
    }
    fn copy_link(&mut self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.copy_local_link(cx)
    }
    pub(crate) fn copy_local_link(&mut self, cx: &mut Context<Self>) {
        crate::clipboard::write(
            cx,
            ClipboardItem::new_string(format!("nori://local/page/{}", self.id())),
        );
        self.popup = None;
        self.toasts.post("Local page link copied");
        cx.notify();
    }
    fn editor(&mut self, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let uploads = self.watch(cx).uploads.clone();
        let width = self.document_width(w);
        let preview = self.trash_preview();
        let id = preview.unwrap_or_else(|| self.id());
        let (p, scroll, header) = if preview.is_some() {
            (
                &self.trash.document,
                &self.trash.preview_scroll,
                &mut self.trash.header,
            )
        } else {
            (&self.workspace.pages[id], &self.scroll, &mut self.header)
        };
        header.showing_links = self.popup == Some(Popup::Backlinks);
        let hidden = p.hidden_rows();
        if !cx.has_active_drag() {
            self.editor_state.drop_line = None;
        }
        self.editor_state.frame_ends.clear();
        let insertion = self.editor_state.drop_line.and_then(|(index, placement)| {
            p.blocks.get(index)?;
            let edge = if placement == Placement::Below {
                (index..p.tree_end(index)).rev().find(|&i| !hidden[i])?
            } else {
                index
            };
            Some((edge, index, placement))
        });
        let mut target_insets = (0., 0.);
        let unit = LIST_COLUMN + WRAPPER_PAD_X;
        let font_size = if p.small { 14. } else { 16. };
        let margin = if width < 720. {
            gutter::GUTTER
        } else {
            PAGE_INSET
        };
        let mut rail = threads::Rail::new(p, width, &self.discussion, self.popup);
        let room = width - rail.extra;
        let inset = if p.full_width() {
            margin
        } else {
            f32::max(margin, (room - 15. - 708.) / 2.)
        };
        let headings = contents::entries(&p.blocks);
        self.outline.selection = self.editor_state.multi;
        let outline_visible = preview.is_none()
            && p.toc.unwrap_or(true)
            && headings.len() >= TOC_MIN as usize
            && !cx.has_active_drag();
        if !outline_visible {
            self.outline.expanded = false;
        }
        let editor = column()
            .id("editor")
            .on_drag_move(cx.listener(|s, event: &DragMoveEvent<BlockDrag>, _, cx| {
                let drag = *event.drag(cx);
                let point = event.event.position;
                let line = s.block_target(drag, point);
                if s.editor_state.drop_line != line {
                    s.editor_state.drop_line = line;
                    cx.notify();
                }
            }))
            .on_drop(cx.listener(|s, d: &BlockDrag, w, cx| {
                if let Some((target, edge)) = s.block_target(*d, w.mouse_position()) {
                    s.drop_row(*d, target, edge, w, cx);
                }
            }))
            .min_h_0()
            .flex_1()
            .w_full()
            .overflow_y_scroll()
            .restrict_scroll_to_axis()
            .track_scroll(scroll)
            .on_scroll(cx.listener(|_, _, _, cx| cx.notify()))
            .font_family(p.font_family())
            .pl(px(inset))
            .pr(px(inset + rail.extra))
            .child(header::page_header(
                p,
                header,
                preview.is_none().then_some((&self.workspace, id)),
                inset,
                inset + rail.extra,
                w,
                cx,
            ))
            .child(
                div()
                    .id("page-title-wrapper")
                    .on_hover(cx.listener(|s, over: &bool, _, cx| {
                        s.header.title = *over;
                        cx.notify();
                    }))
                    .flex_shrink_0()
                    .text_size(px(40.))
                    .line_height(px(50.))
                    .font_weight(FontWeight::BOLD)
                    .mb(px(if self.workspace.notion.contains_key(&id) {
                        17.
                    } else {
                        34.
                    }))
                    .when(!p.locked, |el| el.child(self.fields[0].clone()))
                    .when(p.locked, |el| el.child(p.name().to_owned()))
                    .when(!p.hide_discussions && !p.comments.is_empty(), |el| {
                        el.child(self.discussions(cx))
                    }),
            );
        let mut body = columns::Rows::default();
        let plan = columns::Plan::new(p, &hidden, (room - 15. - 2. * inset).max(1.));
        let mut lists = crate::list::Lists::default();
        let mut frames = callout::Frames::default();
        // Carry text and fill down the outline separately. A child with an
        // explicit text color can still sit inside a parent's background.
        let mut inherited: Vec<(Option<u32>, Option<u32>)> = Vec::new();
        for (i, b) in p.blocks.iter().enumerate() {
            let marker = lists.advance(b);
            inherited.truncate(usize::from(b.level));
            let (mut ink, mut fill) = inherited.last().copied().unwrap_or_default();
            if let Some(color) = b.color {
                if color.background() {
                    fill = color.fill();
                } else {
                    ink = color.foreground();
                }
            }
            // Each frame paints the background behind the entire subtree.
            inherited.push((ink, if b.kind.is_frame() { None } else { fill }));
            if hidden[i] || b.structural() {
                body = body.child(div().id(("hidden-row", i)).h(px(0.)).flex_shrink_0());
                continue;
            }
            let mut empty = false;
            let mut metrics = gutter::Metrics::for_block(p, i);
            let gutter_width = gutter::GUTTER + metrics.extra_left;
            let next = hidden[i + 1..]
                .iter()
                .position(|hide| !hide)
                .map(|delta| p.blocks[i + 1 + delta].level);
            let layout = frames.layout(p, i, next, gutter_width, ink, plan.base[i]);
            if b.image.is_some() {
                metrics.top = 12.;
                metrics.bottom = 12.;
            }
            if let Some(crate::notion::Presentation::Card { kind, .. }) = &b.presentation {
                match kind.as_str() {
                    "child_page" | "link_to_page" | "child_database" => {
                        metrics.top = 0.;
                        metrics.bottom = 0.;
                    }
                    "button" => {
                        metrics.top = 5.;
                        metrics.bottom = 8.;
                    }
                    _ => {}
                }
            }
            let font_size = if layout.large {
                font_size * QUOTE_LARGE_EM
            } else {
                font_size
            };
            let indent = layout.indent;
            let grip = layout.grip;
            let icons = layout.paint_icons(p, &mut self.editor_state.callouts, cx);
            if b.kind.is_frame() {
                if b.kind == Kind::Callout {
                    metrics.top = callout::EDGE;
                }
                metrics.bottom = 0.;
            }
            metrics.bottom += layout.bottom;
            if insertion.is_some_and(|(_, target, _)| target == i) {
                target_insets = (indent - selectable_inset(b.kind), layout.right);
            }
            let menu_target = preview.is_none()
                && matches!(self.popup,Some(Popup::Block(f)|Popup::BlockSub(f,_)|Popup::Turn(f)) if f==i+1);
            let active = !p.locked
                && !cx.has_active_drag()
                && (self.editor_state.gutter_hover == Some(i) && self.popup.is_none()
                    || menu_target);
            // The menu owns focus. Paint its target above opaque images and cards
            // without changing the editor's selection or intercepting pointer input.
            let selected = menu_target || self.editor_state.halo == Some(b.key);
            let tint = || {
                div()
                    .absolute()
                    .left(px(gutter_width - BLOCK_PAD_X))
                    .right(px(-BLOCK_PAD_X))
                    .top_0()
                    .bottom_0()
                    .rounded(px(GRIP_RADIUS))
                    .bg(rgba(SELECTION))
            };
            let foreground = b.media_kind().is_some();
            let amount = self
                .editor_state
                .gutter_fades
                .entry(i)
                .or_insert_with(Tween::ease_out)
                .animate(if active { 1. } else { 0. }, FADE_MS, w, cx);
            let mut block = div()
                .flex_shrink_0()
                .flex()
                .id(("block-row", i))
                .mr(px(layout.right))
                .children(layout.backdrops)
                .when_some(ink, |el, ink| el.text_color(rgb(ink)))
                .when_some(fill.filter(|_| !b.kind.is_frame()), |el, tint| {
                    let pad =
                        if metrics.heading.is_some() && self.workspace.notion.contains_key(&id) {
                            2.
                        } else {
                            BLOCK_PAD_X
                        };
                    el.child(
                        div()
                            .absolute()
                            .left(px(gutter_width - pad))
                            .right(px(-pad))
                            .top(px(if metrics.heading.is_some() {
                                (metrics.top - TITLE_PAD_Y).max(0.)
                            } else {
                                0.
                            }))
                            .bottom(px(
                                if metrics.heading.is_some()
                                    && self.workspace.notion.contains_key(&id)
                                {
                                    4.
                                } else {
                                    0.
                                },
                            ))
                            .rounded(px(GRIP_RADIUS))
                            .bg(rgb(tint)),
                    )
                })
                .when(selected && !foreground, |el| el.child(tint()))
                .children(icons)
                .when_some(
                    insertion.filter(|(at, _, _)| *at == i),
                    |el, (_, target, edge)| {
                        let outside = outside_padding(&layout.closing, target);
                        el.child(
                            div()
                                .absolute()
                                .left(px(gutter_width + target_insets.0 - indent))
                                .right(px(target_insets.1 - layout.right))
                                .when(edge == Placement::Above, |el| el.top(px(-DROP_LINE)))
                                .when(edge == Placement::Below, |el| {
                                    el.bottom(px(outside - DROP_LINE))
                                })
                                .h(px(DROP_LINE))
                                .bg(rgba(DROP_COLOR)),
                        )
                    },
                )
                .ml(px(indent - gutter_width))
                .pl(px(gutter_width))
                .items_start()
                .pt(px(metrics.top))
                .pb(px(metrics.bottom))
                .text_size(px(font_size))
                .line_height(px(font_size * 1.5))
                .relative()
                .when(!p.locked, |el| {
                    el.on_hover(cx.listener(move |s, hover: &bool, _, cx| {
                        if *hover {
                            s.editor_state.gutter_hover = Some(grip)
                        } else if s.editor_state.gutter_hover == Some(grip) {
                            s.editor_state.gutter_hover = None
                        }
                        cx.notify()
                    }))
                    .on_mouse_move(cx.listener(move |s, e: &MouseMoveEvent, _, cx| {
                        if e.pressed_button.is_none() && s.editor_state.gutter_hover != Some(grip) {
                            s.editor_state.gutter_hover = Some(grip);
                            cx.notify();
                        }
                    }))
                    // Keep the hit areas mounted while the icons are fading or a
                    // rebuild has reset the hover state under the pointer.
                    .when(grip == i, |el| {
                        el.child(gutter::controls(id, i, &metrics, amount, cx))
                    })
                });

            if !layout.closing.is_empty() {
                self.editor_state.frame_ends.insert(i, layout.closing);
            }
            if preview.is_none()
                && let Some(control) = rail.indicator(
                    threads::RowContext {
                        discussion: &mut self.discussion,
                        workspace: &self.workspace,
                        scroll,
                        block: b,
                    },
                    i,
                    w,
                    cx,
                )
            {
                block = block.child(control);
            }
            if let Some(open) = b.toggle_open() {
                let line = metrics
                    .heading
                    .map_or(TOGGLE_SIZE, |em| font_size * em * HEADING_LINE);
                let no_children = p.blocks.get(i + 1).is_none_or(|next| next.level <= b.level);
                empty = open && no_children;
                let amount = self
                    .editor_state
                    .toggles
                    .entry((id, i))
                    .or_insert_with(Tween::ease_out)
                    .animate(if open { 1. } else { 0. }, TOGGLE_MS, w, cx);
                block = block.child(
                    row()
                        .h(px(line))
                        .flex_shrink_0()
                        .when(metrics.heading.is_some(), |el| {
                            el.ml(px(HEADING_TOGGLE_LEFT))
                        })
                        .child(
                            button(("toggle", i))
                                .rounded(px(TOGGLE_RADIUS))
                                .w(px(TOGGLE_SIZE))
                                .h(px(TOGGLE_SIZE))
                                .px_0()
                                .mr(px(WRAPPER_PAD_X))
                                .justify_center()
                                .flex_shrink_0()
                                .child(
                                    icon("toggle-arrow", font_size * TOGGLE_EM)
                                        .opacity(if no_children { TOGGLE_EMPTY_ALPHA } else { 1. })
                                        .with_transformation(Transformation::rotate(radians(
                                            (amount - 1.) * std::f32::consts::FRAC_PI_2,
                                        ))),
                                )
                                .on_click(cx.listener(move |s, event: &ClickEvent, w, cx| {
                                    if preview.is_some() {
                                        s.trash.document.blocks[i].set_toggle_open(!open);
                                        cx.notify();
                                        return;
                                    }
                                    s.fold(i, event.modifiers().shift, event.modifiers().alt, w, cx)
                                })),
                        ),
                );
            }
            let view_width = (plan.widths[i] - indent - layout.right).max(1.);
            if preview.is_none()
                && let Some(view) =
                    database_views::inline(&self.workspace, &self.sync, i, b, view_width, cx)
            {
                body = body.child(block.child(view));
                continue;
            }
            if let Some(card) = columns::card(&self.workspace, id, i, b, cx) {
                body = body.child(
                    block
                        .child(card)
                        .when(selected && foreground, |el| el.child(tint())),
                );
                continue;
            }
            match b.kind {
                Kind::Toggle(_) => {}
                Kind::Todo(done) => {
                    let light = crate::theme::is_light();
                    let outline = if light {
                        TAB_LIGHT_PRIMARY
                    } else {
                        TAB_DARK_PRIMARY
                    };
                    let accent = if light { TODO_LIGHT_ON } else { SWITCH_ON };
                    let tone = ink
                        .map(rgb)
                        .unwrap_or_else(|| gpui::rgb(if done { accent } else { outline }));
                    let check = row()
                        .id(("todo", i))
                        .justify_center()
                        .w(px(LIST_COLUMN))
                        .h(px(font_size * 1.5))
                        .mr(px(WRAPPER_PAD_X))
                        .flex_shrink_0()
                        .child(
                            row()
                                .justify_center()
                                .rounded(px(TODO_RADIUS))
                                .size(px(TODO_SIZE))
                                .when(!done, |el| el.border(px(TODO_STROKE)).border_color(tone))
                                .when(done, |el| {
                                    el.bg(tone).child(
                                        icon("todo-check", TODO_TICK)
                                            .text_color(gpui::rgb(0xffffff)),
                                    )
                                }),
                        )
                        .when(preview.is_none() && !p.locked, |el| {
                            el.cursor_pointer()
                                .on_mouse_down(MouseButton::Left, |_, w, cx| {
                                    w.prevent_default();
                                    cx.stop_propagation();
                                })
                                .on_click(cx.listener(move |s, _, _, cx| {
                                    cx.stop_propagation();
                                    s.toggle_task(i, cx);
                                }))
                        });
                    block = block.child(check);
                }
                Kind::Numbered | Kind::Bullet => {
                    let marker = marker.unwrap();
                    block = block.child(
                        div()
                            .flex_shrink_0()
                            .min_w(px(marker.width))
                            .mr(px(WRAPPER_PAD_X))
                            .when(!marker.left, |el| el.text_center())
                            .child(marker.text),
                    )
                }
                Kind::Contents => {
                    body = body.child(block.child(contents::inline(p, &headings, cx)));
                    continue;
                }
                Kind::Breadcrumb => {
                    body = body.child(block.child(self.block_crumbs(id, cx)));
                    continue;
                }
                Kind::Equation => {
                    body = body.child(block.child(self.equation_block(
                        i,
                        b,
                        font_size,
                        preview.is_none() && !p.locked,
                        w,
                        cx,
                    )));
                    continue;
                }
                Kind::Table => {
                    let tables = if preview.is_some() {
                        &mut self.trash.grids
                    } else {
                        &mut self.tables
                    };
                    let grid = tables.grids.get_mut(&i).unwrap();
                    let local_layout = match &b.presentation {
                        Some(crate::notion::Presentation::LocalDatabase { gallery }) => {
                            Some(if *gallery { "gallery" } else { "table" })
                        }
                        Some(crate::notion::Presentation::LocalView(view)) => Some(view.as_str()),
                        _ => None,
                    };
                    if preview.is_none()
                        && let Some(kind) = local_layout
                    {
                        let mut content =
                            database_views::local(p, i, kind, &self.sync, view_width, cx);
                        if kind == "table" {
                            content = content.child(table_view::render_grid(
                                p,
                                i,
                                grid,
                                tables.selected,
                                w,
                                cx,
                            ));
                        }
                        body = body.child(block.child(content));
                    } else if preview.is_none()
                        && let Some(link) = self.workspace.notion.get(&id)
                        && let Some(source) = link.database.as_ref().filter(|db| db.matches(b))
                    {
                        let (mut content, editing) = database_views::source(
                            &self.workspace,
                            &self.sync,
                            i,
                            id,
                            view_width,
                            cx,
                        );
                        if editing {
                            content = content.child(table_view::render_database(
                                p,
                                i,
                                grid,
                                source,
                                link.dirty(p),
                                link.automatic,
                                self.sync.paused.contains_key(&id),
                                self.primary && self.sync.connected,
                                self.sync.busy,
                                w,
                                cx,
                            ));
                        }
                        body = body.child(block.child(content));
                    } else {
                        body = body.child(block.child(table_view::render_grid(
                            p,
                            i,
                            grid,
                            tables.selected,
                            w,
                            cx,
                        )));
                    }
                    continue;
                }
                Kind::Divider => {
                    body = body.child(
                        block
                            .py(px(11.))
                            .child(div().w_full().h(px(1.)).bg(crate::theme::border())),
                    );
                    continue;
                }
                Kind::Heading | Kind::Subheading | Kind::Heading3 | Kind::Heading4 => {
                    let font = font_size * metrics.heading.unwrap();
                    block = block
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(px(font))
                        .line_height(px(font * HEADING_LINE));
                }
                Kind::Page | Kind::PageLink => {
                    if let Some(target) = b.target {
                        let dest = &self.workspace.pages[target];
                        let unavailable = dest.trashed;
                        body = body.child(
                            block.child(
                                button(("subpage", i))
                                    .flex_1()
                                    .min_w_0()
                                    .h(px(TREE_HEIGHT))
                                    .px(px(TITLE_PAD_X))
                                    .gap(px(TREE_GAP))
                                    .child(page_icon(dest.display_icon()))
                                    .when(b.kind == Kind::PageLink, |el| {
                                        el.child(icon("new-tab", 14.))
                                    })
                                    .child(
                                        div()
                                            .min_w_0()
                                            .truncate()
                                            .border_b_1()
                                            .border_color(rgb(MUTED))
                                            .font_weight(FontWeight::MEDIUM)
                                            .child(dest.name().to_owned()),
                                    )
                                    .when(unavailable, |el| {
                                        el.opacity(0.5).when(!dest.purged, |el| el.child(TRASH_IN))
                                    })
                                    .when(!unavailable, |el| {
                                        el.on_mouse_down(
                                            MouseButton::Right,
                                            cx.listener(move |s, e: &MouseDownEvent, w, cx| {
                                                s.open_row(target, false, e.position, w, cx);
                                                cx.stop_propagation();
                                            }),
                                        )
                                        .on_click(
                                            cx.listener(move |s, e: &ClickEvent, w, cx| {
                                                s.open(target, e.modifiers().control, w, cx)
                                            }),
                                        )
                                    }),
                            ),
                        );
                    } else {
                        body = body.child(block);
                    }
                    continue;
                }
                Kind::Code => {
                    let options = b.code.clone().unwrap_or_default();
                    let hovered = self.editor_state.code_hover == Some(i)
                        || self.popup == Some(Popup::Language(i));
                    let opacity = self.editor_state.code_fades.entry(i).or_default().animate(
                        if hovered { 1. } else { 0. },
                        FADE_MS,
                        w,
                        cx,
                    );
                    let mut panel = column()
                        .id(("snippet", i))
                        .relative()
                        .on_hover(cx.listener(move |s, over: &bool, _, cx| {
                            if *over {
                                s.editor_state.code_hover = Some(i)
                            } else if s.editor_state.code_hover == Some(i) {
                                s.editor_state.code_hover = None
                            }
                            cx.notify()
                        }))
                        .flex_1()
                        .min_w_0()
                        .rounded(px(CODE_RADIUS))
                        .bg(rgba(CODE_BG))
                        .px(px(CODE_PAD_X))
                        .py(px(CODE_PAD_Y))
                        .child(
                            div()
                                .id(("code-value", i))
                                .w_full()
                                .min_w_0()
                                .when(!options.wrap, |el| el.overflow_x_scroll())
                                .font_family("Consolas")
                                .text_size(px(font_size * CODE_PERCENT / 100.))
                                .line_height(px(font_size * CODE_PERCENT / 100.
                                    * if options.language == "ASCII Art" {
                                        1.
                                    } else {
                                        1.5
                                    }))
                                .when(!p.locked, |el| el.child(self.fields[i + 1].clone()))
                                .when(p.locked, |el| el.child(b.text.clone())),
                        );
                    if opacity > 0. {
                        panel = panel.child(
                            row()
                                .absolute()
                                .top(px(CODE_BAR_TOP))
                                .right(px(CODE_BAR_RIGHT))
                                .occlude()
                                .opacity(opacity)
                                .text_size(px(12.))
                                .line_height(px(16.))
                                .text_color(rgb(LABEL))
                                .rounded(px(6.))
                                .shadow_sm()
                                .bg(rgb(POPOVER))
                                .border_1()
                                .border_color(crate::theme::border())
                                .child(
                                    button(("code-lang", i))
                                        .h(px(24.))
                                        .gap(px(4.))
                                        .child(options.language)
                                        .child(icon("down", 12.))
                                        .when(!p.locked, |el| {
                                            el.on_click(cx.listener(
                                                move |s, e: &ClickEvent, w, cx| {
                                                    s.menu_anchor = e.position();
                                                    s.open_page_input(Popup::Language(i), w, cx)
                                                },
                                            ))
                                        }),
                                )
                                .child(
                                    button(("copy-code", i))
                                        .h(px(24.))
                                        .child(icon("copy-code", 16.))
                                        .on_click(cx.listener(move |s, _, _, cx| {
                                            crate::clipboard::write(
                                                cx,
                                                ClipboardItem::new_string(
                                                    s.workspace.pages[id].blocks[i].text.clone(),
                                                ),
                                            );
                                            s.toasts.post("Copied to clipboard");
                                            cx.notify()
                                        })),
                                )
                                .when(!p.locked, |el| {
                                    el.child(
                                        button(("wrap-code", i))
                                            .h(px(24.))
                                            .child(
                                                icon("wrap", 16.).when(options.wrap, |el| {
                                                    el.text_color(rgb(BLUE))
                                                }),
                                            )
                                            .on_click(cx.listener(move |s, _, w, cx| {
                                                s.set_code_option(i, None, w, cx)
                                            })),
                                    )
                                }),
                        );
                    }
                    body = body.child(block.child(panel));
                    continue;
                }
                Kind::Callout | Kind::Quote | Kind::Text => {}
            }
            if let Some(crate::notion::Presentation::Mention(remote)) = &b.presentation
                && let Some(j) = self.workspace.local_target(remote)
            {
                block = block.child(
                    page_icon(self.workspace.pages[j].display_icon())
                        .id(("page-mention", i))
                        .mr(px(6.))
                        .mt(px(2.))
                        .cursor_pointer()
                        .on_click(cx.listener(move |s, e: &ClickEvent, w, cx| {
                            cx.stop_propagation();
                            if s.workspace.live(j) {
                                s.open(j, e.modifiers().control, w, cx);
                            }
                        })),
                );
            }
            let content = div()
                .flex_1()
                .min_w_0()
                .when(b.kind == Kind::Todo(true), |el| {
                    el.line_through().opacity(TODO_OPACITY)
                })
                .when(!p.locked, |el| el.child(self.fields[i + 1].clone()))
                .when(p.locked, |el| {
                    el.child(crate::input::ReadOnly::new(
                        &b.text,
                        &b.marks,
                        &self.discussion.highlights,
                    ))
                });
            let content = if let Some(pic) = &b.image
                && let Some(path) = crate::emoji::local_path(&pic.path)
            {
                let queued = pic.pasted()
                    && (self.workspace.pending_pages.contains_key(&id)
                        || self
                            .workspace
                            .notion
                            .get(&id)
                            .is_some_and(|l| l.automatic && l.block_url(b.key).is_none()));
                let warning = if self.sync.offline_retry {
                    Some("Offline · queued")
                } else if self.sync.paused.contains_key(&id) {
                    Some("Check sync")
                } else {
                    None
                };
                pictures::render(
                    &self.media,
                    &self.pictures,
                    b,
                    pic,
                    path,
                    i,
                    plan.widths[i] - indent - layout.right,
                    b.level > 0 || plan.base[i] > 0,
                    p.locked,
                    preview.is_some() || menu_target,
                    content,
                    uploads.get(&b.key),
                    queued,
                    warning,
                    w,
                    cx,
                )
            } else {
                content
            };
            let block = if b.kind.is_frame() {
                block.child(callout::content(p, i, content))
            } else {
                block
                    .child(content)
                    .when(selected && foreground, |el| el.child(tint()))
            };
            body = if empty {
                let prompt_height = font_size * 1.5 + 2. * CAPTION_BLOCK_PAD_Y;
                body.child(
                    block.pb(px(metrics.bottom + prompt_height)).child(
                        div()
                            .id(("empty-toggle", i))
                            .absolute()
                            .bottom(px(layout.bottom))
                            .left(px(gutter_width + unit))
                            .right_0()
                            .h(px(prompt_height))
                            .overflow_hidden()
                            .py(px(CAPTION_BLOCK_PAD_Y))
                            .px(px(TITLE_PAD_X))
                            .text_size(px(font_size))
                            .line_height(px(font_size * 1.5))
                            .text_color(rgb(MUTED))
                            .when(!p.locked, |el| {
                                el.cursor_pointer().hover(|s| s.bg(rgb(SIDE)))
                            })
                            .drag_over::<BlockDrag>(|s, _, _, _| s.bg(rgba(DROP_ONTO)))
                            .on_drop(cx.listener(move |s, d: &BlockDrag, w, cx| {
                                s.drop_row(*d, i, Placement::Inside, w, cx)
                            }))
                            .on_click(cx.listener(move |s, _, w, cx| {
                                if preview.is_some() || s.page().locked {
                                    return;
                                }
                                let level = s.page().blocks[i].level.saturating_add(1);
                                s.page_mut().blocks.insert(
                                    i + 1,
                                    Block {
                                        level,
                                        ..Default::default()
                                    },
                                );
                                s.page_mut().mark_edited();
                                s.rebuild(w, cx);
                                s.focus_field(i + 2, 0, w, cx);
                                s.save(cx);
                            }))
                            .child(EMPTY_TOGGLE),
                    ),
                )
            } else {
                body.child(block)
            };
        }
        let grouped = plan.grouped();
        let body =
            editor.children(plan.arrange(body, scroll)).child(
                div()
                    .id("end-of-page")
                    .when(grouped, |e| e.scroll_item(scroll, p.blocks.len() + 2))
                    .flex_shrink_0()
                    .h(px(230. + rail.tail()))
                    .cursor(CursorStyle::IBeam)
                    .on_click(cx.listener(move |s, _, w, cx| {
                        if preview.is_some() || s.page().locked {
                            return;
                        }
                        if s.page().blocks.last().is_some_and(|b| {
                            !b.text.is_empty() || b.level > 0 || b.kind != Kind::Text
                        }) {
                            s.page_mut().blocks.push(Block::default());
                            s.rebuild(w, cx);
                            s.save(cx);
                        }
                        s.popup = None;
                        s.focus_field(s.fields.len() - 1, 0, w, cx);
                        cx.notify();
                    })),
            );
        row()
            .min_h_0()
            .flex_1()
            .items_stretch()
            .child(body)
            .child(self.scrollbar("editor-bar", scroll, cx))
            .when(outline_visible, |e| {
                e.relative()
                    .child(self.outline.render(&headings, p, scroll, w, cx))
            })
    }

    fn slides(&self, index: usize, cx: &mut Context<Self>) -> Div {
        let page = self.page();
        let count = page.slides().count();
        let mut slide = column()
            .id("slide")
            .flex_1()
            .overflow_y_scroll()
            .gap(px(12.))
            .px(relative(0.13))
            .py(px(62.))
            .font_family(page.font_family());
        if index == 0 {
            slide = slide.child(
                div()
                    .text_size(px(48.))
                    .font_weight(FontWeight::BOLD)
                    .child(page.name().to_owned()),
            )
        }
        for b in page.slides().nth(index).unwrap_or_default() {
            let prefix = match b.kind {
                Kind::Bullet => "• ",
                Kind::Todo(true) => "☑ ",
                Kind::Todo(false) => "☐ ",
                Kind::Quote => "“",
                _ => "",
            };
            slide = slide.child(
                div()
                    .text_size(px(26.))
                    .when(
                        matches!(
                            b.kind,
                            Kind::Heading | Kind::Subheading | Kind::Heading3 | Kind::Heading4
                        ),
                        |e| e.text_size(px(36.)).font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(format!("{prefix}{}", self.workspace.visible_text(b))),
            )
        }
        column()
            .size_full()
            .bg(rgb(CANVAS))
            .text_color(rgb(TEXT))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::keys))
            .child(
                row().h(px(36.)).child(spacer()).child(
                    tool("sec-remove")
                        .on_click(cx.listener(|s, _, w, cx| s.presentation_key("escape", w, cx))),
                ),
            )
            .child(slide)
            .child(
                row()
                    .justify_center()
                    .gap(px(12.))
                    .pb(px(20.))
                    .child(
                        tool("left")
                            .on_click(cx.listener(|s, _, w, cx| s.presentation_key("left", w, cx))),
                    )
                    .child(format!("{} / {count}", index + 1))
                    .child(
                        tool("right").on_click(
                            cx.listener(|s, _, w, cx| s.presentation_key("right", w, cx)),
                        ),
                    ),
            )
    }

    fn overlay(&mut self, w: &mut Window, popup: Popup, cx: &mut Context<Self>) -> Stateful<Div> {
        if popup == Popup::Trash && self.trash_preview().is_some() {
            return div().id("trash-preview");
        }
        if matches!(popup, Popup::Sidebar(navigation::SidebarMenu::Delete(_))) {
            return div().id("delete-tab-dialog");
        }
        let options = matches!(
            popup,
            Popup::Options | Popup::Appearance | Popup::More | Popup::Comments
        );
        let frame = match popup {
            Popup::Search
            | Popup::NewTab
            | Popup::Calendar
            | Popup::TabMenu(_)
            | Popup::MoveTab(_)
            | Popup::Groups
            | Popup::NameGroup(_) => {
                if self.popup_layers[0].key().is_some() {
                    self.popup_layers = Default::default();
                }
                MenuFrame::OPAQUE
            }
            _ => {
                let key = match popup {
                    Popup::More | Popup::Appearance => Popup::Options,
                    Popup::BlockSub(i, _) => Popup::Block(i),
                    _ => popup,
                };
                if self.popup_layers[0].key() != Some(key) {
                    self.popup_layers = Default::default();
                }
                self.popup_layers[0].frame(key, w, cx)
            }
        };
        // Standalone panels already position themselves in the viewport.
        let standalone = |panel| {
            div()
                .absolute()
                .inset_0()
                .id("animated-layer")
                .child(self.popup_layers[0].wrap(panel, Origin::TopLeft, frame))
        };
        let mut panel = menu()
            .opacity(frame.opacity)
            .id("popup")
            .occlude()
            .w(px(match popup {
                Popup::Options => 236.,
                Popup::Comments => 340.,
                _ => 540.,
            }))
            .max_h(relative(POPUP_VH / 100.))
            .on_click(|_, _, cx| cx.stop_propagation());
        match popup {
            Popup::Thread | Popup::ThreadList => return self.thread_popup(frame, w, cx),
            Popup::Sidebar(menu @ navigation::SidebarMenu::PickIcon(_)) => {
                return self.sidebar_popup(menu, frame, w, cx);
            }
            Popup::Sidebar(menu) => {
                return standalone(self.sidebar_popup(menu, MenuFrame::OPAQUE, w, cx));
            }
            Popup::Table(area, palette) => {
                return standalone(self.grid_menu(area, palette, MenuFrame::OPAQUE, w, cx));
            }
            Popup::Language(_)
            | Popup::Row(..)
            | Popup::Rename(_)
            | Popup::Destination(_)
            | Popup::Ancestors => {
                return standalone(self.page_overlay(popup, MenuFrame::OPAQUE, w, cx));
            }
            Popup::Backlinks => return self.backlinks_popup(frame, w, cx),
            Popup::DateMention => return self.date_popup(frame, w, cx),
            Popup::Mention(i) => return self.mention_menu(i, frame, w, cx),
            Popup::InlineEmoji(_) if !self.slash.emoji_visible() => {
                return div().id("before-emoji-filter");
            }
            Popup::Icons
            | Popup::CalloutIcon(..)
            | Popup::Reaction
            | Popup::InlineEmoji(_)
            | Popup::Cover => {
                return self.header_picker(frame, w, cx);
            }
            Popup::Search | Popup::NewTab => return self.search_dialog(w, cx),
            Popup::TabMenu(i) | Popup::MoveTab(i) => return self.tab_menu(i, w, cx),
            Popup::Groups => return self.tab_menu(self.active, w, cx),
            Popup::TabHistory(forward) => return self.history_popup(forward, frame, w, cx),
            Popup::NameGroup(_) => return self.group_prompt(w, cx),
            Popup::PageList(kind) => {
                return standalone(self.flyout(kind, MenuFrame::OPAQUE, w, cx));
            }
            Popup::SectionMenu(kind) => return self.section_menu(kind, frame, w, cx),
            Popup::Trash => return self.trash_popup(frame, w, cx),
            Popup::Workspace | Popup::Footer => return self.footer_popup(popup, frame, w, cx),
            Popup::LibraryMenu(which) => return self.library_popup(which, frame, w, cx),
            Popup::Share => return self.share_popup(frame, w, cx),
            Popup::Comments => {
                let mut comments = column()
                    .id("comments")
                    .min_h_0()
                    .overflow_y_scroll()
                    .gap(px(12.));
                for text in &self.page().comments {
                    comments = comments.child(
                        column()
                            .gap(px(3.))
                            .flex_shrink_0()
                            .child(div().text_color(rgb(LABEL)).text_size(px(12.)).child("You"))
                            .child(text.clone()),
                    );
                }
                panel = panel
                    .p(px(14.))
                    .gap(px(12.))
                    .child(div().font_weight(FontWeight::SEMIBOLD).child("Comments"))
                    .child(comments)
                    .child(
                        row()
                            .border_t_1()
                            .border_color(rgb(0x404040))
                            .pt(px(10.))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .line_height(px(20.))
                                    .child(self.comment.clone()),
                            )
                            .child(
                                button("submit-comment")
                                    .text_color(rgb(0x569fef))
                                    .child("Add")
                                    .on_click(cx.listener(|s, _, w, cx| s.add_comment(w, cx))),
                            ),
                    );
            }
            Popup::Options | Popup::Appearance | Popup::More => {
                panel = self.page_actions(frame, w, cx)
            }
            Popup::Versions => return self.versions(w, cx),
            Popup::Desktop => {
                panel = panel
                    .p(px(20.))
                    .gap(px(12.))
                    .child(
                        div()
                            .text_size(px(20.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Notion Phoenix"),
                    )
                    .child(phoenix_logo(48.))
                    .child(concat!(
                        "Preview ",
                        env!("CARGO_PKG_VERSION"),
                        " · Rust and GPUI"
                    ))
                    .child("An independent offline editor. Not affiliated with Notion Labs.")
                    .child(
                        button("hide-beta-banner")
                            .child(if self.workspace.hide_beta {
                                "Show sync shortcut"
                            } else {
                                "Hide sync shortcut"
                            })
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.workspace.hide_beta = !s.workspace.hide_beta;
                                s.popup = None;
                                s.save(cx)
                            })),
                    )
            }
            Popup::AppMenu => return self.app_menu_popup(frame, w, cx),
            Popup::Help => return self.help_popup(frame, w, cx),
            Popup::Settings => return self.settings_popup(frame, w, cx),
            Popup::Shortcuts => return self.shortcuts_popup(frame, w, cx),
            Popup::InboxFilter => return self.inbox_filter(frame, cx),
            Popup::Calendar => return self.calendar_overlay(w, cx),
            Popup::Slash(i) | Popup::Block(i) | Popup::BlockSub(i, _) | Popup::Turn(i) => {
                return self.block_menu(i, frame, w, cx);
            }
        }
        div()
            .id("dismiss")
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .when(options, |el| {
                el.justify_end()
                    .pt(px(
                        if matches!(popup, Popup::Options | Popup::Appearance | Popup::More) {
                            tab_height(w) + (TOPBAR_HEIGHT + MENU_ROW) / 2. + ACTIONS_GAP
                        } else {
                            76.
                        },
                    ))
                    .pr(px(9.))
                    .items_start()
            })
            .when(!options, |el| {
                el.bg(rgba(0x00000065)).justify_center().items_center()
            })
            .child(panel)
            .on_click(cx.listener(|s, _, w, cx| {
                s.popup = None;
                s.focus.focus(w, cx);
                cx.notify()
            }))
    }
}

impl Render for Nori {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        image_cache(self.media.clone())
            .size_full()
            .child(self.content(w, cx))
    }
}
impl Nori {
    fn content(&mut self, w: &mut Window, cx: &mut Context<Self>) -> Div {
        self.workspace.preferences.theme.apply(w.appearance());
        self.release_command(cx);
        if self.trash_preview().is_none() && !self.trash.document.blocks.is_empty() {
            self.trash.document = Default::default();
            self.trash.grids = Default::default();
            self.trash.header = Default::default();
        }
        self.effects.release(
            w,
            matches!(self.popup, Some(Popup::Search | Popup::NewTab)),
            cx.has_active_drag(),
        );
        if self.popup.is_none() {
            self.page_actions.cancel_hover();
        }
        if let Some(index) = self.presentation {
            if self.popup_layers.iter().any(|layer| layer.key().is_some()) {
                self.popup_layers = Default::default();
            }
            return self.slides(index, cx);
        }
        let min_client = self.tab_nav_width(TAB_NAV_START)
            + self.workspace.preferences.zoom.caption_width()
            + TAB_CAPTION_GAP
            + PLUS_WIDTH
            + TAB_MIN;
        let frame = self.panel.animate(w, cx, min_client);
        let layer = self.sidebar_layer(frame, w, cx);
        let inbox = self.inbox_layer(w, cx);
        row()
            .size_full()
            .bg(rgb(CANVAS))
            .text_color(rgb(TEXT))
            .text_size(px(14.))
            .font_family("Segoe UI Variable Display")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::keys))
            .capture_key_down(cx.listener(Self::capture_desktop_key))
            .child(Self::zoom_wheel(cx))
            .when(matches!(self.popup, Some(Popup::Mention(_))), |el| {
                el.capture_action(cx.listener(|s, _: &crate::input::Enter, w, cx| {
                    s.capture_mention("enter", w, cx)
                }))
                .capture_action(
                    cx.listener(|s, _: &crate::input::Up, w, cx| s.capture_mention("up", w, cx)),
                )
                .capture_action(
                    cx.listener(|s, _: &crate::input::Down, w, cx| {
                        s.capture_mention("down", w, cx)
                    }),
                )
            })
            .when(
                matches!(self.popup, Some(Popup::InlineEmoji(_))) && self.slash.emoji_visible(),
                |el| {
                    el.capture_action(cx.listener(|s, _: &crate::input::Enter, w, cx| {
                        s.capture_emoji("enter", w, cx)
                    }))
                    .capture_action(
                        cx.listener(|s, _: &crate::input::Up, w, cx| s.capture_emoji("up", w, cx)),
                    )
                    .capture_action(cx.listener(|s, _: &crate::input::Down, w, cx| {
                        s.capture_emoji("down", w, cx)
                    }))
                    .capture_action(cx.listener(|s, _: &crate::input::Left, w, cx| {
                        s.capture_emoji("left", w, cx)
                    }))
                    .capture_action(cx.listener(
                        |s, _: &crate::input::Right, w, cx| s.capture_emoji("right", w, cx),
                    ))
                },
            )
            .when(self.editor_state.bar.colors && self.popup.is_none(), |el| {
                el.capture_action(
                    cx.listener(|s, _: &crate::input::Up, w, cx| s.palette_key(-1, w, cx)),
                )
                .capture_action(
                    cx.listener(|s, _: &crate::input::Down, w, cx| s.palette_key(1, w, cx)),
                )
                .capture_action(
                    cx.listener(|s, _: &crate::input::Enter, w, cx| s.palette_key(0, w, cx)),
                )
            })
            .child(div().w(px(self.panel.reserved)).flex_shrink_0())
            .child(
                column()
                    .h_full()
                    .flex_1()
                    .min_w_0()
                    .child(self.titlebar(w, cx))
                    .child(
                        row()
                            .flex_1()
                            .min_h_0()
                            .items_stretch()
                            .child(div().flex_shrink_0().w(px(self.inbox_space(w))))
                            .child(
                                if let Some(view) = self
                                    .library_view()
                                    .filter(|_| self.trash_preview().is_none())
                                {
                                    self.library_page(view, w, cx)
                                } else {
                                    column()
                                        .flex_1()
                                        .min_w_0()
                                        .child(if let Some(id) = self.trash_preview() {
                                            self.trash_banner(id, cx).into_any_element()
                                        } else {
                                            self.toolbar(w, cx).into_any_element()
                                        })
                                        .when_some(self.error.clone(), |el, error| {
                                            el.child(div().bg(rgb(0x60312a)).p(px(9.)).child(error))
                                        })
                                        .child(self.editor(w, cx))
                                },
                            ),
                    ),
            )
            .on_mouse_exit(cx.listener(Self::sidebar_exit))
            .on_mouse_move(cx.listener(|s, e: &MouseMoveEvent, w, cx| {
                if s.picture_move(e, cx) {
                    return;
                }
                if s.track_inbox_resize(e, cx) || s.track_sidebar(e, w, cx) {
                    return;
                }
                if s.tables.edge.is_some() {
                    if e.pressed_button == Some(MouseButton::Left) {
                        s.move_grid_drag(e.position, cx)
                    } else {
                        s.tables.edge = None;
                        cx.notify()
                    }
                    return;
                }
                if let Some((at, origin, width)) = s.tables.resizing {
                    if e.pressed_button == Some(MouseButton::Left) {
                        s.table_mut(at.block).widths[at.col] =
                            (width + f32::from(e.position.x - origin)).max(CELL_MIN_W);
                        cx.notify();
                    } else {
                        s.end_resize(cx)
                    }
                    return;
                }
                if e.pressed_button.is_none() {
                    s.tables.anchor = None
                }
                s.drag_scroll(e, cx);
                s.drag_selection(e, w, cx);
                if s.tab_drag.is_some() && e.pressed_button != Some(MouseButton::Left) {
                    s.tab_drag = None;
                    cx.notify()
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|s, e: &MouseUpEvent, w, cx| {
                    s.finish_picture_drag(cx);
                    s.finish_inbox_resize(w, cx);
                    s.commit_grid_drag(e.position, w, cx);
                    s.end_resize(cx);
                    s.tables.anchor = None;
                    s.finish_sidebar_drag(w, cx);
                    s.editor_state.pointer = None;
                    s.drop_tab(cx);
                    s.dragging = None;
                }),
            )
            .when_some(self.tables.edge.filter(|d| d.moved), |el, d| {
                el.child(
                    hint(" ")
                        .absolute()
                        .left(d.position.x + px(10.))
                        .top(d.position.y + px(10.))
                        .child(format!("{} × {}", d.size.0, d.size.1)),
                )
            })
            .children(self.token_overlay(w, cx))
            .when_some(self.formatting(w, cx), |el, bar| el.child(bar))
            .children(self.editor_state.bar.layer.finish(w, cx))
            .children(self.editor_state.bar.palette.finish(w, cx))
            .when_some(self.editor_state.link_field, |el, i| {
                el.child(self.link_menu(i, w, cx))
            })
            .children(self.links.layer.finish(w, cx))
            .when(self.equation.field.is_some(), |el| {
                el.child(self.equation_popup(w, cx))
            })
            .children(self.equation.layer.finish(w, cx))
            .when(self.editor_state.find.open, |el| {
                el.child(self.find_bar(w, cx))
            })
            .children(self.editor_state.find.layer.finish(w, cx))
            .when_some(inbox, |el, pane| el.child(pane))
            .when_some(layer, |el, pane| el.child(pane))
            .when_some(self.inbox_drag_layer(cx), |el, drag| el.child(drag))
            .when_some(self.popup, |el, p| el.child(self.overlay(w, p, cx)))
            .children(
                self.popup_layers
                    .iter_mut()
                    .filter_map(|layer| layer.finish(w, cx)),
            )
            .children(
                self.calendar_ui
                    .layers
                    .iter_mut()
                    .filter_map(|layer| layer.finish(w, cx)),
            )
            .children(self.picture_overlay(w, cx))
            .children(self.render_toasts(w, cx))
            .when_some(self.render_confirmation(w, cx), |e, d| e.child(d))
            .children(
                self.dialog
                    .layers
                    .iter_mut()
                    .filter_map(|layer| layer.finish(w, cx)),
            )
    }
}

#[derive(Clone, Copy)]
struct BlockDrag {
    page: usize,
    index: usize,
}
struct DragPreview(String);
impl Render for DragPreview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        row()
            .px_2()
            .py_1()
            .max_w(px(420.))
            .min_w(px(60.))
            .truncate()
            .rounded_md()
            .bg(rgb(POPOVER))
            .shadow_md()
            .text_color(rgb(TEXT))
            .child(self.0.clone())
    }
}
impl Nori {
    fn block_target(&self, drag: BlockDrag, point: Point<Pixels>) -> Option<(usize, Placement)> {
        let p = self.page();
        if p.locked
            || self.trash_preview().is_some()
            || self.id() != drag.page
            || drag.index >= p.blocks.len()
            || !self.scroll.bounds().contains(&point)
        {
            return None;
        }
        let point = point - self.scroll.offset();
        let (i, row) =
            (self.scroll.top_item().max(2)..=self.scroll.bottom_item()).find_map(|item| {
                if p.blocks.get(item - 2)?.structural() {
                    return None;
                }
                let row = self.scroll.bounds_for_item(item)?;
                (point.y >= row.top()
                    && point.y < row.bottom()
                    && point.x >= row.left()
                    && point.x <= row.right())
                .then_some((item - 2, row))
            })?;
        p.blocks.get(i)?;
        // The last visible descendant owns the vertical space for all the
        // closing frames. Resolve their padding before excluding the drag source
        // so that a last child can be pulled out of its own parent.
        let closing = self.closing_frames(i);
        let from_bottom = f32::from(row.bottom() - point.y);
        let target = closing
            .iter()
            .find(|(_, inset)| from_bottom <= *inset)
            .map_or(i, |&(frame, _)| frame);
        if (drag.index..p.tree_end(drag.index)).contains(&target) {
            return None;
        }
        let mut bounds = self.selectable_bounds(target)?;
        if point.x < bounds.left() - px(DROP_LEFT) || point.x > bounds.right() {
            return None;
        }
        // Non-frame rows keep their own edge hit zones even when a drop
        // below them will insert after their entire subtree.
        if !p.blocks[target].kind.is_frame() {
            bounds.size.height = row.size.height - px(outside_padding(closing, target));
        }
        if p.blocks[target].toggle_open() == Some(true) && p.tree_end(target) == target + 1 {
            let height = if p.small { 21. } else { 24. };
            bounds.size.height -= px(height + 2. * CAPTION_BLOCK_PAD_Y);
            if point.y > bounds.bottom() {
                return None;
            }
        }
        let edge = drop_edge(
            f32::from(bounds.size.height),
            f32::from(point.y - bounds.top()),
        )?;
        Some((target, edge))
    }

    fn closing_frames(&self, row: usize) -> &[(usize, f32)] {
        self.editor_state
            .frame_ends
            .get(&row)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }

    // Logical positions before the editor's scroll offset. Match the actual
    // selectable, excluding the gutter and any enclosing frame's bottom edge.
    fn selectable_bounds(&self, index: usize) -> Option<Bounds<Pixels>> {
        let page = self.page();
        page.blocks.get(index)?;
        let mut bounds = self.scroll.bounds_for_item(index + 2)?;
        let m = gutter::Metrics::for_block(page, index);
        let skip = px(gutter::GUTTER + m.extra_left - selectable_inset(page.blocks[index].kind));
        bounds.origin.x += skip;
        bounds.size.width -= skip;
        let (last, tail) = (index..page.tree_end(index)).rev().find_map(|row| {
            let b = self.scroll.bounds_for_item(row + 2)?;
            (b.size.height > px(0.)).then_some((row, b))
        })?;
        bounds.size.height =
            tail.bottom() - bounds.top() - px(outside_padding(self.closing_frames(last), index));
        Some(bounds)
    }

    fn drop_row(
        &mut self,
        d: BlockDrag,
        target: usize,
        placement: Placement,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.editor_state.drop_line = None;
        if self.page().locked || self.id() != d.page {
            return;
        }
        if let Some(at) = self.page_mut().relocate(d.index, target, placement) {
            self.page_mut().mark_edited();
            self.rebuild(w, cx);
            self.focus_field(at + 1, 0, w, cx);
            self.save(cx)
        }
    }
}

fn selectable_inset(kind: Kind) -> f32 {
    if kind == Kind::Callout {
        0.
    } else {
        BLOCK_PAD_X
    }
}

fn outside_padding(closing: &[(usize, f32)], target: usize) -> f32 {
    closing
        .iter()
        .rev()
        .find(|(frame, _)| *frame < target)
        .map_or(0., |&(_, inset)| inset)
}

fn drop_edge(height: f32, y: f32) -> Option<Placement> {
    if height > DROP_SHORT && y > DROP_EDGE && height - y > DROP_EDGE {
        return None;
    }
    Some(if y < height - y {
        Placement::Above
    } else {
        Placement::Below
    })
}

#[cfg(test)]
mod drag_tests {
    use super::{Placement::*, drop_edge};
    #[test]
    fn uses_nearest_edge_except_in_tall_block_interior() {
        assert_eq!(drop_edge(40., 19.), Some(Above));
        assert_eq!(drop_edge(40., 21.), Some(Below));
        assert_eq!(drop_edge(90., 25.), Some(Above));
        assert_eq!(drop_edge(90., 26.), None);
        assert_eq!(drop_edge(90., 65.), Some(Below));
    }
}
