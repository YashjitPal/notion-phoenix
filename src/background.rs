//! One session per workspace catalog. Tray and shortcut handles stay on the UI thread.
use super::*;
use anyhow::Result;
use global_hotkey::{
    GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
    hotkey::{CMD_OR_CTRL, Code, HotKey, Modifiers},
};
use std::{
    fs::{self, File},
    path::Path,
    time::Duration,
};
use tray_icon::{
    TrayIcon, TrayIconBuilder, TrayIconEvent,
    menu::{Menu, MenuEvent, MenuItem},
};

pub struct Instance {
    _lock: File,
    request: PathBuf,
    setting: PathBuf,
    search: bool,
}
impl Instance {
    pub fn acquire(root: &Path, search: bool) -> Result<Option<Self>> {
        if let Some(parent) = root.parent() {
            fs::create_dir_all(parent)?;
        }
        let lock = File::options()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(root.with_extension("instance"))?;
        let request = root.with_extension("activate");
        match lock.try_lock() {
            Ok(()) => {}
            Err(std::fs::TryLockError::WouldBlock) => {
                fs::write(request, if search { "search" } else { "open" })?;
                return Ok(None);
            }
            Err(e) => return Err(e.into()),
        }
        let _ = fs::remove_file(&request);
        Ok(Some(Self {
            _lock: lock,
            request,
            setting: root.with_extension("background"),
            search,
        }))
    }
}
struct Shortcut(GlobalHotKeyManager, HotKey);
impl Shortcut {
    fn register() -> Option<Self> {
        if cfg!(target_os = "linux") && std::env::var_os("WAYLAND_DISPLAY").is_some() {
            return None;
        }
        let manager = GlobalHotKeyManager::new().ok()?;
        for modifier in [Modifiers::SHIFT, Modifiers::ALT] {
            let key = HotKey::new(Some(CMD_OR_CTRL | modifier), Code::KeyK);
            if manager.register(key).is_ok() {
                return Some(Self(manager, key));
            }
        }
        None
    }
}
impl Drop for Shortcut {
    fn drop(&mut self) {
        let _ = self.0.unregister(self.1);
    }
}
struct Controls {
    _tray: TrayIcon,
    shortcut: Option<Shortcut>,
    search: MenuItem,
    open: MenuItem,
    quit: MenuItem,
}
impl Controls {
    fn new() -> Result<Self> {
        let menu = Menu::new();
        let search = MenuItem::new("Search pages…", true, None);
        let open = MenuItem::new("Open Notion Phoenix", true, None);
        let quit = MenuItem::new("Quit Notion Phoenix", true, None);
        menu.append(&search)?;
        menu.append(&open)?;
        menu.append(&quit)?;
        let icon = image::load_from_memory(include_bytes!("../assets/phoenix-96.png"))?
            .thumbnail(32, 32)
            .into_rgba8();
        let (width, height) = icon.dimensions();
        let icon = tray_icon::Icon::from_rgba(icon.into_raw(), width, height)?;
        let tray = TrayIconBuilder::new()
            .with_tooltip("Notion Phoenix")
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .with_icon(icon)
            .build()?;
        Ok(Self {
            _tray: tray,
            shortcut: Shortcut::register(),
            search,
            open,
            quit,
        })
    }
}
struct Session {
    instance: Instance,
    controls: Option<Controls>,
    main: WindowHandle<Nori>,
}
impl Global for Session {}
pub fn status(cx: &App) -> (bool, &'static str) {
    let Some(controls) = cx.try_global::<Session>().and_then(|s| s.controls.as_ref()) else {
        return (
            false,
            "Keep Phoenix running when you close the window and search from the system tray or menu bar.",
        );
    };
    (
        true,
        if controls.shortcut.is_none() {
            "Use the tray or launch Phoenix with --search. The global shortcut is unavailable."
        } else if controls
            .shortcut
            .as_ref()
            .is_some_and(|s| s.1.mods.contains(Modifiers::ALT))
        {
            if cfg!(target_os = "macos") {
                "Press ⌘ + Option + K anywhere. Quit from the menu bar."
            } else {
                "Press Ctrl + Alt + K anywhere. Quit from the tray menu."
            }
        } else if cfg!(target_os = "macos") {
            "Press ⌘ + Shift + K anywhere. Quit from the menu bar."
        } else {
            "Press Ctrl + Shift + K anywhere. Quit from the tray menu."
        },
    )
}
pub fn toggle(cx: &mut App) -> Result<()> {
    anyhow::ensure!(
        cx.try_global::<Session>().is_some(),
        "Background search unavailable"
    );
    let session = cx.global_mut::<Session>();
    let flag = &session.instance.setting;
    if session.controls.is_some() {
        fs::write(flag, "off")?;
        session.controls = None;
    } else {
        let controls = Controls::new()?;
        fs::write(flag, "on")?;
        session.controls = Some(controls);
    }
    Ok(())
}

#[cfg(windows)]
fn visibility(w: &Window, show: bool) -> bool {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    #[link(name = "user32")]
    unsafe extern "system" {
        fn ShowWindowAsync(hwnd: isize, cmd: i32) -> i32;
    }
    let Ok(handle) = HasWindowHandle::window_handle(w) else {
        return false;
    };
    let RawWindowHandle::Win32(win) = handle.as_raw() else {
        return false;
    };
    // The HWND belongs to this live GPUI window. Post SW_SHOW or SW_HIDE
    // to avoid entering the GPUI close callback recursively.
    unsafe { ShowWindowAsync(win.hwnd.get(), if show { 5 } else { 0 }) != 0 }
}
pub fn park(w: &mut Window, cx: &mut App) -> bool {
    if !status(cx).0 {
        return false;
    }
    #[cfg(windows)]
    if visibility(w, false) {
        return true;
    }
    w.minimize_window();
    true
}
fn restore(main: WindowHandle<Nori>, page: Option<usize>, cx: &mut App) {
    cx.activate(true);
    let _ = main.update(cx, |app, w, cx| {
        #[cfg(windows)]
        visibility(w, true);
        w.activate_window();
        if let Some(id) = page {
            app.open(id, false, w, cx);
        }
        cx.notify();
    });
}

enum Action {
    Search,
    Open,
    Quit,
}
impl Session {
    fn action(&mut self, check_file: bool) -> Option<Action> {
        if std::mem::take(&mut self.instance.search) {
            return Some(Action::Search);
        }
        if check_file
            && self.instance.request.exists()
            && let Ok(s) = fs::read_to_string(&self.instance.request)
            && matches!(s.as_str(), "open" | "search")
            && fs::remove_file(&self.instance.request).is_ok()
        {
            return Some(if s == "search" {
                Action::Search
            } else {
                Action::Open
            });
        }
        let controls = self.controls.as_ref()?;
        while let Ok(event) = MenuEvent::receiver().try_recv() {
            if &event.id == controls.quit.id() {
                return Some(Action::Quit);
            }
            if &event.id == controls.open.id() {
                return Some(Action::Open);
            }
            if &event.id == controls.search.id() {
                return Some(Action::Search);
            }
        }
        while let Ok(event) = TrayIconEvent::receiver().try_recv() {
            if matches!(
                event,
                TrayIconEvent::Click {
                    button: tray_icon::MouseButton::Left,
                    button_state: tray_icon::MouseButtonState::Up,
                    ..
                }
            ) {
                return Some(Action::Search);
            }
        }
        while let Ok(event) = GlobalHotKeyEvent::receiver().try_recv() {
            if event.state == HotKeyState::Pressed
                && controls
                    .shortcut
                    .as_ref()
                    .is_some_and(|s| s.1.id() == event.id)
            {
                return Some(Action::Search);
            }
        }
        None
    }
}
// Legacy installations wrote "on" and used a missing file for the default.
fn background_enabled(path: &Path) -> bool {
    match fs::read_to_string(path) {
        Ok(value) => value.trim() == "on",
        Err(e) => e.kind() == std::io::ErrorKind::NotFound,
    }
}

pub fn start(instance: Instance, main: WindowHandle<Nori>, cx: &mut App) {
    let controls = if background_enabled(&instance.setting) {
        match Controls::new() {
            Ok(controls) => Some(controls),
            Err(_) => {
                let _ = main.update(cx, |s, _, cx| {
                    s.toasts.post(
                        "The system tray is unavailable. Closing the window will quit Phoenix.",
                    );
                    cx.notify();
                });
                None
            }
        }
    } else {
        None
    };
    cx.set_global(Session {
        instance,
        controls,
        main,
    });
    cx.spawn(async move |cx| {
        let mut ticks = 0u8;
        loop {
            let (action, enabled) = cx.update(|cx| {
                let s = cx.global_mut::<Session>();
                (
                    s.action(ticks % 4 == 0 || s.controls.is_none()),
                    s.controls.is_some(),
                )
            });
            match action {
                Some(Action::Quit) => {
                    cx.update(|cx| cx.quit());
                    return;
                }
                Some(Action::Open) => cx.update(|cx| restore(main, None, cx)),
                Some(Action::Search) => cx.update(launch),
                None => {}
            }
            ticks = ticks.wrapping_add(1);
            cx.background_executor()
                .timer(Duration::from_millis(if enabled { 95 } else { 450 }))
                .await;
        }
    })
    .detach();
}

fn launch(cx: &mut App) {
    let main = cx.global::<Session>().main;
    if let Some(existing) = cx
        .windows()
        .into_iter()
        .find_map(|h| h.downcast::<Launcher>())
    {
        let _ = existing.update(cx, |_, w, _| w.activate_window());
        return;
    }
    let Ok(app) = main.read(cx) else { return };
    let shared = app.shared.clone();
    let bounds = Bounds::centered(None, size(px(600.), px(408.)), cx);
    cx.activate(true);
    let task = cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: None,
            kind: WindowKind::PopUp,
            is_resizable: false,
            is_minimizable: false,
            ..Default::default()
        },
        move |w, cx| cx.new(|cx| Launcher::new(shared, w, cx)),
    );
    cx.spawn(async move |cx| {
        if task.await.is_err() {
            cx.update(|cx| {
                restore(main, None, cx);
                let _ = main.update(cx, |s, w, cx| s.show(Popup::Search, w, cx));
            });
        }
    })
    .detach();
}
struct Launcher {
    workspace: Entity<Workspace>,
    query: Entity<TextInput>,
    selected: usize,
    scroll: ScrollHandle,
}
impl Launcher {
    fn new(workspace: Entity<Workspace>, w: &mut Window, cx: &mut Context<Self>) -> Self {
        let query = cx.new(|cx| TextInput::new(String::new(), "Search pages…", true, cx));
        cx.subscribe_in(&query, w, |s, _, edit: &Edit, w, cx| {
            match edit {
                Edit::Change => s.selected = 0,
                Edit::Step(delta) => {
                    s.selected = s
                        .selected
                        .saturating_add_signed(*delta)
                        .min(s.results(cx).len().saturating_sub(1))
                }
                Edit::Submit => {
                    if let Some(&id) = s.results(cx).get(s.selected) {
                        s.choose(id, w, cx);
                    }
                    return;
                }
                _ => return,
            }
            s.scroll.scroll_to_item(s.selected);
            cx.notify();
        })
        .detach();
        cx.observe_window_activation(w, |_, w, _| {
            if !w.is_window_active() {
                w.remove_window();
            }
        })
        .detach();
        w.activate_window();
        query.update(cx, |q, cx| q.focus_at(0, w, cx));
        Self {
            workspace,
            query,
            selected: 0,
            scroll: ScrollHandle::new(),
        }
    }
    fn results(&self, cx: &App) -> Vec<usize> {
        self.workspace.read(cx).search(&self.query.read(cx).content)
    }
    fn choose(&self, id: usize, w: &mut Window, cx: &mut Context<Self>) {
        let main = cx.global::<Session>().main;
        w.remove_window();
        cx.defer(move |cx| restore(main, Some(id), cx));
    }
}
impl Render for Launcher {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        use crate::{
            reference::{BORDER, CANVAS, HOVER, LABEL, TEXT},
            theme::rgb,
        };
        let ws = self.workspace.read(cx);
        let results = self.results(cx);
        let mut list = div()
            .id("quick-results")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.scroll);
        if results.is_empty() {
            list = list.child(
                div()
                    .p(px(18.))
                    .text_color(rgb(LABEL))
                    .child("No pages found"),
            );
        }
        for (i, id) in results.into_iter().enumerate() {
            let p = &ws.pages[id];
            list = list.child(
                div()
                    .id(("quick", id))
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .px(px(12.))
                    .h(px(38.))
                    .rounded(px(6.))
                    .when(i == self.selected, |e| e.bg(rgb(HOVER)))
                    .hover(|e| e.bg(rgb(HOVER)))
                    .cursor_pointer()
                    .child(icons::page_icon(p.display_icon()))
                    .child(div().truncate().child(p.name().to_string()))
                    .on_click(cx.listener(move |s, _, w, cx| s.choose(id, w, cx))),
            );
        }
        div()
            .size_full()
            .bg(rgb(CANVAS))
            .text_color(rgb(TEXT))
            .flex()
            .flex_col()
            .p(px(10.))
            .gap(px(8.))
            .on_key_down(|e, w, _| {
                if e.keystroke.key == "escape" {
                    w.remove_window();
                }
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .h(px(48.))
                    .px(px(12.))
                    .border_b_1()
                    .border_color(rgb(BORDER))
                    .child(icons::icon("search", 18.))
                    .child(div().flex_1().min_w_0().child(self.query.clone())),
            )
            .child(list)
            .child(
                div()
                    .px(px(12.))
                    .text_size(px(12.))
                    .text_color(rgb(LABEL))
                    .child("↑ ↓ Navigate     Enter Open     Esc Close"),
            )
    }
}
