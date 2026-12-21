//! Real desktop interaction test. No global keyboard input or clipboard changes.
use super::{Nori, Workspace, input, open_desktop, rich_text::Format};
use anyhow::{Result, ensure};
use gpui::{App, AppContext, AsyncApp, Keystroke, WindowHandle, point, px};
use std::time::Duration;

async fn key(cx: &mut AsyncApp, window: WindowHandle<Nori>, key: &'static str) -> Result<()> {
    let stroke = Keystroke::parse(key)?;
    cx.update_window(window.into(), |_, w, cx| w.dispatch_keystroke(stroke, cx))?;
    cx.background_executor()
        .timer(Duration::from_millis(90))
        .await;
    Ok(())
}

async fn pointer(
    cx: &mut AsyncApp,
    window: WindowHandle<Nori>,
    from: gpui::Point<gpui::Pixels>,
    to: gpui::Point<gpui::Pixels>,
) -> Result<()> {
    pointer_with(cx, window, from, to, Default::default(), 1).await
}
async fn pointer_with(
    cx: &mut AsyncApp,
    window: WindowHandle<Nori>,
    from: gpui::Point<gpui::Pixels>,
    to: gpui::Point<gpui::Pixels>,
    modifiers: gpui::Modifiers,
    count: usize,
) -> Result<()> {
    pointer_button(
        cx,
        window,
        from,
        to,
        modifiers,
        count,
        gpui::MouseButton::Left,
    )
    .await
}
async fn pointer_button(
    cx: &mut AsyncApp,
    window: WindowHandle<Nori>,
    from: gpui::Point<gpui::Pixels>,
    to: gpui::Point<gpui::Pixels>,
    modifiers: gpui::Modifiers,
    count: usize,
    button: gpui::MouseButton,
) -> Result<()> {
    use gpui::{MouseDownEvent, MouseMoveEvent, MouseUpEvent, PlatformInput};
    for event in [
        PlatformInput::MouseMove(MouseMoveEvent {
            position: from,
            pressed_button: None,
            modifiers,
        }),
        PlatformInput::MouseDown(MouseDownEvent {
            button,
            position: from,
            modifiers,
            click_count: count,
            first_mouse: false,
        }),
        PlatformInput::MouseMove(MouseMoveEvent {
            position: to,
            pressed_button: Some(button),
            modifiers,
        }),
        PlatformInput::MouseUp(MouseUpEvent {
            button,
            position: to,
            modifiers,
            click_count: count,
        }),
    ] {
        cx.update_window(window.into(), |_, w, cx| w.dispatch_event(event, cx))?;
        cx.background_executor()
            .timer(Duration::from_millis(80))
            .await
    }
    Ok(())
}

async fn start_block_drag(
    cx: &mut AsyncApp,
    window: WindowHandle<Nori>,
    start: gpui::Point<gpui::Pixels>,
    top: gpui::Point<gpui::Pixels>,
) -> Result<()> {
    use gpui::{MouseButton::Left, MouseDownEvent, MouseMoveEvent, PlatformInput};
    use gpui::{point, px};
    for event in [
        PlatformInput::MouseMove(MouseMoveEvent {
            position: start,
            ..Default::default()
        }),
        PlatformInput::MouseDown(MouseDownEvent {
            position: start,
            button: Left,
            click_count: 1,
            ..Default::default()
        }),
        PlatformInput::MouseMove(MouseMoveEvent {
            position: start + point(px(8.), px(0.)),
            pressed_button: Some(Left),
            ..Default::default()
        }),
        PlatformInput::MouseMove(MouseMoveEvent {
            position: top,
            pressed_button: Some(Left),
            ..Default::default()
        }),
    ] {
        cx.update_window(window.into(), |_, w, cx| w.dispatch_event(event, cx))?;
        cx.background_executor()
            .timer(Duration::from_millis(90))
            .await;
    }
    Ok(())
}
async fn finish_block_drag(
    cx: &mut AsyncApp,
    window: WindowHandle<Nori>,
    top: gpui::Point<gpui::Pixels>,
) -> Result<()> {
    use gpui::{MouseButton::Left, MouseUpEvent, PlatformInput};
    cx.update_window(window.into(), |_, w, cx| {
        w.dispatch_event(
            PlatformInput::MouseUp(MouseUpEvent {
                position: top,
                button: Left,
                click_count: 1,
                ..Default::default()
            }),
            cx,
        )
    })?;
    cx.background_executor()
        .timer(Duration::from_millis(120))
        .await;
    Ok(())
}

async fn exercise_gutter(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::{Block, Kind, Popup};
    use gpui::{point, px};
    window.update(cx, |s, w, cx| {
        s.create(false, w, cx);
        let page = s.page_mut();
        page.title = "Gutter".into();
        page.blocks = [
            Kind::Heading,
            Kind::Subheading,
            Kind::Heading3,
            Kind::Heading4,
            Kind::Text,
        ]
        .into_iter()
        .enumerate()
        .map(|(i, kind)| Block {
            kind,
            text: format!("Section {i}"),
            ..Default::default()
        })
        .collect();
        s.rebuild(w, cx);
        s.focus_field(1, 0, w, cx);
        s.save(cx);
    })?;
    cx.background_executor()
        .timer(Duration::from_millis(180))
        .await;
    key(cx, window, "ctrl-/").await?;
    ensure!(
        window.update(cx, |s, _, _| s.popup == Some(Popup::Block(1)))?,
        "Ctrl+/ on H1"
    );
    window.update(cx, |s, w, cx| -> Result<()> {
        let bounds = s.results_scroll.bounds();
        let (paint, alpha) =
            painted_popup(w, bounds).ok_or_else(|| anyhow::anyhow!("missing Ctrl+/ panel"))?;
        ensure!(
            cx.reduce_motion() || (0. < alpha && alpha < 1.),
            "Ctrl+/ should fade in"
        );
        ensure!(
            (bounds.size.width - paint.size.width).abs() < px(1.)
                && (bounds.size.height - paint.size.height).abs() < px(1.),
            "Ctrl+/ should preserve size"
        );
        Ok(())
    })??;
    key(cx, window, "escape").await?;
    for small in [false, true] {
        window.update(cx, |s, _, cx| {
            s.page_mut().small = small;
            s.save(cx)
        })?;
        cx.background_executor()
            .timer(Duration::from_millis(130))
            .await;
        for index in 0..4 {
            let (grip, drop) = window.update(cx, |s, _, cx| {
                let line = s.fields[index + 1].read(cx).text_bounds().unwrap();
                let dest = s.fields[5].read(cx).text_bounds().unwrap();
                (
                    point(line.left() - px(27.), line.center().y),
                    point(dest.left() + px(36.), dest.center().y + px(6.)),
                )
            })?;
            pointer(cx, window, grip, grip).await?;
            ensure!(
                window.update(cx, |s, _, _| s.popup == Some(Popup::Block(index + 1)))?,
                "H{} grip {grip:?}, small={small}",
                index + 1
            );
            let (button, menu, view) = window.update(cx, |s, w, _| {
                (
                    s.page_actions.grip.unwrap(),
                    s.results_scroll.bounds(),
                    w.viewport_size(),
                )
            })?;
            if index == 0 {
                window.update(cx, |_, w, cx| -> Result<()> {
                    let (paint, alpha) = painted_popup(w, menu)
                        .ok_or_else(|| anyhow::anyhow!("missing grip menu {menu:?}"))?;
                    let scale = crate::reference::POPUP_SCALE
                        + (1. - crate::reference::POPUP_SCALE) * alpha;
                    let edge = if button.center().x > menu.center().x {
                        menu.right() - paint.right()
                    } else {
                        menu.left() - paint.left()
                    };
                    ensure!(
                        cx.reduce_motion() || (0. < alpha && alpha < 1.),
                        "Grip panel did not animate"
                    );
                    ensure!(
                        edge.abs() < px(1.)
                            && (paint.center().y - menu.center().y).abs() < px(1.)
                            && (paint.size.width - menu.size.width * scale).abs() < px(1.),
                        "Grip panel pivot drifted {menu:?} {paint:?}"
                    );
                    Ok(())
                })??;
            }
            let expected_y = button
                .center()
                .y
                .clamp(menu.size.height / 2., view.height - menu.size.height / 2.);
            let x_gap = if button.left() >= menu.size.width + px(crate::reference::GRIP_MENU_GAP) {
                button.left() - menu.right()
            } else {
                menu.left() - button.right()
            };
            ensure!(
                button.contains(&grip)
                    && (menu.center().y - expected_y).abs() <= px(1.)
                    && (x_gap - px(crate::reference::GRIP_MENU_GAP)).abs() <= px(1.),
                "H{} panel {menu:?} handle {button:?}",
                index + 1
            );
            key(cx, window, "escape").await?;
            if !small {
                pointer(cx, window, grip, drop).await?;
                ensure!(
                    window.update(cx, |s, _, _| s.page().blocks[4].text
                        == format!("Section {index}"))?,
                    "drag H{} by grip",
                    index + 1
                );
                key(cx, window, "ctrl-z").await?;
            }
        }
    }
    // Drag from the last paragraph into the first heading's top edge.
    // Check the insertion marker before releasing the button.
    let (start, top) = window.update(cx, |s, _, cx| {
        let line = s.fields[5].read(cx).text_bounds().unwrap();
        let dest = s.scroll.bounds_for_item(2).unwrap();
        (
            point(line.left() - px(27.), line.center().y),
            point(dest.center().x, dest.top() + s.scroll.offset().y + px(6.)),
        )
    })?;
    start_block_drag(cx, window, start, top).await?;
    ensure!(
        window.update(cx, |s, _, _| s.effects.ghost.is_some())?,
        "missing drag image"
    );
    let line = window.update(cx, |s, _, _| s.editor_state.drop_line)?;
    ensure!(
        line == Some((0, crate::tree::Placement::Above)),
        "marker above first heading: {line:?}"
    );
    finish_block_drag(cx, window, top).await?;
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[0].text == "Section 4"
            && s.editor_state.drop_line.is_none()
            && s.effects.ghost.is_none())?,
        "move to top and clear indicator"
    );
    key(cx, window, "ctrl-z").await?;
    let plus = window.update(cx, |s, _, cx| {
        let line = s.fields[2].read(cx).text_bounds().unwrap();
        point(line.left() - px(48.), line.center().y)
    })?;
    pointer_with(
        cx,
        window,
        plus,
        plus,
        gpui::Modifiers {
            alt: true,
            ..Default::default()
        },
        1,
    )
    .await?;
    ensure!(
        window.update(cx, |s, _, _| s.popup == Some(Popup::Slash(2))
            && s.page().blocks[2].kind == Kind::Subheading)?,
        "Alt-click above heading"
    );
    key(cx, window, "escape").await?;
    key(cx, window, "ctrl-z").await?;
    pointer(cx, window, plus, plus).await?;
    ensure!(
        window.update(cx, |s, _, cx| s.popup == Some(Popup::Slash(3))
            && s.page().blocks[1].kind == Kind::Subheading
            && s.fields[3].read(cx).command_hint
                == Some(crate::reference::ADD_HINT)
            && !s.block_options(3, cx).contains(&"Red text"))?,
        "insert below heading with gutter-only options"
    );
    for k in ["h", "3", "enter"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[2].kind == Kind::Heading3
            && s.page().blocks[2].text.is_empty())?,
        "gutter filter applies without a slash"
    );
    Ok(())
}

#[derive(Clone, Copy)]
struct Sections {
    block_actions: bool,
    discussions: bool,
    navigation: bool,
    outliner: bool,
    surface: bool,
    search: bool,
    toasts: bool,
    media: bool,
    formatting: bool,
    find: bool,
    links: bool,
    callout: bool,
    callout_layout: bool,
    quote: bool,
    tasks: bool,
    tab_strip: bool,
    zoom: bool,
    hover: bool,
    backlinks: bool,
    share: bool,
    settings: bool,
    footer: bool,
    application: bool,
    help: bool,
    calendar: bool,
    inbox: bool,
    trash: bool,
    dates: bool,
    mentions: bool,
    inline: bool,
    advanced: bool,
    slash: bool,
    actions: bool,
    sidebar: bool,
    gutter: bool,
    editor: bool,
    table: bool,
    menus: bool,
}
impl Sections {
    fn from_env() -> Self {
        let section = std::env::var("NORI_TEST_SECTION").unwrap_or_else(|_| "all".into());
        assert!(
            matches!(
                section.as_str(),
                "all"
                    | "upload"
                    | "showcase"
                    | "columns"
                    | "residency"
                    | "edges"
                    | "block_actions"
                    | "discussions"
                    | "outliner"
                    | "surface"
                    | "search"
                    | "toasts"
                    | "media"
                    | "formatting"
                    | "find"
                    | "links"
                    | "callout"
                    | "callout_layout"
                    | "quote"
                    | "tasks"
                    | "tab_strip"
                    | "zoom"
                    | "hover"
                    | "backlinks"
                    | "share"
                    | "settings"
                    | "footer"
                    | "spaces"
                    | "application"
                    | "help"
                    | "calendar"
                    | "inbox"
                    | "trash"
                    | "dates"
                    | "mentions"
                    | "inline"
                    | "advanced"
                    | "slash"
                    | "actions"
                    | "navigation"
                    | "sidebar"
                    | "gutter"
                    | "editor"
                    | "table"
                    | "menus"
            ),
            "unknown NORI_TEST_SECTION {section}"
        );
        let active = |name: &str| section == "all" || section == name;
        Self {
            block_actions: active("block_actions"),
            discussions: active("discussions"),
            navigation: active("navigation"),
            actions: active("actions"),
            surface: active("surface"),
            search: active("search"),
            toasts: active("toasts"),
            media: active("media"),
            formatting: active("formatting"),
            find: active("find"),
            links: active("links"),
            callout: active("callout"),
            callout_layout: active("callout_layout"),
            quote: active("quote"),
            tasks: active("tasks"),
            tab_strip: active("tab_strip"),
            zoom: active("zoom"),
            hover: active("hover"),
            backlinks: active("backlinks"),
            share: active("share"),
            settings: active("settings"),
            footer: active("footer"),
            application: active("application"),
            help: active("help"),
            calendar: active("calendar"),
            inbox: active("inbox"),
            trash: active("trash"),
            dates: active("dates"),
            mentions: active("mentions"),
            inline: active("inline"),
            advanced: active("advanced"),
            slash: active("slash"),
            outliner: active("outliner"),
            sidebar: active("sidebar"),
            gutter: active("gutter"),
            editor: active("editor"),
            table: active("table"),
            menus: active("menus"),
        }
    }
}

// Keep release screenshots reproducible without loading personal notes.
fn showcase_workspace() -> Workspace {
    use crate::{Block, Kind, block::Color, code::Code};
    let mut ws = Workspace::sample();
    ws.preferences.name = "Orbit studio".into();
    ws.tabs = vec![1, 0, 2, 4];
    ws.active_tab = Some(1);
    for (page, (icon, title)) in ws.pages.iter_mut().zip([
        ("🪐", "Orbit simulator"),
        ("📐", "Design notes"),
        ("🌘", "Moon phases"),
        ("📓", "Lab notebook"),
        ("📚", "Reading list"),
        ("🔭", "Observations"),
        ("🌎", "Planet data"),
        ("✨", "Launch checklist"),
    ]) {
        page.title = title.into();
        page.icon = icon.into();
    }
    let block = |kind, text: &str| Block {
        kind,
        text: text.into(),
        ..Default::default()
    };
    ws.pages[0].blocks = vec![
        Block {
            callout_icon: Some("💡".into()),
            color: Color::named("Blue background"),
            ..block(
                Kind::Callout,
                "What happens to a moon’s orbital speed when we double its distance from the planet?",
            )
        },
        block(Kind::Subheading, "Circular orbits"),
        block(
            Kind::Text,
            "Use the distance between the two centers for the radius. The farther out the moon travels, the slower it moves.",
        ),
        block(Kind::Equation, r"v = \sqrt{\frac{GM}{r}}"),
        Block {
            code: Some(Code {
                language: "Rust".into(),
                wrap: false,
            }),
            ..block(
                Kind::Code,
                "fn orbital_speed(gm: f64, radius: f64) -> f64 {\n    (gm / radius).sqrt()\n}",
            )
        },
        block(Kind::Heading3, "Next experiment"),
        block(Kind::Todo(true), "Plot the starting orbit"),
        block(
            Kind::Todo(false),
            "Double the radius and compare the two speeds",
        ),
    ].into();
    ws
}

async fn exercise(cx: &mut AsyncApp, window: WindowHandle<Nori>, tests: Sections) -> Result<()> {
    cx.background_executor()
        .timer(Duration::from_millis(420))
        .await;
    if std::env::var("NORI_TEST_SECTION").as_deref() == Ok("residency") {
        let (first, id, first_input, second_input) = window.update(cx, |s, w, cx| {
            s.create(true, w, cx);
            let first = s.active;
            let id = s.id();
            s.page_mut().blocks[0].text = "Keep this offline".into();
            s.rebuild(w, cx);
            s.save(cx);
            let first_input = s.fields[1].downgrade();
            s.scroll.set_offset(point(px(0.), px(-123.)));
            s.create(true, w, cx);
            let second_input = s.fields[1].clone();
            s.create(true, w, cx);
            s.create(true, w, cx);
            (first, id, first_input, second_input)
        })?;
        // GPUI processes focus effects and releases entities at the end of
        // the window update. Observe lifetime from the next transaction.
        cx.background_executor()
            .timer(Duration::from_millis(300))
            .await;
        return window.update(cx, |s, w, cx| -> Result<()> {
            ensure!(
                s.workspace.pages[id].blocks.cold(),
                "fourth page should evict the first"
            );
            ensure!(
                first_input.upgrade().is_none(),
                "evicted text input is still live"
            );
            s.active = first + 1;
            s.activate(w, cx);
            ensure!(second_input == s.fields[1], "warm editor was rebuilt");
            s.active = first;
            s.activate(w, cx);
            ensure!(s.scroll.offset().y == px(-123.));
            ensure!(s.page().blocks[0].text == "Keep this offline");
            s.history_step(false, w, cx);
            ensure!(s.page().blocks[0].text.is_empty());
            s.history_step(true, w, cx);
            ensure!(s.page().blocks[0].text == "Keep this offline");
            let closed = s.tabs[first + 1].id;
            s.close_tab(first + 1, w, cx);
            ensure!(s.workspace.pages[closed].blocks.cold());
            ensure!(s.workspace.pages[s.tabs[first].id].blocks[0].text == "Keep this offline");
            Ok(())
        })?;
    }
    if std::env::var("NORI_TEST_SECTION").as_deref() == Ok("columns") {
        return exercise_columns(cx, window).await;
    }
    if std::env::var("NORI_TEST_SECTION").as_deref() == Ok("edges") {
        return exercise_edges(cx, window).await;
    }
    if std::env::var("NORI_TEST_SECTION").as_deref() == Ok("spaces") {
        return exercise_spaces(cx, window).await;
    }
    if std::env::var("NORI_TEST_SECTION").as_deref() == Ok("upload") {
        let key = window.update(cx, |s, w, cx| {
            s.create(false, w, cx);
            let pic =
                crate::notion::media::paste(&s.file, include_bytes!("../assets/showcase.png"))
                    .unwrap();
            s.page_mut().insert_picture(0, 0..0, pic);
            s.activate(w, cx);
            let key = s.page().blocks[0].key;

            s.watch(cx).uploads.insert(
                key,
                std::sync::Arc::new(std::sync::atomic::AtomicU8::new(75)),
            );
            s.save(cx);
            key
        })?;
        cx.background_executor()
            .timer(Duration::from_millis(900))
            .await;
        let bounds = window.update(cx, |s, _, _| s.pictures.frame.get().unwrap())?;
        let mid = bounds.center();
        let sample = |w: &mut gpui::Window| -> Result<[u8; 4]> {
            let frame = w.render_to_image()?;
            let scale = w.scale_factor();
            Ok(frame
                .get_pixel(
                    (f32::from(bounds.right() - px(55.)) * scale).round() as u32,
                    (f32::from(bounds.top() + px(65.)) * scale).round() as u32,
                )
                .0)
        };
        let before = window.update(cx, |_, w, _| sample(w))??;
        let grip = point(bounds.left() - px(27.), bounds.top() + px(8.));
        pointer(cx, window, grip, grip).await?;
        window.update(cx, |s, _, cx| -> Result<()> {
            ensure!(
                s.popup == Some(crate::Popup::Block(1)),
                "Image grip did not open"
            );
            let actions = s.block_options(1, cx);
            ensure!(
                actions.contains(&"Copy image")
                    && actions.contains(&"Caption")
                    && !actions.contains(&crate::reference::TABLE_COLOR),
                "Image grip actions: {actions:?}"
            );
            Ok(())
        })??;
        cx.background_executor()
            .timer(Duration::from_millis(350))
            .await;
        window.update(cx, |_, w, _| -> Result<()> {
            let after = sample(w)?;
            w.render_to_image()?.save("target/phoenix-image-grip.png")?;
            ensure!(
                after[2] as i16 - after[0] as i16 > before[2] as i16 - before[0] as i16 + 10,
                "Missing blue tint: {before:?} -> {after:?}"
            );
            Ok(())
        })??;
        for k in ["a", "l", "i", "g", "n", "enter"] {
            self::key(cx, window, k).await?;
        }
        ensure!(
            window.update(cx, |s, _, _| s.popup.is_none()
                && s.pictures.alignment_visible())?,
            "Image grip search failed to open alignment"
        );
        self::key(cx, window, "escape").await?;
        cx.background_executor()
            .timer(Duration::from_millis(250))
            .await;
        window.update(cx, |_, w, _| -> Result<()> {
            ensure!(
                sample(w)? == before,
                "Image selection stayed after dismissal"
            );
            Ok(())
        })??;
        pointer(cx, window, mid, mid).await?;
        ensure!(
            window.update(cx, |s, _, _| s.pictures.hover == Some(key))?,
            "Hover did not reveal the toolbar"
        );
        for name in ["upload", "More", "Crop", "Expand", "Caption"] {
            if name == "More" {
                let click = point(bounds.right() - px(18.), bounds.top() + px(18.));
                pointer(cx, window, click, click).await?;
                ensure!(
                    window.update(cx, |s, _, _| s.pictures.menu_visible())?,
                    "More did not open from the image toolbar"
                );
            } else if name != "upload" {
                window.update(cx, |s, w, cx| {
                    s.picture_action(key, name, point(px(690.), px(224.)), w, cx)
                })?;
            }
            cx.background_executor()
                .timer(Duration::from_millis(if name == "upload" {
                    3200
                } else {
                    750
                }))
                .await;
            window.update(cx, |_, w, _| -> Result<()> {
                w.render_to_image()?
                    .save(format!("target/image-{name}.png"))?;
                Ok(())
            })??;
        }
        let handle = point(bounds.right() - px(8.), mid.y);
        pointer(cx, window, handle, handle - point(px(64.), px(0.))).await?;
        window.update(cx, |s, w, cx| {
            assert!(
                s.page().blocks[0]
                    .image_layout
                    .and_then(|l| l.width)
                    .is_some_and(|width| width < f32::from(bounds.size.width) - 50.),
                "Resize grip did not work"
            );
            s.watch(cx).uploads.clear();
            s.picture_action(key, "Right", point(px(0.), px(0.)), w, cx);
            assert!(matches!(
                s.page().blocks[0].image_layout.unwrap().align,
                Some(crate::workspace::Alignment::Right)
            ));
            s.save(cx);
        })?;
        let motion = window.update(cx, |s, w, cx| -> Result<bool> {
            let icon = crate::notion::media::sample_icon(&s.file)?;
            s.page_mut().icon = icon.path;
            s.activate(w, cx);
            cx.notify();
            Ok(!cx.reduce_motion())
        })??;
        let mut states = [false; 2];
        for _ in 0..18 {
            cx.background_executor()
                .timer(Duration::from_millis(90))
                .await;
            window.update(cx, |s, w, _| -> Result<()> {
                let point = s.header.icon.bounds().center();
                let scale = w.scale_factor();
                let frame = w.render_to_image()?;
                let pixel = frame
                    .get_pixel(
                        (f32::from(point.x) * scale).round() as u32,
                        (f32::from(point.y) * scale).round() as u32,
                    )
                    .0;
                states[0] |= pixel[0] > 190 && pixel[2] < 40;
                states[1] |= pixel[2] > 190 && pixel[0] < 40;
                Ok(())
            })??;
            if states == [true, true] {
                break;
            }
        }
        eprintln!("Page icon frames painted {states:?}, motion enabled {motion}");
        ensure!(
            states[0] && states[1] == motion,
            "Wrong page icon playback {states:?}, motion enabled {motion}"
        );
        return Ok(());
    }
    if std::env::var("NORI_TEST_SECTION").as_deref() == Ok("showcase") {
        window.update(cx, |s, w, cx| {
            s.focus.focus(w, cx);
            cx.notify();
        })?;
        cx.background_executor()
            .timer(Duration::from_millis(600))
            .await;
        return window.update(cx, |s, w, _| -> Result<()> {
            ensure!(
                s.page().title == "Orbit simulator",
                "Unexpected preview page"
            );
            w.render_to_image()?.save("target/phoenix-showcase.png")?;
            Ok(())
        })?;
    }
    if tests.settings && std::env::var_os("NORI_TEST_PREVIEW").is_some() {
        window.update(cx, |_, w, _| -> Result<()> {
            w.render_to_image()?.save("target/phoenix-home.png")?;
            Ok(())
        })??;
    }
    if tests.navigation {
        exercise_navigation(cx, window).await?;
        eprintln!("Passed sidebar tabs, renaming, customization and order");
    }
    if tests.sidebar {
        exercise_sidebar(cx, window).await?;
        eprintln!("Passed sidebar divider, dock, preview and settings");
    }
    if tests.gutter {
        exercise_gutter(cx, window).await?;
        eprintln!("Passed block handles and insertion");
    }
    if tests.menus {
        exercise_menus(cx, window).await?;
        eprintln!("Passed block submenus, list and quote styles and code actions");
    }
    if tests.editor {
        exercise_editor(cx, window).await?;
        eprintln!("Passed rich text, editor and page navigation");
    }
    if tests.table {
        exercise_table(cx, window).await?;
        eprintln!("Passed table editing and layout");
    }
    if tests.outliner {
        exercise_outliner(cx, window).await?;
        eprintln!("Passed section menus, limits, sorting, overflow search and navigation");
    }
    if tests.actions {
        exercise_actions(cx, window).await?;
        eprintln!(
            "Passed desktop page actions, hover, keyboard, version history and page destination"
        );
    }
    if tests.block_actions {
        exercise_block_actions(cx, window).await?;
        eprintln!(
            "Passed block colors, search, hover timing, submenu flip, and block link navigation"
        );
    }
    if tests.discussions {
        exercise_discussions(cx, window).await?;
        eprintln!(
            "Passed local discussion anchors, margin cards, minimal popovers and draft actions"
        );
    }
    if tests.surface {
        exercise_surface(cx, window).await?;
        eprintln!("Passed header, picker, page actions, search geometry and compositing");
    }
    if tests.search {
        exercise_search(cx, window).await?;
        eprintln!("Passed search filters, date fields, sort, persistence and new tab");
    }
    if tests.dates {
        exercise_dates(cx, window).await?;
        println!("Passed date mention calendar, ranges, format, time zone, reminders and removal");
    }
    if tests.mentions {
        exercise_mentions(cx, window).await?;
        println!(
            "Passed page, heading, person and date mentions, menu geometry, inline navigation and page creation"
        );
    }
    if tests.inline {
        exercise_inline(cx, window).await?;
        println!("Passed colon and slash emoji menus, inline math, focus and undo");
    }
    if tests.advanced {
        exercise_advanced(cx, window).await?;
        println!("Passed inline and floating contents, breadcrumb and display equation");
    }
    if tests.slash {
        exercise_slash(cx, window).await?;
        eprintln!(
            "Passed slash caret, footer, nested insertion, undo, colors, link cancellation and dismissal"
        );
    }
    if tests.trash {
        exercise_trash(cx, window).await?;
        eprintln!(
            "Passed Trash popup, search handoff, filters, read-only page, restore and permanent deletion"
        );
    }
    if tests.toasts {
        exercise_toasts(cx, window).await?;
        eprintln!(
            "Passed transient notification layout, replacement, hover, close and automatic expiry"
        );
    }
    if tests.media {
        window.update(cx, |s, w, cx| {
            s.create(false, w, cx);
            s.focus_field(1, 0, w, cx);
            let image = gpui::Image::from_bytes(
                gpui::ImageFormat::Png,
                include_bytes!("../assets/phoenix-96.png").to_vec(),
            );
            crate::clipboard::write(cx, gpui::ClipboardItem::new_image(&image));
        })?;
        key(cx, window, "ctrl-v").await?;
        window.update(cx, |s, _, _| {
            assert!(
                s.page().blocks[0].image.is_some(),
                "Paste should insert the picture"
            );
            assert_eq!(s.page().blocks.len(), 2);
        })?;
        exercise_media(cx, window).await?;
        eprintln!(
            "Passed picker geometry, keyboard, category navigation, skin tone, icon color and persistence"
        );
    }
    if tests.formatting {
        exercise_formatting(cx, window).await?;
        eprintln!(
            "Passed selection toolbar, attached menus, reactions, inline equations, suggestion review and undo"
        );
    }
    if tests.find {
        exercise_find(cx, window).await?;
        eprintln!(
            "Passed Find debounce, match navigation, panel geometry, replace toggle and Undo"
        );
    }
    if tests.backlinks {
        exercise_backlinks(cx, window).await?;
        eprintln!(
            "Passed backlink hover, ordering, expansion, dismissal, source navigation and new tabs"
        );
    }
    if tests.tab_strip {
        exercise_tab_strip(cx, window).await?;
        eprintln!(
            "Passed tab fades, close target, pinned tabs, drop marker and overflow scrolling"
        );
    }
    if tests.tasks {
        exercise_tasks(cx, window).await?;
        eprintln!("Passed task hit testing, multi-row toggle, undo, keyboard and lock");
    }
    if tests.quote {
        exercise_quote(cx, window).await?;
        eprintln!(
            "Passed quote sizes, shortcuts, hidden titles, nested bars, mixed frames and zoom"
        );
    }
    if tests.callout_layout {
        exercise_callout_layout(cx, window).await?;
        eprintln!(
            "Passed nested callout layout, display scaling, drag preview, markers and reparenting"
        );
    }
    if tests.callout {
        exercise_callout(cx, window).await?;
        eprintln!(
            "Passed callout creation, layout, nesting, icon menus, color defaults, undo, and saved state"
        );
    }
    if tests.zoom {
        exercise_zoom(cx, window).await?;
        eprintln!("Passed zoom persistence, window sync, input conversion, View menu and reset");
    }
    if tests.hover {
        exercise_hover(cx, window).await?;
        eprintln!(
            "Passed mention and tab previews, URL copy, locked links, dismissal and table link edits"
        );
    }
    if tests.links {
        exercise_links(cx, window).await?;
        eprintln!(
            "Passed link anchor, recents, keyboard, live title, undo, removal and validation"
        );
    }
    if tests.share {
        exercise_share(cx, window).await?;
        eprintln!(
            "Passed Share anchor, tabs, access menu, private draft, focus and keyboard shortcuts"
        );
    }
    if tests.settings {
        exercise_settings(cx, window).await?;
        eprintln!(
            "Passed Settings dialog, theme, search, startup, workspace identity and comment behavior"
        );
    }
    if tests.footer {
        exercise_footer(cx, window).await?;
        eprintln!(
            "Passed workspace switcher, grid menu, Library search, history, view actions, meeting notes and Trash"
        );
    }
    if tests.application {
        exercise_application(cx, window).await?;
        eprintln!("Passed application menu geometry, branches, Edit selection and New Tab");
    }
    if tests.help {
        exercise_help(cx, window).await?;
        eprintln!("Passed Help, nested menu, shortcut dialog, category navigation and search");
    }
    if tests.calendar {
        exercise_calendar(cx, window).await?;
        eprintln!(
            "Passed setup checklist, nested provider dialogs, keyboard, preview and dismissal"
        );
    }
    if tests.inbox {
        exercise_inbox(cx, window).await?;
        eprintln!("Passed Inbox peek, pin, filters, persistence, resize, keyboard and dismissal");
    }
    Ok(())
}

async fn exercise_spaces(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::spaces::Catalog;
    let settle = Duration::from_millis(420);
    let original = window.update(cx, |s, _, cx| {
        cx.set_global(Catalog::load(s.file.clone()).unwrap());
        s.save(cx);
        s.file.clone()
    })?;
    let mut files = vec![];
    for (round, keys) in [
        vec!["down", "down", "down", "enter"],
        vec!["down", "down", "down", "enter"],
        vec!["down", "down", "down", "enter"],
        vec!["up", "enter"],
    ]
    .into_iter()
    .enumerate()
    {
        let button = window.update(cx, |s, _, _| s.footer.workspace.bounds().center())?;
        pointer(cx, window, button, button).await?;
        cx.background_executor().timer(settle).await;
        ensure!(
            window.update(cx, |s, _, _| s.popup == Some(crate::Popup::Workspace))?,
            "workspace menu missing"
        );
        if round == 1 && std::env::var_os("NORI_TEST_PREVIEW").is_some() {
            window.update(cx, |_, w, _| {
                w.render_to_image()?
                    .save("target/phoenix-spaces.png")
                    .map_err(anyhow::Error::from)
            })??;
        }
        for k in keys {
            key(cx, window, k).await?;
        }
        cx.background_executor().timer(settle).await;
        window.update(cx, |s, w, cx| -> Result<()> {
            let c = cx.global::<Catalog>();
            ensure!(
                c.entries.len() == 2,
                "expected two workspaces, got {}",
                c.entries.len()
            );
            match round {
                0 => {
                    ensure!(
                        s.file != original
                            && c.active == 1
                            && s.workspace.pages.len() == 1
                            && s.workspace.notion.is_empty(),
                        "new workspace is not blank"
                    );
                    files.push(s.file.clone());
                    let icon = std::env::current_dir()?.join("assets/phoenix-96.png");
                    s.workspace.preferences.icon = format!("file:{}", icon.display());
                    s.page_mut().title = "Design assets".into();
                    s.page_mut().icon = "icon:star:red".into();
                    let path = std::env::current_dir()?.join("assets/phoenix.png");
                    s.page_mut().blocks[0].image = Some(crate::notion::media::Picture {
                        path: format!("file:{}", path.display()),
                        width: 1024,
                        height: 1024,
                    });
                    s.page_mut().blocks[0].text = "Phoenix · App icon".into();
                    s.rebuild(w, cx);
                    s.save(cx);
                }
                1 => ensure!(
                    s.file == original && c.active == 0 && s.workspace.pages.len() > 1,
                    "original workspace was not restored"
                ),
                2 => ensure!(
                    s.file == files[0]
                        && s.workspace.preferences.icon.ends_with("phoenix-96.png")
                        && s.page().title == "Design assets"
                        && s.page().blocks[0].image.is_some()
                        && s.scroll
                            .bounds_for_item(2)
                            .is_some_and(|b| b.size.height > gpui::px(200.)),
                    "lost notes during switch"
                ),
                _ => ensure!(
                    s.popup == Some(crate::Popup::Settings) && s.settings.page == 2,
                    "add Notion workspace did not open sync"
                ),
            }
            Ok(())
        })??;
    }
    let c = Catalog::load(original.clone())?;
    ensure!(
        c.active == 1 && c.file(c.active) == files[0],
        "last active workspace not persisted"
    );
    cx.update(|cx| drop(cx.remove_global::<crate::persistence::Writer>()));
    std::fs::remove_file(&files[0])?;
    std::fs::remove_dir(files[0].parent().unwrap())?;
    std::fs::remove_dir(original.with_extension("workspaces"))?;
    std::fs::remove_file(original.with_extension("workspaces.json"))?;
    Ok(())
}

async fn exercise_actions(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::{
        Popup,
        page_menu::{Command as C, commands},
        reference::*,
    };
    use gpui::px;
    window.update(cx, |s, w, cx| {
        s.create(false, w, cx);
        s.page_mut().icon = "🚀".into();
        s.save(cx)
    })?;
    cx.background_executor()
        .timer(Duration::from_millis(310))
        .await;
    let icon = window.update(cx, |s, _, _| s.header.icon.bounds())?;
    hover_at(cx, window, icon.center().x.into(), icon.center().y.into()).await?;
    cx.background_executor()
        .timer(Duration::from_millis(175))
        .await;
    ensure!(
        window.update(cx, |_, w, _| !w.painted_quads().iter().any(|q| {
            let b = q.bounds.map(|x| px(x.0 / w.scale_factor()));
            b.contains(&icon.center())
                && (b.size.width - icon.size.width).abs() < px(1.)
                && (b.size.height - icon.size.height).abs() < px(1.)
                && q.background.as_solid().is_some_and(|c| c.a > 0.)
        }))?,
        "unexpected page icon hover fill"
    );
    window.update(cx, |s, w, cx| s.focus_field(0, 0, w, cx))?;
    for k in ["n", "o", "t", "e", "enter", "a"] {
        key(cx, window, k).await?
    }
    cx.background_executor()
        .timer(Duration::from_millis(810))
        .await;
    key(cx, window, "b").await?;
    let more = window.update(cx, |_, w, _| {
        gpui::point(
            w.viewport_size().width - px(24.),
            px(TAB_HEIGHT + TOPBAR_HEIGHT / 2.),
        )
    })?;
    let at = |s: &Nori, cmd: C| {
        let i = commands("", s.page().locked)
            .into_iter()
            .find(|r| r.command == cmd)
            .unwrap()
            .item;
        s.action_scroll.bounds_for_item(i).unwrap().center() + s.action_scroll.offset()
    };
    pointer(cx, window, more, more).await?;
    let (menu, layout) =
        window.update(cx, |s, _, _| (s.action_scroll.bounds(), at(s, C::Layout)))?;
    ensure!(
        (menu.top() - more.y - px(14. + ACTIONS_GAP)).abs() <= px(1.),
        "menu gap {menu:?}"
    );
    hover_at(cx, window, layout.x.into(), layout.y.into()).await?;
    cx.background_executor()
        .timer(Duration::from_millis(58))
        .await;
    ensure!(
        window.update(cx, |s, _, _| s.popup == Some(Popup::Options))?,
        "layout appeared immediately"
    );
    cx.background_executor()
        .timer(Duration::from_millis(320))
        .await;
    let (open, branch) = window.update(cx, |s, _, _| {
        (
            s.popup == Some(Popup::Appearance),
            s.page_actions.branch.bounds(),
        )
    })?;
    ensure!(
        open && (branch.size.width - px(APPEARANCE_WIDTH)).abs() <= px(1.)
            && (menu.left() + px(MENU_PAD) - branch.right()).abs() <= px(1.)
            && (layout.y - branch.center().y).abs() <= px(1.),
        "layout open={open}, parent {menu:?}, origin {layout:?}, submenu {branch:?}"
    );
    let wide = window.update(cx, |s, _, _| {
        s.page_actions.branch.bounds_for_item(5).unwrap().center()
    })?;
    pointer(cx, window, wide, wide).await?;
    ensure!(
        window.update(cx, |s, _, _| s.popup == Some(Popup::Appearance)
            && s.page().wide)?,
        "full width toggle"
    );
    let nested = window.update(cx, |s, _, _| {
        s.page_actions.branch.bounds_for_item(8).unwrap().center()
    })?;
    hover_at(cx, window, nested.x.into(), nested.y.into()).await?;
    cx.background_executor()
        .timer(Duration::from_millis(310))
        .await;
    let minimal = window.update(cx, |s, _, _| {
        s.page_actions
            .leaf_panel
            .bounds_for_item(1)
            .map(|b| b.center())
    })?;
    let Some(minimal) = minimal else {
        anyhow::bail!("inline comments extension missing")
    };
    pointer(cx, window, minimal, minimal).await?;
    ensure!(
        window.update(cx, |s, _, _| s.page().minimal_comments)?,
        "minimal inline comments"
    );
    let leaf = window.update(cx, |s, _, _| s.page_actions.leaf_panel.bounds())?;
    for (closing, parent) in [(leaf, branch), (branch, menu)] {
        key(cx, window, "escape").await?;
        window.update(cx, |_, w, cx| -> Result<()> {
            ensure!(
                painted_popup(w, parent).is_some_and(|(_, a)| a == 1.),
                "dismissing submenu changed its parent"
            );
            if !cx.reduce_motion() {
                let (paint, a) = painted_popup(w, closing)
                    .ok_or_else(|| anyhow::anyhow!("submenu vanished before fade {closing:?}"))?;
                ensure!(
                    a > 0. && a < 1. && (paint.size.width - closing.size.width).abs() < px(1.),
                    "desktop extension scaled or did not fade {paint:?} alpha {a}"
                );
            }
            Ok(())
        })??;
    }
    key(cx, window, "escape").await?;
    pointer(cx, window, more, more).await?;
    for k in ["up", "right"] {
        key(cx, window, k).await?
    }
    ensure!(
        window.update(cx, |s, _, _| s.popup == Some(Popup::More))?,
        "keyboard More"
    );
    for k in ["down", "enter"] {
        key(cx, window, k).await?
    }
    ensure!(
        window.update(cx, |s, _, _| s.popup.is_none()
            && s.page().blocks[0].text == "a")?,
        "undo from More"
    );
    key(cx, window, "ctrl-shift-z").await?;
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[0].text == "ab")?,
        "redo edit"
    );
    pointer(cx, window, more, more).await?;
    for k in ["s", "e", "r", "i", "f", "enter"] {
        key(cx, window, k).await?
    }
    ensure!(
        window.update(cx, |s, _, _| s.page().font == 1 && s.popup.is_none())?,
        "search nested font command"
    );
    pointer(cx, window, more, more).await?;
    let history = window.update(cx, |s, _, _| at(s, C::History))?;
    pointer(cx, window, history, history).await?;
    key(cx, window, "down").await?;
    ensure!(
        window.update(cx, |s, _, _| s.popup == Some(Popup::Versions)
            && s.page_actions.version == 1
            && s.page().blocks[0].text == "ab")?,
        "version preview changed the document"
    );
    let restore = window.update(cx, |s, w, _| {
        gpui::point(
            s.page_actions.versions.bounds().center().x,
            w.viewport_size().height - px(71.),
        )
    })?;
    pointer(cx, window, restore, restore).await?;
    ensure!(
        window.update(cx, |s, _, _| s.popup.is_none()
            && s.page().blocks[0].text == "a"
            && s.page().font == 1
            && s.page().wide)?,
        "version restore"
    );
    key(cx, window, "ctrl-z").await?;
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[0].text == "ab")?,
        "restore must be undoable"
    );
    pointer(cx, window, more, more).await?;
    let mov = window.update(cx, |s, _, _| at(s, C::Move))?;
    pointer(cx, window, mov, mov).await?;
    ensure!(window.update(cx,|s,_,_|matches!(s.popup,Some(Popup::Destination(crate::pages::Destination::Move(i))) if i==s.id()))?,"move page command");
    key(cx, window, "escape").await?;
    Ok(())
}

fn painted_popup(
    w: &gpui::Window,
    bounds: gpui::Bounds<gpui::Pixels>,
) -> Option<(gpui::Bounds<gpui::Pixels>, f32)> {
    use crate::reference::*;
    use gpui::{Hsla, px, rgb};
    let dpi = w.scale_factor();
    w.painted_frame().0.quads.iter().find_map(|q| {
        let b = q.bounds.map(|n| px(n.0 / dpi));
        let color = q.background.as_solid()?;
        let base = Hsla::from(rgb(POPOVER));
        let tolerance = 1. - POPUP_SCALE;
        (color == base.opacity(color.a)
            && (b.size.height - bounds.size.height).abs()
                <= bounds.size.height * tolerance + px(1.)
            && (b.size.width - bounds.size.width).abs() <= bounds.size.width * tolerance + px(1.)
            && (b.left() - bounds.left()).abs() <= bounds.size.width * tolerance + px(1.)
            && (b.top() - bounds.top()).abs() <= bounds.size.height * tolerance + px(1.))
        .then_some((b, color.a))
    })
}

/// Inspect D3D's input primitives, independently of the menu's animation state.
fn check_page_animation(
    w: &gpui::Window,
    bounds: gpui::Bounds<gpui::Pixels>,
    closing: bool,
    moving: bool,
) -> Result<()> {
    use crate::reference::*;
    use gpui::px;
    let (scene, targets) = w.painted_frame();
    let dpi = w.scale_factor();
    let panel = painted_popup(w, bounds);
    let (painted, alpha) =
        panel.ok_or_else(|| anyhow::anyhow!("No page menu paint near {bounds:?}"))?;
    ensure!(
        (painted.right() - bounds.right()).abs() < px(1.)
            && (painted.top() - bounds.top()).abs() < px(1.),
        "Page menu drifted from top right"
    );
    let factor = POPUP_SCALE + (1. - POPUP_SCALE) * alpha;
    ensure!(
        (painted.size.width - bounds.size.width * factor).abs() < px(1.)
            && (painted.size.height - bounds.size.height * factor).abs() < px(1.),
        "wrong dimensions {painted:?} at alpha {alpha} for {bounds:?}"
    );
    ensure!(
        if moving {
            alpha > 0. && alpha < 1.
        } else {
            alpha == 1.
        },
        "unexpected transition alpha {alpha} (closing {closing}, moving {moving})"
    );
    let active = targets.iter().any(|h| {
        (h.bounds.left() - painted.left()).abs() < px(1.)
            && (h.bounds.size.height - painted.size.height).abs() < px(1.)
            && (h.bounds.right() - painted.right()).abs() < px(1.)
    });
    ensure!(
        active != closing,
        "painted geometry and input disagree during transition {painted:?} closing {closing}"
    );
    if moving {
        let scales = scene
            .monochrome_sprites
            .iter()
            .map(|s| s.transformation)
            .chain(scene.subpixel_sprites.iter().map(|s| s.transformation));
        let matching = scales
            .filter(|t| {
                (t.rotation_scale[0][0] - factor).abs() < 0.0001
                    && (t.translation[0] - f32::from(bounds.right()) * dpi * (1. - factor)).abs()
                        < 0.01
            })
            .count();
        ensure!(matching >= 10, "only {matching} glyphs at {factor} scale");
    }
    Ok(())
}

async fn exercise_surface(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::{Popup, reference::*};
    use gpui::px;
    let wait = || Duration::from_millis(275);
    window.update(cx, |s, w, cx| s.create(false, w, cx))?;
    cx.background_executor().timer(wait()).await;
    for n in 0..2 {
        let controls = window.update(cx, |s, _, _| s.header.controls.bounds())?;
        hover_at(
            cx,
            window,
            controls.center().x.into(),
            controls.center().y.into(),
        )
        .await?;
        cx.background_executor().timer(wait()).await;
        let (first, last) = window.update(cx, |s, _, _| {
            (
                s.header.controls.bounds_for_item(0),
                s.header.controls.bounds_for_item(2 - n),
            )
        })?;
        ensure!(last.is_some(), "header missing actions {n} {controls:?}");
        let pos = first.unwrap().center();
        pointer(cx, window, pos, pos).await?;
        cx.background_executor().timer(wait()).await;
        if n == 0 {
            let (popup, icon, inner, picker) = window.update(cx, |s, _, _| {
                (
                    s.popup,
                    s.header.icon.bounds(),
                    s.header.icon.bounds_for_item(0),
                    s.header.picker.bounds(),
                )
            })?;
            ensure!(
                popup == Some(Popup::Icons) && (picker.size.width - px(PAGE_PICK_W)).abs() < px(1.),
                "picker {picker:?}"
            );
            ensure!(
                inner.is_some_and(|b| b.center() == icon.center())
                    && (icon.size.height - px(PAGE_EMOJI)).abs() < px(1.),
                "icon {icon:?} {inner:?}"
            );
            for k in ["r", "o", "c", "k", "e", "t", "enter"] {
                key(cx, window, k).await?;
            }
            let symbol = window.update(cx, |s, _, _| s.page().icon.clone())?;
            ensure!(symbol == "🚀", "emoji query returned {symbol}");
            hover_at(cx, window, icon.center().x.into(), icon.center().y.into()).await?;
            cx.background_executor().timer(wait()).await;
            window.update(cx, |s, w, _| check_page_emoji(s, w))??;
            pointer(cx, window, icon.center(), icon.center()).await?;
            ensure!(
                window.update(cx, |s, _, _| s.popup == Some(Popup::Icons))?,
                "reopening picker"
            );
            key(cx, window, "escape").await?;
        } else {
            ensure!(
                window.update(cx, |s, _, _| !s.page().cover.is_empty())?,
                "adding a cover"
            );
        }
    }
    let trigger = window.update(cx, |s, _, _| s.effects.trigger.bounds().center())?;
    pointer(cx, window, trigger, trigger).await?;
    cx.background_executor().timer(wait()).await;
    let (popup, view, b, blur, preview, filters) = window.update(cx, |s, w, _| {
        (
            s.popup,
            w.viewport_size(),
            s.effects.search.bounds(),
            s.effects.panel.is_some(),
            s.workspace.search_preview,
            s.workspace.search_filters,
        )
    })?;
    let vw = f32::from(view.width);
    let vh = f32::from(view.height);
    let y = TAB_HEIGHT + (vh - TAB_HEIGHT) * 0.09;
    let h = (vh - y - 16.).min(if filters { 700. } else { 652. });
    let width = if preview && vw >= 1006. {
        1006.
    } else {
        600f32.min(vw)
    };
    ensure!(
        popup == Some(Popup::Search) && blur,
        "search blur {blur}, from {trigger:?}"
    );
    ensure!(
        (b.size.width - px(width)).abs() < px(1.)
            && (b.size.height - px(h)).abs() < px(1.)
            && (b.center().x - view.width / 2.).abs() < px(1.)
            && (b.top() - px(y)).abs() < px(1.),
        "search {view:?} {b:?}, expected {width}x{h} top {y}"
    );
    let filter_at = gpui::point(b.right() - px(26.), b.top() + px(24.));
    pointer(cx, window, filter_at, filter_at).await?;
    cx.background_executor().timer(wait()).await;
    let (short, hidden) = window.update(cx, |s, _, _| {
        (s.effects.search.bounds(), !s.workspace.search_filters)
    })?;
    ensure!(
        hidden && (short.size.height - px((vh - y - 16.).min(652.))).abs() < px(1.),
        "filter toggle {short:?}"
    );
    if vw >= 1006. {
        let preview_at = filter_at - gpui::point(px(36.), px(0.));
        pointer(cx, window, preview_at, preview_at).await?;
        cx.background_executor().timer(wait()).await;
        let (compact, hidden) = window.update(cx, |s, _, _| {
            (s.effects.search.bounds(), !s.workspace.search_preview)
        })?;
        ensure!(
            hidden
                && (compact.size.width - px(600.)).abs() < px(1.)
                && (compact.center().x - view.width / 2.).abs() < px(1.),
            "preview toggle {compact:?}"
        );
    }
    key(cx, window, "escape").await?;
    ensure!(
        window.update(cx, |s, _, _| s.effects.panel.is_none())?,
        "retained search texture"
    );
    let pos = gpui::point(view.width - px(24.), px(TAB_HEIGHT + TOPBAR_HEIGHT * 0.5));
    hover_at(cx, window, pos.x.into(), pos.y.into()).await?;
    let tooltip = |w: &gpui::Window| {
        w.painted_quads()
            .iter()
            .filter(|q| q.background.as_solid() == Some(gpui::rgb(TIP_BG).into()))
            .map(|q| q.bounds.map(|n| px(n.0 / w.scale_factor())))
            .find(|b| {
                b.size.width > px(95.)
                    && b.left() > view.width - px(260.)
                    && b.size.height < px(40.)
            })
    };
    cx.background_executor()
        .timer(Duration::from_millis(175))
        .await;
    ensure!(
        window.update(cx, |_, w, _| tooltip(w).is_none())?,
        "premature actions tooltip"
    );
    cx.background_executor()
        .timer(Duration::from_millis(335))
        .await;
    let tip = window.update(cx, |_, w, _| tooltip(w))?;
    ensure!(
        tip.is_some_and(
            |b| (b.top() - pos.y - px(14. + ACTIONS_TIP_GAP)).abs() <= px(1.)
                && b.right() <= view.width
        ),
        "tooltip bounds {tip:?} for {pos:?}"
    );
    pointer(cx, window, pos, pos).await?;
    let (options, start, visible) = window.update(cx, |s, w, _| {
        (
            s.popup == Some(Popup::Options),
            s.action_scroll.bounds(),
            tooltip(w),
        )
    })?;
    ensure!(
        options && visible.is_none(),
        "actions open {options}, lingering tooltip {visible:?}"
    );
    window.update(cx, |_, w, cx| {
        check_page_animation(w, start, false, !cx.reduce_motion())
    })??;
    cx.background_executor().timer(wait()).await;
    let end = window.update(cx, |s, _, _| s.action_scroll.bounds())?;
    ensure!(
        start == end && (end.size.width - px(ACTIONS_WIDTH)).abs() <= px(1.),
        "actions resized {start:?} {end:?}"
    );
    window.update(cx, |_, w, _| check_page_animation(w, end, false, false))??;
    key(cx, window, "escape").await?;
    window.update(cx, |s, w, cx| -> Result<()> {
        ensure!(s.popup.is_none(), "input still active after Escape");
        if !cx.reduce_motion() {
            check_page_animation(w, end, true, true)?;
        }
        Ok(())
    })??;
    cx.background_executor().timer(wait()).await;
    ensure!(
        window.update(cx, |s, w, _| s.popup_layers[0].key().is_none()
            && painted_popup(w, end).is_none())?,
        "popup not released"
    );
    Ok(())
}

async fn hover_at(cx: &mut AsyncApp, window: WindowHandle<Nori>, x: f32, y: f32) -> Result<()> {
    cx.update_window(window.into(), |_, w, cx| {
        w.dispatch_event(
            gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
                position: gpui::point(gpui::px(x), gpui::px(y)),
                ..Default::default()
            }),
            cx,
        )
    })?;
    Ok(())
}

async fn exercise_outliner(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::{Block, Page, Popup, navigation::Section::*, reference::*};
    use gpui::{point, px};
    let settle = Duration::from_millis(230);
    let delay = Duration::from_millis((FLY_OPEN_MS + FADE_MS) as u64 + 90);
    let first = window.update(cx, |s, _, cx| {
        let id = s.workspace.pages.len();
        for i in 0..36 {
            s.workspace.pages.push(Page {
                title: format!("Fixture {i:02}"),
                edited: Some(4_000_000_000 + i),
                blocks: vec![Block::default()].into(),
                ..Default::default()
            });
        }
        let tab = s.workspace.navigation.current_mut();
        tab.sections = vec![Private, Recents, Favorites];
        tab.set_open(Private, true);
        s.panel.customize = false;
        s.popup = None;
        s.list_scroll = gpui::ScrollHandle::new();
        s.save(cx);
        id
    })?;
    cx.background_executor().timer(settle).await;
    let (header, menu) = window.update(cx, |s, _, _| {
        (
            s.list_scroll.bounds_for_item(0).unwrap().center(),
            s.outliner.actions[Private as usize].bounds().center(),
        )
    })?;
    hover_at(cx, window, header.x.into(), header.y.into()).await?;
    cx.background_executor()
        .timer(Duration::from_millis(110))
        .await;
    let action = window.update(cx, |s, _, _| {
        s.outliner.actions[Private as usize].bounds().center()
    })?;
    pointer(cx, window, action, action).await?;
    ensure!(
        window.update(cx, |s, _, _| s.popup == Some(Popup::SectionMenu(Private)))?,
        "private menu {header:?} {menu:?} {action:?}"
    );
    for k in ["down", "down", "right", "enter"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s
            .workspace
            .navigation
            .current()
            .limit(Private)
            == 5
            && s.popup.is_none())?,
        "Show 5 items"
    );
    let button = window.update(cx, |s, _, _| s.outliner.triggers[Private as usize].bounds())?;
    let pos = button.center();
    hover_at(cx, window, pos.x.into(), pos.y.into()).await?;
    ensure!(
        window.update(cx, |s, _, _| s.popup.is_none())?,
        "premature overflow"
    );
    cx.background_executor().timer(delay).await;
    ensure!(
        window.update(cx, |s, _, _| s.popup == Some(Popup::PageList(Private))
            && s.workspace.flyout_ids(Private, "")[0] == first + 30
            && !s.outliner.pinned)?,
        "delayed overflow {button:?}"
    );
    let rect = window.update(cx, |s, w, _| -> Result<_> {
        if std::env::var_os("NORI_TEST_PREVIEW").is_some() {
            w.render_to_image()?.save("target/view-all.png")?;
        }
        Ok(s.outliner.list.bounds())
    })??;
    // Opposite edges can snap in opposite directions at fractional display scales.
    let pixel = window.update(cx, |_, w, _| px(1. / w.scale_factor() + 0.001))?;
    ensure!(
        (rect.left() - button.right() - px(FLY_GAP)).abs() <= pixel
            && (rect.size.height - px(FLY_LIST_H)).abs() <= pixel
            && (rect.size.width - px(FLY_WIDTH)).abs() <= pixel,
        "flyout geometry {rect:?} {button:?}"
    );
    hover_at(
        cx,
        window,
        (button.right() + px(FLY_GAP / 2.)).into(),
        pos.y.into(),
    )
    .await?;
    hover_at(cx, window, rect.center().x.into(), rect.center().y.into()).await?;
    cx.background_executor().timer(delay).await;
    ensure!(
        window.update(cx, |s, _, _| s.popup == Some(Popup::PageList(Private)))?,
        "crossing the gap closed flyout"
    );
    hover_at(cx, window, 810., 115.).await?;
    cx.background_executor().timer(delay).await;
    ensure!(
        window.update(cx, |s, _, _| s.popup.is_none())?,
        "pointer exit failed to dismiss flyout"
    );
    pointer(cx, window, pos, pos).await?;
    cx.background_executor().timer(delay).await;
    ensure!(
        window.update(cx, |s, _, _| s.popup == Some(Popup::PageList(Private))
            && s.outliner.pinned)?,
        "click to pin, state {:?}",
        window.update(cx, |s, w, _| (
            s.popup == Some(Popup::PageList(Private)),
            s.outliner.pinned,
            w.mouse_position(),
            s.outliner.triggers[Private as usize].bounds()
        ))?
    );
    hover_at(cx, window, 810., 115.).await?;
    for k in ["3", "5"] {
        key(cx, window, k).await?;
    }
    cx.background_executor().timer(delay).await;
    ensure!(
        window.update(cx, |s, _, _| s.outliner.query == "35"
            && s.workspace.flyout_ids(Private, &s.outliner.query) == [first + 35])?,
        "filter must include visible sidebar items"
    );
    key(cx, window, "enter").await?;
    ensure!(
        window.update(cx, |s, _, _| s.popup.is_none() && s.id() == first + 35)?,
        "open filtered page"
    );
    hover_at(cx, window, header.x.into(), header.y.into()).await?;
    cx.background_executor()
        .timer(Duration::from_millis(110))
        .await;
    pointer(cx, window, action, action).await?;
    cx.background_executor().timer(settle).await;
    let sort = window.update(cx, |s, _, _| {
        s.outliner.settings.bounds_for_item(0).unwrap().center()
    })?;
    hover_at(cx, window, sort.x.into(), sort.y.into()).await?;
    cx.background_executor().timer(settle).await;
    let manual = window.update(cx, |s, _, _| {
        s.outliner.options.bounds_for_item(0).unwrap().center()
    })?;
    pointer(cx, window, manual, manual).await?;
    ensure!(
        window.update(cx, |s, _, _| s.workspace.navigation.manual_private
            && s.popup.is_none())?,
        "manual sorting via submenu"
    );
    let (from, to, id) = window.update(cx, |s, _, _| {
        (
            s.list_scroll.bounds_for_item(2).unwrap().center(),
            s.list_scroll.bounds_for_item(1).unwrap().origin + point(px(75.), px(2.)),
            s.workspace.section_ids(Private)[1],
        )
    })?;
    pointer(cx, window, from, to).await?;
    ensure!(
        window.update(cx, |s, _, _| s.workspace.section_ids(Private)[0] == id
            && s.workspace.parent_of(id).is_none())?,
        "manual edge drag"
    );
    Ok(())
}

async fn exercise_navigation(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::{
        Popup,
        navigation::{Section, SidebarMenu::*},
        reference::*,
    };
    let settle = Duration::from_millis((SIDE_TAB_MS + 90.) as u64);
    async fn tab(cx: &mut AsyncApp, window: WindowHandle<Nori>, i: usize) -> Result<()> {
        let bounds = window.update(cx, |s, _, _| s.panel.strip.bounds_for_item(i))?;
        let Some(rect) = bounds else {
            anyhow::bail!("No navigation tab {i}")
        };
        pointer(cx, window, rect.center(), rect.center()).await
    }
    let original = window.update(cx, |s, _, _| {
        (s.id(), s.workspace.tabs.clone(), s.workspace.pages.len())
    })?;
    tab(cx, window, 2).await?;
    ensure!(
        window.update(cx, |s, _, _| s.workspace.navigation.active == 2
            && s.workspace.navigation.current().sections
                == [Section::Upcoming, Section::Notes]
            && s.popup.is_none())?,
        "select Meetings"
    );
    cx.background_executor().timer(settle).await;
    tab(cx, window, 2).await?;
    ensure!(
        window.update(cx, |s, _, _| s.popup == Some(Popup::Sidebar(Actions(2))))?,
        "active tab menu"
    );
    for k in ["down", "down", "enter"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.workspace.navigation.hide_tab_names)?,
        "hide labels"
    );
    cx.background_executor().timer(settle).await;
    let icons = window.update(cx, |s, _, _| s.panel.strip.bounds_for_item(2).unwrap())?;
    ensure!(
        (f32::from(icons.size.width) - SIDE_TAB_COMPACT).abs() < 1.,
        "hidden label width {icons:?}"
    );
    tab(cx, window, 2).await?;
    for k in ["down", "down", "enter"] {
        key(cx, window, k).await?;
    }
    cx.background_executor().timer(settle).await;
    tab(cx, window, 0).await?;
    cx.background_executor().timer(settle).await;
    tab(cx, window, 0).await?;
    for k in ["up", "enter"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.panel.customize
            && !s.workspace.navigation.hide_tab_names)?,
        "enter customization"
    );
    cx.background_executor().timer(settle).await;
    tab(cx, window, 3).await?;
    ensure!(
        window.update(cx, |s, _, _| s.popup == Some(Popup::Sidebar(AddTab)))?,
        "add tab picker"
    );
    for k in ["b", "l", "enter"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.popup == Some(Popup::Sidebar(Rename(3))))?,
        "rename new tab"
    );
    let button = window.update(cx, |s, _, _| {
        let offset = gpui::px(SIDE_NAME_PAD + SIDE_NAME_H / 2.);
        s.menu_anchor + gpui::point(offset, offset)
    })?;
    pointer(cx, window, button, button).await?;
    ensure!(
        window.update(cx, |s, _, _| s.popup == Some(Popup::Sidebar(PickIcon(3))))?,
        "open tab icon picker"
    );
    for k in ["s", "t", "a", "r", "enter"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.popup == Some(Popup::Sidebar(Rename(3)))
            && s.workspace.navigation.current().icon_name() == "star")?,
        "ranked icon selection"
    );
    for k in ["w", "o", "r", "k", "enter"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.workspace.navigation.current().name
            == "work")?,
        "rename input"
    );
    let add = window.update(cx, |s, _, _| {
        s.list_scroll.bounds_for_item(0).unwrap().center()
    })?;
    pointer(cx, window, add, add).await?;
    ensure!(
        window.update(cx, |s, _, _| s.popup == Some(Popup::Sidebar(AddSection)))?,
        "open section picker"
    );
    for k in ["p", "r", "i", "enter"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.workspace.navigation.current().sections
            == [Section::Private])?,
        "add Private"
    );
    cx.background_executor().timer(settle).await;
    let (from, to) = window.update(cx, |s, _, _| {
        (
            s.panel.strip.bounds_for_item(3).unwrap().center(),
            s.panel.strip.bounds_for_item(1).unwrap().center(),
        )
    })?;
    pointer(cx, window, from, to).await?;
    ensure!(
        window.update(cx, |s, _, _| s.workspace.navigation.active == 1
            && s.workspace.navigation.current().name == "work")?,
        "reorder sidebar tab"
    );
    key(cx, window, "escape").await?;
    cx.background_executor().timer(settle).await;
    tab(cx, window, 1).await?;
    for k in ["down", "enter"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.popup == Some(Popup::Sidebar(Delete(1)))
            && s.workspace.navigation.tabs.len() == 4)?,
        "delete confirmation"
    );
    key(cx, window, "escape").await?;
    ensure!(
        window.update(cx, |s, _, _| s.workspace.navigation.tabs.len() == 4)?,
        "cancel deletion"
    );
    tab(cx, window, 1).await?;
    for k in ["down", "enter", "enter"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.workspace.navigation.tabs.len() == 3
            && s.workspace.pages.len() == original.2
            && s.id() == original.0
            && (original.1.is_empty() || s.workspace.tabs == original.1))?,
        "sidebar deletion affected document tabs or pages"
    );
    cx.background_executor().timer(settle).await;
    tab(cx, window, 0).await?;
    cx.background_executor().timer(settle).await;
    tab(cx, window, 0).await?;
    for k in ["enter", "m", "a", "i", "n", "enter"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.workspace.navigation.current().name
            == "main"
            && s.popup.is_none())?,
        "return to home and rename"
    );
    Ok(())
}

async fn exercise_sidebar(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::reference::*;
    use gpui::{point, px};
    let pos = |x: f32, y: f32| point(px(x), px(y));
    let settle = Duration::from_millis((SIDE_MOTION_MS + 100.) as u64);
    let edge = pos(SIDE_MIN, 210.);
    pointer(cx, window, edge, pos(340., 210.)).await?;
    ensure!(
        window.update(cx, |s, _, _| s.panel.width == 340.
            && s.panel.expanded
            && s.panel.reserved == 340.)?,
        "resize sidebar"
    );
    key(cx, window, "left").await?;
    ensure!(
        window.update(cx, |s, _, _| s.panel.width == 330.)?,
        "resize 10 px by keyboard"
    );
    key(cx, window, "enter").await?;
    cx.background_executor().timer(settle).await;
    ensure!(
        window.update(cx, |s, _, _| !s.panel.expanded
            && s.panel.reserved == 0.
            && !s.panel.preview)?,
        "collapse sidebar by keyboard"
    );
    let left = window.update(cx, |s, _, _| s.scroll.bounds().left())?;
    hover_at(cx, window, 470., 220.).await?;
    hover_at(cx, window, 7., 220.).await?;
    hover_at(cx, window, 6., 220.).await?;
    ensure!(
        window.update(cx, |s, _, _| !s.panel.preview)?,
        "instant edge activation"
    );
    cx.background_executor()
        .timer(settle + Duration::from_millis(PEEK_DELAY as u64))
        .await;
    ensure!(
        window.update(cx, |s, _, _| s.panel.preview
            && !s.panel.expanded
            && s.scroll.bounds().left() == left)?,
        "edge preview without reflow"
    );
    let top = window.update(cx, |s, _, _| s.list_scroll.bounds().top())?;
    let expected = TOPBAR_HEIGHT
        + PEEK_GAP
        + PEEK_SEARCH_TOP
        + SIDE_TAB_HEIGHT
        + SIDE_SEARCH_Y
        + SIDE_TAB_HEIGHT
        + 2. * SIDE_TAB_Y;
    ensure!(
        (top - px(expected)).abs() < px(2.),
        "flyout search and header geometry {top:?}, expected {expected}"
    );
    hover_at(cx, window, 530., 220.).await?;
    cx.background_executor().timer(settle).await;
    ensure!(
        window.update(cx, |s, _, _| !s.panel.preview)?,
        "preview on leave"
    );
    if std::env::var_os("NORI_TEST_PREVIEW").is_some() {
        window.update(cx, |_, w, _| -> Result<()> {
            w.render_to_image()?.save("target/collapsed.png")?;
            Ok(())
        })??;
    }
    hover_at(cx, window, WINDOWS_APP_SLOT + 15., TAB_HEIGHT / 2.).await?;
    cx.background_executor().timer(settle).await;
    ensure!(
        window.update(cx, |s, _, _| s.panel.preview)?,
        "open on toolbar hover"
    );
    let handle = pos(330., 240.);
    pointer(cx, window, handle, handle).await?;
    cx.background_executor().timer(settle).await;
    ensure!(
        window.update(cx, |s, _, _| s.panel.expanded
            && !s.panel.preview
            && s.panel.reserved == 330.)?,
        "pin preview with separator"
    );
    key(cx, window, "ctrl-\\").await?;
    cx.background_executor().timer(settle).await;
    ensure!(
        window.update(cx, |s, _, _| !s.panel.expanded
            && !s.panel.preview
            && !s.workspace.sidebar_expanded)?,
        "persist collapse"
    );
    key(cx, window, "ctrl-\\").await?;
    cx.background_executor().timer(settle).await;
    ensure!(
        window.update(cx, |s, _, _| s.panel.expanded && s.panel.reserved == 330.)?,
        "pin shortcut"
    );
    pointer(cx, window, handle, pos(65., 240.)).await?;
    let after = window.update(cx, |s, _, _| {
        (s.panel.width, s.panel.expanded, s.workspace.sidebar_width)
    })?;
    ensure!(
        after == (SIDE_MIN, true, Some(SIDE_MIN)),
        "sidebar minimum {after:?}"
    );
    key(cx, window, "escape").await?;
    // Use the selected row's painted bounds so the test also works after
    // reordering sidebar sections or changing the number of visible rows.
    window.update(cx, |s, w, cx| {
        s.create(false, w, cx);
        s.page_mut().title =
            "A very long page name that cannot fit in the minimum sidebar width".into();
        s.list_scroll.set_offset(pos(0., 0.));
        s.rebuild(w, cx);
        s.save(cx);
    })?;
    cx.background_executor().timer(settle).await;
    let row = window.update(cx, |s, w, _| -> Result<_> {
        let list = s.list_scroll.bounds();
        let selected = w.painted_quads().iter().find_map(|q| {
            let b = q.bounds.map(|x| px(x.0 / w.scale_factor()));
            (list.contains(&b.center())
                && b.size.width > px(SIDE_MIN / 2.)
                && (b.size.height - px(TREE_HEIGHT)).abs() <= px(1.)
                && q.background.as_solid() == Some(crate::theme::rgba(SIDE_INTERACTIVE).into()))
            .then_some(b)
        });
        ensure!(
            selected.is_some_and(|b| b.right() <= list.right() && b.left() >= list.left()),
            "long selected row {selected:?} outside {list:?}"
        );
        Ok(selected.unwrap())
    })??;
    let menu = point(
        row.right() - px(SIDE_ROW_PAD + TREE_ACTION_SIZE / 2.),
        row.center().y,
    );
    let add = point(menu.x - px(TREE_ACTION_SIZE + TREE_ACTION_GAP), menu.y);
    hover_at(cx, window, row.center().x.into(), row.center().y.into()).await?;
    cx.background_executor().timer(settle).await;
    let tips = |w: &gpui::Window| {
        // The renderer may split a rounded background into several clipped
        // quads with the same bounds. Count distinct tooltip rectangles.
        let mut rects = w
            .painted_quads()
            .iter()
            .filter_map(|q| {
                let b = q.bounds.map(|x| px(x.0 / w.scale_factor()));
                (q.background.as_solid() == Some(gpui::rgb(TIP_BG).into())
                    && b.size.width > px(60.)
                    && (b.size.height - px(TIP_FONT * TIP_LINE + 2. * TIP_Y)).abs() < px(1.5)
                    && b.left() < px(SIDE_MIN))
                .then_some(b)
            })
            .collect::<Vec<_>>();
        rects.dedup();
        rects
    };
    for target in [add, menu] {
        hover_at(cx, window, target.x.into(), target.y.into()).await?;
        cx.background_executor()
            .timer(Duration::from_millis(TIP_DELAY as u64 + 180))
            .await;
        let shown = window.update(cx, |_, w, _| tips(w))?;
        ensure!(
            shown.len() == 1
                && (shown[0].center().x - target.x).abs() < px(1.5)
                && (shown[0].top() - target.y - px(TREE_ACTION_SIZE / 2. + TIP_GAP)).abs()
                    < px(1.5),
            "sidebar action tooltip {shown:?} at {target:?}"
        );
    }
    pointer(cx, window, menu, menu).await?;
    window.update(cx, |s, w, _| -> Result<()> {
        ensure!(
            matches!(s.popup,Some(crate::Popup::Row(id,_)) if id==s.id()) && tips(w).is_empty(),
            "sidebar menu or stale tip {:?}",
            tips(w)
        );
        Ok(())
    })??;
    key(cx, window, "escape").await?;
    Ok(())
}

async fn exercise_menus(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::{Block, Kind, Popup, list::BlockStyle, reference::*};
    window.update(cx, |s, w, cx| {
        s.create(false, w, cx);
        let page = s.page_mut();
        page.title = "Block menus".into();
        page.blocks = [
            Kind::Numbered,
            Kind::Bullet,
            Kind::Quote,
            Kind::Code,
            Kind::Text,
        ]
        .into_iter()
        .map(|kind| Block {
            kind,
            text: "Sample".into(),
            code: (kind == Kind::Code).then(Default::default),
            ..Default::default()
        })
        .collect();
        s.rebuild(w, cx);
        s.focus_field(1, 0, w, cx);
        s.save(cx);
    })?;
    cx.background_executor()
        .timer(Duration::from_millis(180))
        .await;
    for (field, menu, style, steps) in [
        (1, LIST_FORMAT, BlockStyle::Roman, 3),
        (2, LIST_FORMAT, BlockStyle::Circle, 2),
        (3, QUOTE_SIZE, BlockStyle::Large, 1),
    ] {
        window.update(cx, |s, w, cx| s.focus_field(field, 0, w, cx))?;
        for k in ["ctrl-/", "down", "down", "enter"] {
            key(cx, window, k).await?;
        }
        ensure!(
            window.update(cx, |s, _, _| s.popup == Some(Popup::BlockSub(field, menu)))?,
            "{menu} did not expand on {field}"
        );
        for _ in 0..steps {
            key(cx, window, "down").await?;
        }
        key(cx, window, "enter").await?;
        let actual = window.update(cx, |s, _, _| s.page().blocks[field - 1].style)?;
        ensure!(actual == style, "{menu} expected {style:?}, got {actual:?}");
    }
    key(cx, window, "ctrl-z").await?;
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[2].style.is_default())?,
        "quote style undo"
    );
    key(cx, window, "ctrl-shift-z").await?;
    let wrap = window.update(cx, |s, w, cx| {
        s.focus_field(4, 0, w, cx);
        s.page().blocks[3].code.as_ref().unwrap().wrap
    })?;
    for k in ["ctrl-/", "w", "r", "a", "p", "enter"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[3].code.as_ref().unwrap().wrap
            != wrap)?,
        "Wrap code from block menu"
    );
    for k in [
        "ctrl-/", "l", "a", "n", "g", "enter", "r", "u", "s", "t", "enter",
    ] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[3]
            .code
            .as_ref()
            .unwrap()
            .language
            == "Rust")?,
        "Language from block menu"
    );
    window.update(cx, |s, w, cx| s.focus_field(5, 0, w, cx))?;
    for k in ["ctrl-/", "enter", "escape"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.popup == Some(Popup::Block(5)))?,
        "Escape returns to block menu"
    );
    for k in ["enter", "down", "enter"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[4].kind == Kind::Heading
            && s.page().blocks[4].text == "Sample")?,
        "Turn into via submenu"
    );
    window.update(cx, |s, w, cx| s.focus_field(2, 0, w, cx))?;
    key(cx, window, "ctrl-/").await?;
    cx.background_executor()
        .timer(Duration::from_millis(220))
        .await;
    let row = window.update(cx, |s, _, cx| {
        s.block_item_bounds(2, LIST_FORMAT, cx).center()
    })?;
    cx.update_window(window.into(), |_, w, cx| {
        w.dispatch_event(
            gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
                position: row,
                ..Default::default()
            }),
            cx,
        )
    })?;
    cx.background_executor()
        .timer(Duration::from_millis(260))
        .await;
    let square = window.update(cx, |s, _, _| -> Result<_> {
        ensure!(
            s.popup == Some(Popup::BlockSub(2, LIST_FORMAT)),
            "hover List format at {row:?}"
        );
        let child = s.action_scroll.bounds();
        ensure!(
            (child.size.width - gpui::px(BLOCK_EXTENSION_WIDTH)).abs() <= gpui::px(1.)
                && (child.center().y - row.y).abs() <= gpui::px(1.),
            "submenu center and size {child:?} at {row:?}"
        );
        let rect = s.action_scroll.bounds_for_item(4).unwrap();
        ensure!(
            !s.results_scroll.bounds().contains(&rect.center()),
            "submenu overlaps parent"
        );
        Ok(rect.center())
    })??;
    pointer(cx, window, square, square).await?;
    ensure!(
        window.update(cx, |s, _, _| s.popup.is_none()
            && s.page().blocks[1].style == BlockStyle::Square)?,
        "click Square"
    );
    key(cx, window, "ctrl-z").await?;
    Ok(())
}

async fn exercise_editor(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    key(cx, window, "ctrl-n").await?;
    for k in ["t", "e", "s", "t", "enter", "a", "b", "c", "ctrl-a"] {
        key(cx, window, k).await?
    }
    cx.background_executor()
        .timer(Duration::from_millis(360))
        .await;
    window.update(cx, |s, w, cx| -> Result<()> {
        ensure!(s.page().title == "test", "title was {:?}", s.page().title);
        ensure!(
            s.page().blocks[0].text == "abc",
            "text was {:?}",
            s.page().blocks[0].text
        );
        ensure!(s.focused_field(w, cx) == Some(1), "body not focused");
        ensure!(
            s.editor_state.bar.visible && s.editor_state.bar.anchor.is_some(),
            "selection bar missing"
        );
        Ok(())
    })??;
    let pos = window.update(cx, |s, _, _| s.editor_state.bar.bold.bounds().center())?;
    pointer(cx, window, pos, pos).await?;
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[0]
            .marks
            .active(0..3, Format::Bold))?,
        "toolbar click did not apply bold"
    );
    pointer(cx, window, pos, pos).await?;
    ensure!(
        window.update(cx, |s, _, _| !s.page().blocks[0]
            .marks
            .active(0..3, Format::Bold))?,
        "toolbar click did not clear bold"
    );
    for k in ["ctrl-b", "ctrl-i", "ctrl-u", "ctrl-shift-x", "ctrl-e"] {
        key(cx, window, k).await?
    }
    window.update(cx, |s, _, _| -> Result<()> {
        let marks = &s.page().blocks[0].marks;
        for f in [
            Format::Bold,
            Format::Italic,
            Format::Underline,
            Format::Strike,
            Format::Code,
        ] {
            ensure!(marks.active(0..3, f), "{f:?} missing: {marks:?}");
        }
        Ok(())
    })??;
    key(cx, window, "ctrl-z").await?;
    ensure!(
        window.update(cx, |s, _, _| !s.page().blocks[0]
            .marks
            .active(0..3, Format::Code))?,
        "undo"
    );
    key(cx, window, "ctrl-shift-z").await?;
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[0]
            .marks
            .active(0..3, Format::Code))?,
        "redo"
    );
    key(cx, window, "ctrl-k").await?;
    ensure!(
        window.update(cx, |s, _, _| s.editor_state.link_field == Some(1))?,
        "link"
    );
    key(cx, window, "escape").await?;
    key(cx, window, "ctrl-d").await?;
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks.len() == 2
            && s.page().blocks[0].key != s.page().blocks[1].key
            && s.page().blocks[0]
                == crate::Block {
                    key: s.page().blocks[0].key,
                    ..s.page().blocks[1].clone()
                })?,
        "block duplicate"
    );
    for k in ["ctrl-alt-f", "ctrl-a", "a", "b", "c", "tab", "x"] {
        key(cx, window, k).await?
    }
    window.update(cx, |s, w, cx| -> Result<()> {
        ensure!(
            s.editor_state.find.hits.len() == 2,
            "expected two matches, got {:?}",
            s.editor_state.find.hits
        );
        ensure!(
            s.replace_query.read(cx).content.as_ref() == "x",
            "replace field"
        );
        s.replace_matches(true, w, cx);
        ensure!(
            s.page()
                .blocks
                .iter()
                .all(|b| b.text == "x" && b.marks.active(0..1, Format::Bold)),
            "replace all"
        );
        Ok(())
    })??;
    key(cx, window, "escape").await?;
    key(cx, window, "ctrl-z").await?;
    ensure!(
        window.update(cx, |s, _, _| s
            .page()
            .blocks
            .iter()
            .all(|b| b.text == "abc" && b.marks.active(0..3, Format::Bold)))?,
        "undo replace all"
    );
    window.update(cx, |s, w, cx| s.focus_field(1, 0, w, cx))?;
    for k in ["ctrl-a", "ctrl-a", "ctrl-b"] {
        key(cx, window, k).await?
    }
    window.update(cx, |s, _, _| -> Result<()> {
        ensure!(
            s.editor_state.multi.is_some(),
            "second Ctrl+A should select body"
        );
        ensure!(
            s.page()
                .blocks
                .iter()
                .all(|b| !b.marks.active(0..3, Format::Bold)),
            "bulk change"
        );
        Ok(())
    })??;
    key(cx, window, "x").await?;
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks.len() == 1
            && s.page().blocks[0].text == "x")?,
        "cross-block replacement"
    );
    key(cx, window, "ctrl-z").await?;
    key(cx, window, "ctrl-z").await?;
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks.len() == 2
            && s.page()
                .blocks
                .iter()
                .all(|b| b.marks.active(0..3, Format::Bold)))?,
        "undo across blocks"
    );
    window.update(cx, |s, w, cx| s.focus_field(1, 1, w, cx))?;
    key(cx, window, "shift-down").await?;
    ensure!(
        window.update(cx, |s, _, _| s.editor_state.multi.is_some())?,
        "keyboard expansion"
    );
    key(cx, window, "backspace").await?;
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks.len() == 1
            && s.page().blocks[0].text == "a")?,
        "backspace across blocks"
    );
    key(cx, window, "ctrl-z").await?;
    let (start, end) = window.update(cx, |s, _, cx| {
        let a = s.fields[1].read(cx).text_bounds().unwrap();
        let b = s.fields[2].read(cx).text_bounds().unwrap();
        (
            gpui::point(a.left() + gpui::px(1.), a.center().y),
            gpui::point(b.left() + gpui::px(60.), b.center().y),
        )
    })?;
    pointer(cx, window, start, end).await?;
    ensure!(
        window.update(cx, |s, _, _| s.editor_state.multi.map(|m| m.ordered()))?
            == Some(((1, 0), (2, 3))),
        "cross-block drag"
    );
    key(cx, window, "escape").await?;
    window.update(cx, |s, w, cx| s.apply_block_action(1, "Toggle list", w, cx))?;
    key(cx, window, "down").await?;
    key(cx, window, "tab").await?;
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[1].level == 1)?,
        "tab did not indent"
    );
    key(cx, window, "ctrl-alt-t").await?;
    ensure!(
        window.update(cx, |s, w, cx| s.page().hidden(1)
            && s.focused_field(w, cx) == Some(1))?,
        "collapse must move focus out of the hidden child"
    );
    key(cx, window, "ctrl-enter").await?;
    ensure!(
        window.update(cx, |s, _, _| !s.page().hidden(1))?,
        "toggle did not expand"
    );
    key(cx, window, "down").await?;
    key(cx, window, "shift-tab").await?;
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[1].level == 0)?,
        "outdent"
    );
    let (grip, prompt) = window.update(cx, |s, _, cx| {
        let parent = s.fields[1].read(cx).text_bounds().unwrap();
        let child = s.fields[2].read(cx).text_bounds().unwrap();
        (
            gpui::point(child.left() - gpui::px(27.), child.center().y),
            gpui::point(
                parent.left() + gpui::px(50.),
                parent.center().y + gpui::px(36.),
            ),
        )
    })?;
    pointer(cx, window, grip, prompt).await?;
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[1].level == 1)?,
        "dropping into empty toggle"
    );
    key(cx, window, "ctrl-z").await?;
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[1].level == 0)?,
        "undo drop"
    );
    pointer(cx, window, prompt, prompt).await?;
    ensure!(
        window.update(cx, |s, w, cx| s.page().blocks.len() == 3
            && s.page().blocks[1].level == 1
            && s.focused_field(w, cx) == Some(2))?,
        "prompt click"
    );
    for k in ["*", "*", "r", "s", "*", "*"] {
        key(cx, window, k).await?
    }
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[1].text == "rs"
            && s.page().blocks[1].marks.active(0..2, Format::Bold))?,
        "markdown shortcut"
    );
    for k in [
        "enter", "/", "h", "4", "enter", "x", "enter", "/", "d", "e", "t", "a", "i", "l", "s",
        "enter",
    ] {
        key(cx, window, k).await?
    }
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[2].kind
            == super::Kind::Heading4
            && s.page().blocks[3].kind == super::Kind::Toggle(true))?,
        "slash menu keyword and heading"
    );
    for k in ["t", "enter", "-", "-", "-"] {
        key(cx, window, k).await?
    }
    ensure!(
        window.update(cx, |s, w, cx| s.page().blocks[4].kind
            == super::Kind::Divider
            && s.focused_field(w, cx) == Some(6))?,
        "divider must continue in a new field"
    );
    let parent = window.update(cx, |s, _, _| s.id())?;
    for k in ["/", "p", "a", "g", "e", "enter", "c", "h", "i", "l", "d"] {
        key(cx, window, k).await?
    }
    let child = window.update(cx, |s, _, _| s.id())?;
    ensure!(
        window.update(cx, |s, _, _| s.page().title == "child"
            && s.workspace.parent_of(child) == Some(parent))?,
        "page command"
    );
    key(cx, window, "ctrl-shift-u").await?;
    ensure!(
        window.update(cx, |s, _, _| s.id() == parent)?,
        "parent shortcut"
    );
    let recent = window.update(cx, |s, _, _| {
        let index = s
            .workspace
            .recent
            .iter()
            .position(|&id| id == child)
            .unwrap();
        let bounds = s.list_scroll.bounds_for_item(1 + index).unwrap();
        gpui::point(
            bounds.left() + gpui::px(18.),
            bounds.center().y + s.list_scroll.offset().y,
        )
    })?;
    pointer(cx, window, recent, recent).await?;
    ensure!(
        window.update(cx, |s, _, _| s
            .page_ui
            .expanded
            .contains(&(0, child, child))
            && s.id() == parent)?,
        "recent row chevron {recent:?}"
    );
    pointer(cx, window, recent, recent).await?;
    let ellipsis = window.update(cx, |s, _, _| {
        let index = s
            .workspace
            .recent
            .iter()
            .position(|&id| id == child)
            .unwrap();
        let bounds = s.list_scroll.bounds_for_item(1 + index).unwrap();
        gpui::point(
            bounds.right() - gpui::px(18.),
            bounds.center().y + s.list_scroll.offset().y,
        )
    })?;
    pointer(cx, window, ellipsis, ellipsis).await?;
    ensure!(
        window.update(cx, |s, _, _| s.popup
            == Some(super::Popup::Row(child, true))
            && s.id() == parent)?,
        "sidebar menu changed current page"
    );
    for k in [
        "down", "down", "down", "down", "enter", "r", "o", "o", "m", "enter",
    ] {
        key(cx, window, k).await?
    }
    ensure!(
        window.update(cx, |s, _, _| s.workspace.pages[child].title == "room"
            && s.id() == parent)?,
        "rename through sidebar"
    );
    window.update(cx, |s, w, cx| s.focus_field(7, usize::MAX, w, cx))?;
    for k in [
        "enter", "/", "l", "t", "p", "enter", "r", "o", "o", "m", "enter",
    ] {
        key(cx, window, k).await?
    }
    ensure!(
        window.update(cx, |s, _, _| s
            .page()
            .blocks
            .iter()
            .any(|b| b.kind == super::Kind::PageLink && b.target == Some(child)))?,
        "link to page"
    );
    window.update(cx, |s, w, cx| s.open(child, false, w, cx))?;
    key(cx, window, "ctrl-shift-r").await?;
    for k in ["r", "e", "d", "enter"] {
        key(cx, window, k).await?
    }
    ensure!(
        window.update(cx, |s, _, _| s.page().title == "red")?,
        "rename shortcut"
    );
    let crumb = window.update(cx, |s, _, _| {
        gpui::point(gpui::px(s.panel.width + 38.), gpui::px(58.))
    })?;
    pointer(cx, window, crumb, crumb).await?;
    ensure!(
        window.update(cx, |s, _, _| s.id() == parent)?,
        "breadcrumb click"
    );
    window.update(cx, |s, w, cx| s.open(child, false, w, cx))?;
    window.update(cx, |s, w, cx| s.focus_field(1, 0, w, cx))?;
    for k in [
        "/", "c", "o", "d", "e", "enter", "tab", "f", "n", "enter", "x",
    ] {
        key(cx, window, k).await?
    }
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[0].kind == super::Kind::Code
            && s.page().blocks[0].text == "  fn\n  x"
            && s.page().blocks.len() == 1)?,
        "code indentation and newline"
    );
    window.update(cx, |s, w, cx| {
        s.open_page_input(super::Popup::Language(0), w, cx)
    })?;
    for k in ["r", "u", "s", "t", "enter"] {
        key(cx, window, k).await?
    }
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[0]
            .code
            .as_ref()
            .is_some_and(|c| c.language == "Rust"))?,
        "language picker"
    );
    let original = window.update(cx, |s, _, _| s.page().blocks[0].code.clone().unwrap())?;
    window.update(cx, |s, w, cx| s.set_code_option(0, None, w, cx))?;
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[0]
            .code
            .as_ref()
            .is_some_and(|c| c.wrap != original.wrap))?,
        "wrap changed from {}",
        original.wrap
    );
    key(cx, window, "ctrl-z").await?;
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[0].code.as_ref()
            == Some(&original))?,
        "wrap undo must restore the inherited setting and language"
    );
    key(cx, window, "ctrl-shift-1").await?;
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[0].kind
            == super::Kind::Heading)?,
        "block conversion"
    );
    key(cx, window, "ctrl-shift-8").await?;
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[0].kind == super::Kind::Code)?,
        "code conversion"
    );
    key(cx, window, "ctrl-alt-shift-f").await?;
    ensure!(
        window.update(cx, |s, _, _| s.page().favorite)?,
        "favorite shortcut"
    );
    for k in ["ctrl-shift-p", "t", "e", "s", "t", "enter"] {
        key(cx, window, k).await?
    }
    ensure!(
        window.update(cx, |s, _, _| s.id() == child
            && s.page().blocks[0].kind == super::Kind::Text
            && s.workspace.pages[parent].blocks.last().unwrap().kind
                == super::Kind::Code)?,
        "move to page"
    );
    key(cx, window, "ctrl-alt-p").await?;
    ensure!(
        window.update(cx, |s, _, _| s.presentation == Some(0))?,
        "presentation shortcut"
    );
    key(cx, window, "escape").await?;
    // Build a deep path and select the second hidden ancestor.
    let grandchild = window.update(cx, |s, w, cx| {
        s.new_child(child, None, w, cx);
        s.id()
    })?;
    for k in ["l", "e", "a", "f"] {
        key(cx, window, k).await?;
    }
    window.update(cx, |s, w, cx| s.new_child(grandchild, None, w, cx))?;
    key(cx, window, "a").await?;
    window.update(cx, |s, w, cx| {
        let id = s.id();
        s.new_child(id, None, w, cx)
    })?;
    key(cx, window, "b").await?;
    window.update(cx, |s, w, cx| {
        s.menu_anchor = gpui::point(gpui::px(350.), gpui::px(80.));
        s.show(super::Popup::Ancestors, w, cx)
    })?;
    key(cx, window, "down").await?;
    key(cx, window, "enter").await?;
    ensure!(
        window.update(cx, |s, _, _| s.id() == grandchild)?,
        "overflow navigation"
    );
    window.update(cx, |s, w, cx| s.row_action(grandchild, "moveTo", w, cx))?;
    for k in ["t", "e", "s", "t", "enter"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.id() == grandchild
            && s.workspace.parent_of(grandchild) == Some(parent)
            && s.workspace.subtree(grandchild).len() == 3)?,
        "move page with descendants"
    );
    Ok(())
}

async fn exercise_table(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::{reference::*, table::Coord};
    for k in [
        "ctrl-n", "g", "r", "i", "d", "enter", "/", "t", "a", "b", "l", "e", "enter",
    ] {
        key(cx, window, k).await?
    }
    let first = Coord::default();
    ensure!(
        window.update(cx, |s, w, cx| s.focused_cell(w, cx) == Some(first)
            && s.table(0).rows.len() == 3
            && s.table(0).widths == [120.; 3])?,
        "slash table and focus"
    );
    for k in [
        "a",
        "b",
        "ctrl-a",
        "ctrl-b",
        "tab",
        "c",
        "tab",
        "d",
        "tab",
        "e",
        "enter",
        "f",
        "shift-enter",
        "g",
    ] {
        key(cx, window, k).await?
    }
    window.update(cx, |s, w, cx| -> Result<()> {
        let t = s.table(0);
        ensure!(
            t.rows.len() == 4
                && t.rows[0][0].text == "ab"
                && t.rows[0][0].marks.active(0..2, Format::Bold),
            "table formatting {:?}",
            t.tsv(t.all(0))
        );
        ensure!(
            t.rows[0][1].text == "c"
                && t.rows[0][2].text == "d"
                && t.rows[1][0].text == "e"
                && t.rows[2][0].text == "f"
                && t.rows[3][0].text == "g",
            "nav {:?}",
            t.tsv(t.all(0))
        );
        ensure!(
            s.focused_cell(w, cx) == Some(Coord { row: 3, ..first }),
            "row addition"
        );
        Ok(())
    })??;
    for k in ["ctrl-z", "ctrl-shift-z"] {
        key(cx, window, k).await?
    }
    ensure!(
        window.update(cx, |s, w, cx| s.focused_cell(w, cx)
            == Some(Coord { row: 3, ..first })
            && s.table(0).rows[3][0].text == "g")?,
        "cell undo redo"
    );
    let cell = window.update(cx, |s, _, cx| {
        s.tables
            .field(first)
            .unwrap()
            .read(cx)
            .text_bounds()
            .unwrap()
    })?;
    let origin = gpui::point(
        cell.left() - gpui::px(CELL_PAD_X),
        cell.top() - gpui::px(CELL_PAD_Y),
    );
    // The full grid must not light up when a cell is hovered.
    for (row, col) in [(2, 1), (1, 2)] {
        let at = window.update(cx, |s, _, cx| {
            s.tables
                .field(Coord { row, col, ..first })
                .unwrap()
                .read(cx)
                .text_bounds()
                .unwrap()
                .center()
        })?;
        hover_at(cx, window, at.x.into(), at.y.into()).await?;
        cx.background_executor()
            .timer(Duration::from_millis(250))
            .await;
        window.update(cx, |s, w, _| -> Result<()> {
            use gpui::px;
            if std::env::var_os("NORI_TEST_PREVIEW").is_some() {
                w.render_to_image()?
                    .save(format!("target/table-grips-{row}.png"))?;
            }
            let grid = s.tables.grids[&0].scroll.bounds();
            let mut bars: Vec<_> = w
                .painted_quads()
                .iter()
                .filter_map(|q| {
                    let b = q.bounds.map(|v| px(v.0 / w.scale_factor()));
                    let long = b.size.width.max(b.size.height);
                    let short = b.size.width.min(b.size.height);
                    (grid.contains(&b.center())
                        && long >= px(14.)
                        && long <= px(19.)
                        && short <= px(7.)
                        && q.background.as_solid() == Some(crate::theme::rgb(MUTED).into()))
                    .then_some(b)
                })
                .collect();
            // GPUI splits a rounded fill across multiple masks with equal bounds.
            bars.dedup();
            ensure!(
                bars.len() == 2
                    && bars.iter().any(|b| b.size.width <= px(3.)
                        && (b.center().y - at.y).abs() < px(2.)
                        && (b.center().x - origin.x).abs() < px(2.))
                    && bars.iter().any(|b| b.size.height <= px(3.)
                        && (b.center().x - at.x).abs() < px(2.)
                        && (b.center().y - origin.y).abs() < px(2.)),
                "expected two slim handles at {at:?} from {origin:?}, found {bars:?}"
            );
            Ok(())
        })??;
    }
    let resize = gpui::point(origin.x + gpui::px(CELL_WIDTH - 2.), cell.center().y);
    let mut target = resize;
    target.x += gpui::px(45.);
    pointer(cx, window, resize, target).await?;
    ensure!(
        window.update(cx, |s, _, _| s.table(0).widths[0] == 165.)?,
        "resize first column {resize:?}"
    );
    let row_handle = gpui::point(origin.x - gpui::px(1.), cell.center().y);
    pointer(cx, window, row_handle, row_handle).await?;
    ensure!(window.update(cx,|s,_,_|matches!(s.popup,Some(super::Popup::Table(a,false)) if a.axis==crate::table::Axis::Row))?,"open first row menu {row_handle:?}, hover={}",window.update(cx,|s,_,_|s.tables.grids[&0].hover)?);
    key(cx, window, "enter").await?;
    ensure!(
        window.update(cx, |s, _, _| s.table(0).header_row)?,
        "enable header row"
    );
    let col_handle = gpui::point(origin.x + gpui::px(82.), origin.y - gpui::px(1.));
    pointer(cx, window, col_handle, col_handle).await?;
    ensure!(window.update(cx,|s,_,_|matches!(s.popup,Some(super::Popup::Table(a,false)) if a.axis==crate::table::Axis::Column))?,"open first column menu");
    for k in ["down", "down", "down", "enter"] {
        key(cx, window, k).await?
    }
    ensure!(
        window.update(cx, |s, _, _| s.table(0).widths == [165., 120., 120., 120.]
            && s.table(0).rows[0][2].text == "c")?,
        "insert right"
    );
    for k in ["shift-tab", "escape", "shift-right", "ctrl-r"] {
        key(cx, window, k).await?
    }
    ensure!(
        window.update(cx, |s, _, _| s.table(0).rows[0][1].text == "ab")?,
        "selection and fill right"
    );
    let end = Coord { col: 1, ..first };
    let menu = window.update(cx, |s, _, cx| {
        let area = s.tables.selected.unwrap();
        assert_eq!(area.end, end);
        let bounds = s.tables.field(end).unwrap().read(cx).text_bounds().unwrap();
        gpui::point(
            bounds.right() + gpui::px(CELL_PAD_X + 3.),
            bounds.center().y,
        )
    })?;
    pointer(cx, window, menu, menu).await?;
    ensure!(window.update(cx,|s,_,_|matches!(s.popup,Some(super::Popup::Table(a,false)) if a.start==first && a.end==end))?,"cell menu {menu:?}");
    for k in ["down", "enter"] {
        key(cx, window, k).await?
    }
    ensure!(
        window.update(cx, |s, _, cx| {
            let width = f32::from(
                s.tables
                    .field(first)
                    .unwrap()
                    .read(cx)
                    .text_bounds()
                    .unwrap()
                    .size
                    .width,
            );
            s.table(0).anchor(end) == first && s.table(0).rows[0][1].text.is_empty() && width > 255.
        })?,
        "merged cell spans both physical columns"
    );
    key(cx, window, "tab").await?;
    ensure!(
        window.update(cx, |s, w, cx| s.focused_cell(w, cx)
            == Some(Coord { col: 2, ..first }))?,
        "skip merged cell"
    );
    key(cx, window, "ctrl-z").await?;
    ensure!(
        window.update(cx, |s, _, _| s.table(0).spans.is_empty()
            && s.table(0).rows[0][1].text == "ab")?,
        "merge undo"
    );
    for k in ["ctrl-alt-f", "ctrl-a", "a", "b", "tab", "ctrl-a", "y"] {
        key(cx, window, k).await?
    }
    window.update(cx, |s, w, cx| -> Result<()> {
        ensure!(s.editor_state.find.hits.len() == 2, "cell find");
        s.replace_matches(true, w, cx);
        ensure!(
            s.table(0).rows[0][1].text == "y"
                && s.table(0).rows[0][1].marks.active(0..1, Format::Bold),
            "replace cells"
        );
        Ok(())
    })??;
    for k in ["escape", "ctrl-z"] {
        key(cx, window, k).await?
    }
    let last = window.update(cx, |s, _, cx| {
        s.tables
            .field(Coord { row: 3, ..first })
            .unwrap()
            .read(cx)
            .text_bounds()
            .unwrap()
    })?;
    let add = gpui::point(
        last.center().x,
        last.bottom() + gpui::px(CELL_PAD_Y + 1. + TABLE_GAP + TABLE_ADD / 2.),
    );
    let mut drag = add;
    drag.y += gpui::px(45.);
    pointer(cx, window, add, drag).await?;
    ensure!(
        window.update(cx, |s, _, _| s.table(0).rows.len() == 6)?,
        "drag to add two rows {add:?}"
    );
    key(cx, window, "ctrl-z").await?;
    ensure!(
        window.update(cx, |s, _, _| s.table(0).rows.len() == 4)?,
        "undo row drag"
    );
    for k in ["ctrl-a", "ctrl-k"] {
        key(cx, window, k).await?
    }
    ensure!(
        window.update(cx, |s, _, _| s.editor_state.link_field == Some(1))?,
        "cell link menu"
    );
    window.update(cx, |s, w, cx| {
        s.confirm_link(Some("https://example.com/".into()), w, cx)
    })?;
    ensure!(
        window.update(cx, |s, _, _| s.table(0).rows[0][0]
            .marks
            .link_at(0)
            .is_some())?,
        "cell hyperlink"
    );
    let original = window.update(cx, |s, _, _| s.table(0).rows[0][0].text.clone())?;
    for k in ["ctrl-k", "q", "z", "enter"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| {
            let cell = &s.table(0).rows[0][0];
            cell.text == "qz"
                && cell.marks.link_at(1) == Some((0..2, "https://example.com/".into()))
        })?,
        "table link title"
    );
    key(cx, window, "ctrl-z").await?;
    ensure!(
        window.update(cx, |s, _, _| s.table(0).rows[0][0].text == original)?,
        "undo cell title"
    );
    key(cx, window, "ctrl-z").await?;
    ensure!(
        window.update(cx, |s, _, _| s.table(0).rows[0][0]
            .marks
            .link_at(0)
            .is_none())?,
        "undo cell link"
    );
    let (from, to) = window.update(cx, |s, _, cx| {
        let cell = |row| {
            s.tables
                .field(Coord { row, ..first })
                .unwrap()
                .read(cx)
                .text_bounds()
                .unwrap()
                .center()
        };
        (gpui::point(origin.x - gpui::px(1.), cell(1).y), cell(2))
    })?;
    start_block_drag(cx, window, from, to).await?;
    finish_block_drag(cx, window, to).await?;
    ensure!(
        window.update(cx, |s, _, _| s.table(0).rows[2][0].text == "e"
            && s.table(0).rows[1][0].text == "f")?,
        "reorder with row handle"
    );
    for k in [
        "ctrl-n", "d", "b", "enter", "/", "d", "a", "t", "a", "b", "a", "s", "e", "enter",
    ] {
        key(cx, window, k).await?;
    }
    window.update(cx, |s, w, cx| -> Result<()> {
        ensure!(
            matches!(
                s.page().blocks[0].presentation,
                Some(crate::notion::Presentation::LocalDatabase { gallery: false })
            ),
            "offline database slash"
        );
        ensure!(s.table(0).rows[0][1].text == "URL", "database schema");
        s.focus_cell(Coord { row: 1, ..first }, true, w, cx);
        Ok(())
    })??;
    for k in ["a", "b", "tab", "c"] {
        key(cx, window, k).await?;
    }
    // A vertical wheel over a wide database must move only the page.
    window.update(cx, |s, w, cx| {
        s.focus.focus(w, cx);
        s.table_mut(0).widths[1] = 1700.;
        s.page_mut()
            .blocks
            .extend((0..60).map(|_| crate::Block::default()));
        s.rebuild(w, cx);
        cx.notify();
    })?;
    cx.background_executor()
        .timer(Duration::from_millis(350))
        .await;
    let (position, offset) = window.update(cx, |s, _, _| {
        let handle = &s.tables.grids[&0].scroll;
        (handle.bounds().center(), s.scroll.offset())
    })?;
    for (dx, dy) in [(0., -32.), (-42., 0.)] {
        cx.update_window(window.into(), |_, w, cx| {
            w.dispatch_event(
                gpui::PlatformInput::Scroll(gpui::ScrollEvent {
                    position,
                    delta: gpui::ScrollDelta::Pixels(gpui::point(gpui::px(dx), gpui::px(dy))),
                    ..Default::default()
                }),
                cx,
            )
        })?;
        cx.background_executor()
            .timer(Duration::from_millis(230))
            .await;
        window.update(cx, |s, _, _| -> Result<()> {
            let grid = &s.tables.grids[&0].scroll;
            ensure!(
                (grid.offset().x - gpui::px(dx)).abs() < gpui::px(1.)
                    && (s.scroll.offset().y - offset.y + gpui::px(32.)).abs() < gpui::px(1.),
                "database wheel ({dx},{dy}) at {position:?}, grid {:?}, page {:?} vs {offset:?}",
                grid.offset(),
                s.scroll.offset()
            );
            Ok(())
        })??;
    }
    window.update(cx, |s, w, cx| {
        s.page_mut().blocks.truncate(1);
        s.table_mut(0).widths[1] = 220.;
        s.table_mut(0).rows[1][1].text = "2026-05-15".into();
        s.table_mut(0).rows[1][2].text = "Ready".into();
        s.rebuild(w, cx);
    })?;
    for layout in ["list", "board", "calendar", "timeline", "chart", "map"] {
        window.update(cx, |s, _, cx| {
            if layout == "map" {
                s.table_mut(0).rows[0][1].text = "Place".into();
                s.table_mut(0).rows[1][1].text = "48.86, 2.35".into();
            }
            s.page_mut().blocks[0].presentation =
                Some(crate::notion::Presentation::LocalView(layout.into()));
            cx.notify();
        })?;
        cx.background_executor()
            .timer(Duration::from_millis(230))
            .await;
        window.update(cx, |s, w, _| -> Result<()> {
            if std::env::var_os("NORI_TEST_PREVIEW").is_some() {
                w.render_to_image()?
                    .save(format!("target/offline-{layout}.png"))?;
            }
            ensure!(
                s.scroll
                    .bounds_for_item(2)
                    .is_some_and(|b| b.size.height > gpui::px(42.)),
                "empty {layout} layout"
            );
            Ok(())
        })??;
    }
    window.update(cx, |s, _, cx| -> Result<()> {
        ensure!(s.table(0).rows[1][0].text == "ab", "offline editing");
        s.page_mut().blocks[0].presentation =
            Some(crate::notion::Presentation::LocalDatabase { gallery: true });
        s.save(cx);
        cx.notify();
        Ok(())
    })??;
    cx.background_executor()
        .timer(Duration::from_millis(300))
        .await;
    window.update(cx, |s, w, _| -> Result<()> {
        if std::env::var_os("NORI_TEST_PREVIEW").is_some() {
            w.render_to_image()?.save("target/offline-gallery.png")?;
        }
        ensure!(
            s.table(0).rows[1][0].text == "ab",
            "switching preserved table"
        );
        Ok(())
    })??;
    Ok(())
}

#[test]
#[ignore = "requires an interactive Windows desktop"]
fn editor_window() {
    let tests = Sections::from_env();
    let path = std::env::temp_dir().join(format!(
        "nori-desktop-{}-{}.json",
        std::process::id(),
        crate::workspace::now()
    ));
    assert!(!path.exists());
    let file = path.clone();
    let (tx, rx) = std::sync::mpsc::channel();
    gpui_platform::application().run(move |cx: &mut App| {
        input::bind(cx);
        let shared = cx.new(|_| {
            if std::env::var("NORI_TEST_SECTION").as_deref() == Ok("showcase") {
                showcase_workspace()
            } else if std::env::var("NORI_TEST_SECTION").as_deref() == Ok("columns") {
                let mut ws = if let Some(file) = std::env::var_os("NORI_COLUMN_FIXTURE") {
                    Workspace::read(std::path::Path::new(&file)).unwrap()
                } else {
                    column_fixture()
                };
                ws.pause_imports = true;
                ws
            } else {
                // These exercises rely on several tabs and pages already existing.
                Workspace::sample()
            }
        });
        let task = open_desktop(shared, file, None, cx);
        cx.activate(true);
        cx.spawn(async move |cx| {
            let result = match task.await {
                Ok(window) => exercise(cx, window, tests).await,
                Err(err) => Err(err),
            };
            tx.send(result).unwrap();
            cx.update(|app| app.quit());
        })
        .detach()
    });
    let result = rx.recv_timeout(Duration::from_secs(2)).unwrap();
    let saved = Workspace::read(&path).unwrap();
    if path.exists() {
        std::fs::remove_file(path).unwrap()
    }
    result.unwrap();
    assert!(saved.valid_structure());
    if tests.block_actions {
        let page = saved
            .pages
            .iter()
            .find(|p| p.title == "Block actions")
            .unwrap();
        assert_eq!(page.blocks[0].color.unwrap().label(), "Blue background");
        assert_eq!(page.blocks[1].color.unwrap().label(), "Red text");
        assert!(
            saved
                .recent_colors
                .iter()
                .any(|c| c.label() == "Blue background")
        );
        assert!(
            page.blocks[2]
                .marks
                .link_at(0)
                .is_some_and(|(_, url)| url == page.blocks[1].key.link())
        );
    }
    if tests.discussions {
        let thread = saved
            .threads
            .values()
            .find(|t| t.posts.first().is_some_and(|p| p.body == "ok"))
            .unwrap();
        assert!(thread.open());
        assert_eq!(thread.posts.len(), 1);
        assert!(
            saved.pages[thread.home].blocks[0]
                .marks
                .threads()
                .next()
                .is_some()
        );
    }
    if tests.surface {
        assert!(!saved.search_filters);
        assert!(
            saved
                .pages
                .iter()
                .any(|p| p.icon == "🚀" && !p.cover.is_empty())
        );
    }
    if tests.outliner {
        assert!(saved.navigation.manual_private);
        assert_eq!(
            saved
                .navigation
                .current()
                .limit(crate::navigation::Section::Private),
            5
        );
    }
    if tests.navigation {
        assert_eq!(saved.navigation.current().name, "main");
        assert_eq!(saved.navigation.tabs.len(), 3);
        assert!(!saved.navigation.hide_tab_names);
    }
    if tests.sidebar {
        assert_eq!(saved.sidebar_width, Some(crate::reference::SIDE_MIN));
        assert!(saved.sidebar_expanded);
    }
    if tests.gutter {
        let page = saved.pages.iter().find(|p| p.title == "Gutter").unwrap();
        assert!(page.small && page.blocks.len() == 6 && page.blocks[2].text.is_empty());
    }
    if tests.menus {
        use crate::list::BlockStyle;
        let page = saved
            .pages
            .iter()
            .find(|p| p.title == "Block menus")
            .unwrap();
        assert_eq!(page.blocks[0].style, BlockStyle::Roman);
        assert_eq!(page.blocks[1].style, BlockStyle::Circle);
        assert_eq!(page.blocks[2].style, BlockStyle::Large);
        assert_eq!(page.blocks[3].code.as_ref().unwrap().language, "Rust");
    }
    if tests.editor {
        let child = saved.pages.iter().position(|p| p.title == "red").unwrap();
        let parent = saved.parent_of(child).unwrap();
        let code = saved.pages[parent]
            .blocks
            .iter()
            .find(|b| b.kind == super::Kind::Code)
            .unwrap();
        assert_eq!(code.code.as_ref().unwrap().language, "Rust");
        assert_eq!(code.text, "  fn\n  x");
        let moved = saved.pages.iter().position(|p| p.title == "leaf").unwrap();
        assert_eq!(saved.parent_of(moved), Some(parent));
        assert_eq!(saved.subtree(moved).len(), 3);
        assert!(saved.pages[child].favorite);
        assert!(
            saved
                .pages
                .iter()
                .find(|p| p.title == "test")
                .unwrap()
                .blocks[0]
                .marks
                .active(0..3, Format::Code)
        )
    }
    if tests.table {
        let local = &saved.pages.iter().find(|p| p.title == "db").unwrap().blocks[0];
        assert!(matches!(
            local.presentation,
            Some(crate::notion::Presentation::LocalDatabase { gallery: true })
        ));
        assert_eq!(local.table.as_ref().unwrap().rows[1][0].text, "ab");
        let grid = saved
            .pages
            .iter()
            .find(|p| p.title == "grid")
            .unwrap()
            .blocks[0]
            .table
            .as_ref()
            .unwrap();
        assert!(grid.header_row && grid.rows[0][1].marks.active(0..2, Format::Bold));
        assert_eq!(grid.widths[0], 165.);
        assert!(
            saved
                .search("ab")
                .iter()
                .any(|&id| saved.pages[id].title == "grid")
        );
    }
}

async fn exercise_discussions(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::{
        Popup,
        discussion::{Discussion, Prompt},
        reference::*,
    };
    use gpui::{point, px};
    window.update(cx, |s, w, cx| {
        s.create(false, w, cx);
        s.page_mut().blocks[0].text = "a café ☀".to_string();
        s.save(cx);
        s.rebuild(w, cx);
        s.fields[1].update(cx, |q, cx| q.select(2..7, w, cx));
    })?;
    key(cx, window, "ctrl-shift-m").await?;
    let (margin, dialog) = window.update(cx, |s, w, _| {
        assert!(s.popup == Some(Popup::Thread));
        (
            Discussion::margin(
                s.page(),
                f32::from(w.viewport_size().width) - s.panel.reserved,
            ),
            s.discussion.panel.bounds(),
        )
    })?;
    ensure!(
        (dialog.size.width - px(if margin { THREAD_WIDTH } else { DRAFT_WIDTH })).abs() < px(1.),
        "draft width {dialog:?}"
    );
    for k in ["x", "escape"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.discussion.prompt == Prompt::Discard
            && s.workspace.threads.is_empty()
            && s.page().blocks[0].marks.is_empty())?,
        "draft changed page"
    );
    key(cx, window, "enter").await?;
    window.update(cx, |s, w, cx| {
        assert!(s.popup.is_none() && s.fields[1].read(cx).extended.is_none());
        assert_eq!(s.fields[1].read(cx).selected_range, 2..7);
        assert_eq!(s.focused_field(w, cx), Some(1));
    })?;
    cx.background_executor()
        .timer(Duration::from_millis(360))
        .await;
    let comment = window.update(cx, |s, _, _| s.editor_state.bar.comment.bounds().center())?;
    pointer(cx, window, comment, comment).await?;
    ensure!(
        window.update(cx, |s, _, _| s.popup == Some(Popup::Thread))?,
        "toolbar selection comment"
    );
    for k in ["o", "k", "enter"] {
        key(cx, window, k).await?;
    }
    let (id, card) = window.update(cx, |s, _, cx| {
        assert!(s.popup.is_none() && s.page().comments.is_empty());
        let b = &s.page().blocks[0];
        let id = b.marks.threads().next().unwrap();
        assert!(b.marks.style_at(1).threads.is_empty() && b.marks.style_at(7).threads.is_empty());
        assert_eq!(
            s.fields[1]
                .read(cx)
                .highlights
                .tint(&b.marks.style_at(6).threads),
            Some(0)
        );
        (id, s.discussion.cards[&id].bounds())
    })?;
    if margin {
        ensure!(
            (card.size.width - px(THREAD_WIDTH)).abs() <= px(1.),
            "card {card:?}"
        );
        hover_at(cx, window, card.center().x.into(), card.center().y.into()).await?;
        cx.background_executor()
            .timer(Duration::from_millis(275))
            .await;
        let hovered = window.update(cx, |s, _, _| s.discussion.cards[&id].bounds())?;
        ensure!(
            (card.left() - hovered.left() - px(THREAD_HOVER_SHIFT)).abs() <= px(1.),
            "hover {card:?} {hovered:?}"
        );
    }
    pointer(cx, window, card.center(), card.center()).await?;
    ensure!(
        window.update(cx, |s, _, _| s.popup == Some(Popup::Thread)
            && s.discussion.id == Some(id))?,
        "card hit test {card:?}"
    );
    for k in ["h", "i", "enter"] {
        key(cx, window, k).await?;
    }
    window.update(cx, |s, w, cx| {
        if margin {
            let panel = s.discussion.panel.bounds();
            assert!(
                (card.left() - panel.left() - px(THREAD_OPEN_SHIFT)).abs() <= px(1.),
                "thread displacement {card:?} {panel:?}"
            );
        }
        assert_eq!(s.workspace.threads[&id].posts[1].body, "hi");
        s.edit_post(1, w, cx);
    })?;
    for k in ["a", "enter"] {
        key(cx, window, k).await?;
    }
    window.update(cx, |s, w, cx| {
        let post = &s.workspace.threads[&id].posts[1];
        assert!(post.edited && post.body == "hia");
        s.discussion.prompt = Prompt::Delete(1);
        s.focus.focus(w, cx);
        cx.notify();
    })?;
    cx.background_executor()
        .timer(Duration::from_millis(240))
        .await;
    ensure!(
        window.update(cx, |s, _, _| (s.dialog.panel.bounds().size.width
            - px(DIALOG_WIDTH))
        .abs()
            < px(1.))?,
        "delete comment dialog width"
    );
    key(cx, window, "enter").await?;
    window.update(cx, |s, w, cx| {
        assert_eq!(s.workspace.threads[&id].posts.len(), 1);
        s.resolve_thread(w, cx);
        assert!(
            s.workspace.threads[&id].resolved
                && !s.fields[1].read(cx).highlights.open.contains(&id)
        );
        assert_eq!(s.thread_locations(), vec![(id, Some(0))]);
        s.show(Popup::ThreadList, w, cx);
    })?;
    cx.background_executor()
        .timer(Duration::from_millis(210))
        .await;
    let list = window.update(cx, |s, _, _| s.discussion.panel.bounds())?;
    let item = point(list.center().x, list.bottom() - px(38.));
    pointer(cx, window, item, item).await?;
    window.update(cx, |s, w, cx| {
        assert!(s.popup == Some(Popup::Thread) && s.discussion.id == Some(id));
        s.resolve_thread(w, cx);
        s.page_mut().minimal_comments = true;
        s.save(cx);
        s.focus_field(1, 0, w, cx);
    })?;
    key(cx, window, "z").await?;
    let indicator = window.update(cx, |s, _, _| {
        let b = &s.page().blocks[0];
        assert_eq!(b.text, "za café ☀");
        assert!(b.marks.style_at(2).threads.is_empty() && b.marks.style_at(3).threads == [id]);
        s.discussion.cards[&id].bounds()
    })?;
    ensure!(
        indicator.size.width < px(50.) && indicator.size.height > px(0.),
        "minimal badge {indicator:?}"
    );
    pointer(cx, window, indicator.center(), indicator.center()).await?;
    let compact = window.update(cx, |s, _, _| s.discussion.panel.bounds())?;
    ensure!(
        (compact.size.width - px(THREAD_POPUP)).abs() <= px(1.),
        "compact popup {compact:?}"
    );
    key(cx, window, "escape").await?;
    window.update(cx, |s, w, cx| s.focus_field(1, 0, w, cx))?;
    for k in ["ctrl-/", "up"] {
        key(cx, window, k).await?;
    }
    let last = window.update(cx, |s, _, cx| {
        let delete = s.block_item_bounds(1, TABLE_DELETE, cx);
        let comment = s.block_item_bounds(1, THREAD_COMMENT, cx);
        assert!(delete.bottom() < comment.top());
        comment.center()
    })?;
    pointer(cx, window, last, last).await?;
    ensure!(
        window.update(cx, |s, _, _| s.popup == Some(Popup::Thread))?,
        "block action did not create a draft"
    );
    for k in ["b", "enter"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[0].threads.len() == 1
            && s.thread_locations().len() == 2)?,
        "whole block anchor"
    );
    let at = crate::table::Coord {
        block: 1,
        ..Default::default()
    };
    window.update(cx, |s, w, cx| {
        let mut table = crate::table::Table::default();
        table.rows[0][0].text = "cell data".into();
        s.page_mut().blocks.push(crate::Block {
            kind: crate::Kind::Table,
            table: Some(Box::new(table)),
            ..Default::default()
        });
        s.save(cx);
        s.rebuild(w, cx);
        s.tables
            .field(at)
            .unwrap()
            .update(cx, |q, cx| q.select(0..4, w, cx));
    })?;
    cx.background_executor()
        .timer(Duration::from_millis(150))
        .await;
    let origin = window.update(cx, |s, _, cx| {
        s.tables
            .field(at)
            .unwrap()
            .read(cx)
            .comment_origin()
            .unwrap()
    })?;
    key(cx, window, "ctrl-shift-m").await?;
    let draft = window.update(cx, |s, _, _| s.discussion.panel.bounds())?;
    ensure!(
        (draft.size.width - px(DRAFT_WIDTH)).abs() <= px(1.)
            && (draft.center().x - origin.x).abs() <= px(1.)
            && (draft.top() - origin.y - px(THREAD_OFFSET)).abs() <= px(1.),
        "cell popover position {draft:?} {origin:?}"
    );
    for k in ["a", "shift-enter", "b", "enter"] {
        key(cx, window, k).await?;
    }
    window.update(cx, |s, _, cx| {
        let cell = &s.table(at.block).rows[0][0];
        let id = cell.marks.threads().next().unwrap();
        assert_eq!(s.workspace.threads[&id].posts[0].body, "a\nb");
        assert!(
            s.tables
                .field(at)
                .unwrap()
                .read(cx)
                .highlights
                .open
                .contains(&id)
        );
        assert!(cell.marks.style_at(4).threads.is_empty());
    })?;
    let text = window.update(cx, |s, _, cx| {
        let q = s.fields[1].read(cx);
        q.text_bounds().unwrap().origin + point(px(31.), px(10.))
    })?;
    pointer(cx, window, text, text).await?;
    ensure!(
        window.update(cx, |s, _, _| s.popup == Some(Popup::Thread)
            && s.discussion.id == Some(id))?,
        "open from highlighted text"
    );
    key(cx, window, "escape").await?;
    window.update(cx, |s, w, cx| {
        s.fields[1].update(cx, |q, cx| q.select(3..8, w, cx))
    })?;
    key(cx, window, "backspace").await?;
    ensure!(
        window.update(cx, |s, _, _| s.thread_locations().contains(&(id, None)))?,
        "deleted text should leave an accessible discussion"
    );
    key(cx, window, "ctrl-z").await?;
    ensure!(
        window.update(cx, |s, _, _| s.thread_locations().contains(&(id, Some(0))))?,
        "undo should restore the anchor"
    );
    Ok(())
}

async fn exercise_block_actions(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::{Block, Kind, Popup, reference::*};
    use gpui::{point, px};
    let key_id = window.update(cx, |s, w, cx| {
        s.create(false, w, cx);
        let p = s.page_mut();
        p.title = "Block actions".into();
        p.blocks = vec![
            Block {
                kind: Kind::Toggle(true),
                text: "Colors".into(),
                ..Default::default()
            },
            Block {
                text: "Item".into(),
                level: 1,
                ..Default::default()
            },
            Block {
                text: "Open original".into(),
                ..Default::default()
            },
        ]
        .into();
        let id = p.blocks[1].key;
        p.blocks[2]
            .marks
            .apply(0..13, |style| style.link = Some(id.link()));
        s.save(cx);
        s.rebuild(w, cx);
        s.focus_field(1, 0, w, cx);
        id
    })?;
    cx.background_executor()
        .timer(Duration::from_millis(200))
        .await;
    key(cx, window, "ctrl-/").await?;
    let color = window.update(cx, |s, _, cx| {
        let menu = s.results_scroll.bounds();
        assert!(
            (menu.top() - s.menu_anchor.y).abs() <= px(1.)
                && (menu.left() - s.menu_anchor.x).abs() <= px(1.),
            "command anchor {:?}, menu {menu:?}",
            s.menu_anchor
        );
        s.block_item_bounds(1, TABLE_COLOR, cx).center()
    })?;
    hover_at(cx, window, color.x.into(), color.y.into()).await?;
    cx.background_executor()
        .timer(Duration::from_millis(42))
        .await;
    ensure!(
        window.update(cx, |s, _, _| s.popup == Some(Popup::Block(1)))?,
        "instant submenu"
    );
    cx.background_executor()
        .timer(Duration::from_millis(230))
        .await;
    let (parent, child) = window.update(cx, |s, _, _| {
        (s.results_scroll.bounds(), s.action_scroll.bounds())
    })?;
    ensure!(
        (child.left() - parent.right()).abs() <= px(1.)
            && child.size.width == px(BLOCK_EXTENSION_WIDTH),
        "right-hand palette {parent:?} {child:?}"
    );
    let blue = window.update(cx, |s, _, _| {
        // Last used, text and background each have their own heading.
        let item = COLOR_NAMES
            .iter()
            .position(|&c| c == "Blue background")
            .unwrap()
            + 4;
        s.action_scroll.scroll_to_item(item);
        item
    })?;
    window.update(cx, |_, _, cx| cx.notify())?;
    cx.background_executor()
        .timer(Duration::from_millis(110))
        .await;
    let at = window.update(cx, |s, _, _| {
        s.action_scroll.bounds_for_item(blue).unwrap().center() + s.action_scroll.offset()
    })?;
    ensure!(child.contains(&at), "color row outside viewport {at:?}");
    pointer(cx, window, at, at).await?;
    ensure!(
        window.update(cx, |s, _, _| s.popup.is_none()
            && s.page().blocks[0]
                .color
                .is_some_and(|c| c.label() == "Blue background"))?,
        "apply block background from palette"
    );
    let blue_fill = window.update(cx, |s, w, cx| {
        let bounds = s.fields[1].read(cx).text_bounds().unwrap();
        let color = gpui::Hsla::from(gpui::rgb(TINTS[5].2));
        w.painted_quads().iter().any(|q| {
            let b = q.bounds.map(|v| px(v.0 / w.scale_factor()));
            b.contains(&bounds.center()) && q.background.as_solid().is_some_and(|c| c == color)
        })
    })?;
    ensure!(blue_fill, "missing painted block tint");
    key(cx, window, "ctrl-shift-h").await?;
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[0].color.is_none())?,
        "toggle recent color off"
    );
    key(cx, window, "ctrl-z").await?;
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[0].color.is_some())?,
        "undo color"
    );
    window.update(cx, |s, w, cx| {
        s.open_block_menu(1, point(w.viewport_size().width - px(28.), px(220.)), w, cx);
    })?;
    for k in ["down", "right"] {
        key(cx, window, k).await?;
    }
    let (parent, child) = window.update(cx, |s, _, _| {
        (s.results_scroll.bounds(), s.action_scroll.bounds())
    })?;
    ensure!(
        (parent.left() - child.right()).abs() <= px(1.) && child.left() >= px(0.),
        "flipped palette {parent:?} {child:?}"
    );
    for k in ["left", "r", "e", "d", "space", "t", "e", "x", "t", "enter"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[1]
            .color
            .is_some_and(|c| c.label() == "Red text"))?,
        "search nested color by name"
    );
    window.update(cx, |s, w, cx| {
        s.fields[1].update(cx, |q, cx| q.select(0..3, w, cx))
    })?;
    cx.background_executor()
        .timer(Duration::from_millis(440))
        .await;
    let button = window.update(cx, |s, _, _| s.editor_state.bar.color_button.bounds())?;
    ensure!(
        (button.size.width - px(FORMAT_START + COLOR_BUTTON_SIZE + FORMAT_END)).abs() <= px(1.),
        "selection color control {button:?}"
    );
    pointer(cx, window, button.center(), button.center()).await?;
    let green = window.update(cx, |s, _, _| {
        let bar = &s.editor_state.bar;
        assert!(bar.colors && bar.recent[0].label() == "Red text");
        let menu = bar.color_menu.bounds();
        assert!((menu.size.width - px(SWATCH_WIDTH)).abs() <= px(1.));
        assert!((menu.center().x - button.center().x).abs() <= px(1.));
        let line = bar.color_menu.bounds_for_item(4).unwrap();
        point(
            line.left() + px(SWATCH_INSET + SWATCH_BUTTON / 2.),
            line.center().y,
        )
    })?;
    pointer(cx, window, green, green).await?;
    ensure!(
        window.update(cx, |s, _, _| s.editor_state.bar.colors
            && s.workspace.last_color().label() == "Green text"
            && s.page().blocks[0]
                .marks
                .active(0..3, Format::Foreground(Some(4)))
            && s.page().blocks[0].marks.style_at(4).color.is_none())?,
        "apply inline swatch at {green:?}"
    );
    for k in ["down", "enter"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, cx| s.workspace.last_color().label()
            == "Blue text"
            && s.fields[1].read(cx).selected_range == (0..3))?,
        "palette keyboard focus changed selection"
    );
    for k in ["up", "enter"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.workspace.last_color().label()
            == "Green text")?,
        "palette up"
    );
    key(cx, window, "escape").await?;
    ensure!(
        window.update(cx, |s, _, _| !s.editor_state.bar.colors
            && s.editor_state.bar.visible)?,
        "Escape closes palette only"
    );
    window.update(cx, |s, w, cx| {
        s.clear_selection(cx);
        s.editor_state.bar.hide();
        s.focus_field(1, 0, w, cx);
    })?;
    for k in ["ctrl-/", "enter", "up", "enter", "ctrl-enter"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| {
            let heading = &s.page().blocks[0];
            heading.kind == Kind::Heading4
                && heading.toggle_open() == Some(false)
                && heading.text == "Colors"
                && s.page().hidden(1)
        })?,
        "Turn into > Toggle heading 4 and collapse"
    );
    key(cx, window, "ctrl-shift-1").await?;
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[0].kind == Kind::Heading
            && s.page().blocks[0].toggle_open().is_none()
            && !s.page().hidden(1))?,
        "Converting back to a plain heading reveals its child"
    );
    for k in ["ctrl-/", "enter", "up", "up", "enter"] {
        key(cx, window, k).await?;
    }
    let id = window.update(cx, |s, w, cx| {
        s.fold(0, false, false, w, cx);
        let id = s.id();
        s.create(false, w, cx);
        s.show(Popup::Search, w, cx);
        s.query.update(cx, |q, cx| q.set(key_id.link(), w, cx));
        id
    })?;
    ensure!(
        window.update(cx, |s, _, cx| s.results(cx) == vec![id])?,
        "find block link"
    );
    key(cx, window, "enter").await?;
    ensure!(
        window.update(cx, |s, _, _| s.id() == id
            && s.page().blocks[0].kind == Kind::Heading3
            && s.page().blocks[0].toggle_open() == Some(true)
            && !s.page().hidden(1)
            && s.editor_state.halo == Some(key_id))?,
        "reveal block through search"
    );
    cx.background_executor()
        .timer(Duration::from_millis((BLOCK_HALO_MS + 110.) as u64))
        .await;
    let link = window.update(cx, |s, _, cx| {
        assert!(s.editor_state.halo.is_none());
        s.fields[3].read(cx).text_bounds().unwrap().origin + point(px(8.), px(10.))
    })?;
    pointer_with(
        cx,
        window,
        link,
        link,
        gpui::Modifiers {
            control: true,
            ..Default::default()
        },
        1,
    )
    .await?;
    ensure!(
        window.update(cx, |s, _, _| s.editor_state.halo == Some(key_id))?,
        "follow inline local block link"
    );
    window.update(cx, |s, w, cx| {
        s.focus_field(3, usize::MAX, w, cx);
    })?;
    for k in ["enter", "/", "t", "h", "2", "enter"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s
            .page()
            .blocks
            .last()
            .is_some_and(|b| b.kind == Kind::Subheading
                && b.toggle_open() == Some(true)
                && b.text.is_empty()))?,
        "Slash /th2 inserts an open toggle heading"
    );
    Ok(())
}

async fn exercise_search(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::{
        Popup,
        reference::*,
        search::{DateField, Menu, Sort},
    };
    use gpui::px;
    async fn press(cx: &mut AsyncApp, window: WindowHandle<Nori>, kind: Menu) -> Result<()> {
        let (rect, modal, menu) = window.update(cx, |s, _, _| {
            (
                s.search.anchor(kind).bounds(),
                s.popup == Some(Popup::Search),
                s.search.menu,
            )
        })?;
        ensure!(
            rect.size.width > px(0.),
            "missing {kind:?} anchor in {modal:?} with {menu:?}"
        );
        pointer(cx, window, rect.center(), rect.center()).await?;
        cx.background_executor()
            .timer(Duration::from_millis(240))
            .await;
        if !matches!(kind, Menu::Title | Menu::DateField) {
            let (menu, panel) =
                window.update(cx, |s, _, _| (s.search.menu, s.search.popup.bounds()))?;
            ensure!(
                menu == Some(kind) && panel.size.height > px(0.),
                "clicked {kind:?} at {rect:?}, got {menu:?} {panel:?}"
            );
            if kind == Menu::Page {
                ensure!(
                    (panel.size.width - px(TOKEN_W)).abs() < px(1.)
                        && (panel.top() - rect.bottom()).abs() < px(1.5)
                        && (panel.left() - rect.left()).abs() < px(1.5),
                    "page picker {rect:?} -> {panel:?}"
                );
            } else if kind == Menu::Settings {
                ensure!(
                    (panel.size.width - px(SEARCH_SETTINGS_W)).abs() < px(1.)
                        && (rect.top() - panel.bottom() - px(SEARCH_SETTINGS_GAP)).abs() < px(1.5),
                    "settings {rect:?} -> {panel:?}"
                );
            }
        }
        Ok(())
    }
    let (root, child, tabs, shown, preview) = window.update(cx, |s, w, cx| {
        let shown = s.workspace.search_filters;
        s.workspace.search_filters = true;
        let preview = s.workspace.search_preview;
        s.workspace.search_preview = true;
        s.create(false, w, cx);
        let root = s.workspace.add_child(s.id(), None, "Zqgarden".into());
        let child = s.workspace.add_child(root, None, "Zqmint".into());
        let page = &mut s.workspace.pages[child];
        page.icon = "🚀".into();
        page.blocks = (0..25)
            .map(|index| crate::Block {
                kind: match index % 5 {
                    0 => crate::Kind::Heading,
                    1 => crate::Kind::Todo(true),
                    2 => crate::Kind::Quote,
                    3 => crate::Kind::Code,
                    _ => crate::Kind::Text,
                },
                text: format!("Preview item {index}"),
                ..Default::default()
            })
            .collect();
        page.blocks[0].kind = crate::Kind::Callout;
        page.blocks[0].text.clear();
        page.blocks[1].kind = crate::Kind::Heading;
        page.blocks[1].level = 1;
        page.blocks[2].level = 1;
        page.blocks[3].level = 2;
        s.activate(w, cx);
        (root, child, s.tabs.len(), shown, preview)
    })?;
    key(cx, window, "ctrl-p").await?;
    cx.background_executor()
        .timer(Duration::from_millis(300))
        .await;
    for k in ["z", "q"] {
        key(cx, window, k).await?;
    }
    press(cx, window, Menu::Title).await?;
    let (filters, ids, q) = window.update(cx, |s, _, cx| {
        (
            s.search.filters.clone(),
            s.results(cx),
            s.query.read(cx).content.clone(),
        )
    })?;
    ensure!(
        filters.title && ids.len() == 2,
        "title {filters:?}, query {q:?}, results {ids:?}"
    );
    press(cx, window, Menu::Page).await?;
    for k in ["z", "q", "g", "enter"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, cx| s.search.filters.parents == [root]
            && s.results(cx) == [child])?,
        "parent selection"
    );
    key(cx, window, "backspace").await?;
    ensure!(
        window.update(cx, |s, _, cx| s.search.filters.parents.is_empty()
            && s.query.read(cx).content == "zq")?,
        "remove token without editing query"
    );
    for k in ["z", "q", "g", "enter", "escape"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.search.menu.is_none()
            && s.popup == Some(Popup::Search))?,
        "picker Escape"
    );
    cx.background_executor()
        .timer(Duration::from_millis(300))
        .await;
    let copy = window.update(cx, |s, w, _| -> Result<_> {
        let a = &s.search;
        let card = a.preview.bounds();
        let icon = a.preview_icon.bounds();
        let title = a.preview_title.bounds();
        let copy = a.preview_copy.bounds();
        let open = a.preview_open.bounds();
        let pixel = px(1. / w.scale_factor() + 0.01);
        ensure!(
            card.size.width > px(0.)
                && (icon.size.width - px(CARD_ICON)).abs() <= pixel
                && (icon.left() - card.left() - px(CARD_ICON_X)).abs() <= pixel
                && (icon.bottom() - card.top() - px(CARD_COVER + CARD_ICON_OVERLAP)).abs() <= pixel
                && (title.left() - card.left() - px(CARD_PAD)).abs() <= pixel
                && (title.size.height - px(CARD_TITLE_LINE)).abs() <= pixel,
            "preview card {card:?}, icon {icon:?}, title {title:?}"
        );
        ensure!(
            (open.right() - card.right() + px(CARD_ACTION_X + CARD_BAR_PAD)).abs() <= pixel
                && (copy.right() - open.left()).abs() <= pixel,
            "actions {copy:?} {open:?}"
        );
        let callout = w.painted_quads().iter().find_map(|quad| {
            let bounds = quad.bounds.map(|x| px(x.0 / w.scale_factor()));
            ((bounds.left() - title.left()).abs() <= pixel && bounds.top() >= title.bottom()
                && (bounds.size.width - title.size.width).abs() <= pixel
                && quad.background.as_solid() == Some(gpui::Hsla::from(crate::theme::rgb(SIDE))))
                .then_some(bounds)
        });
        // GPUI snaps each individual CSS length to device pixels with ties toward zero.
        // At 125% both quote insets and both 18px lines land on half pixels.
        let snap = |n: f32| px((n * w.scale_factor() - 0.5).ceil() / w.scale_factor());
        let height = snap(CARD_CALLOUT_PAD) * 2. + snap(CARD_HEADINGS[0].1) + snap(CARD_BLOCK_GAP)
            + snap(CARD_QUOTE_Y) * 2. + snap(CARD_LINE) * 2. + snap(CARD_CODE_PAD) * 2.;
        ensure!(callout.is_some_and(|bounds| (bounds.size.height - height).abs() <= pixel),
            "missing nested preview frame {callout:?}, title {title:?}, expected {height:?}");
        let outer = callout.unwrap();
        let code_left = outer.left() + snap(CARD_CALLOUT_PAD) + snap(CARD_CALLOUT_ICON)
            + snap(CARD_CALLOUT_GAP) + snap(CARD_QUOTE_LINE) + snap(CARD_QUOTE_X);
        let code = w.painted_quads().iter().find_map(|quad| {
            let bounds = quad.bounds.map(|x| px(x.0 / w.scale_factor()));
            ((bounds.left() - code_left).abs() <= pixel && outer.contains(&bounds.center())
                && quad.background.as_solid() == Some(gpui::Hsla::from(crate::theme::rgb(SIDE))))
                .then_some(bounds)
        });
        ensure!(code.is_some_and(|b| (b.bottom() + snap(CARD_CALLOUT_PAD) + snap(CARD_QUOTE_Y) - outer.bottom()).abs() <= pixel),
            "code block misplaced in quoted callout {outer:?}, code {code:?}, expected x {code_left:?}");
        a.preview.set_offset(gpui::point(px(0.), px(-91.)));
        Ok(copy.center())
    })??;
    pointer(cx, window, copy, copy).await?;
    window.update(cx, |s, _, cx| -> Result<()> {
        ensure!(
            s.popup == Some(Popup::Search)
                && s.search.preview_copy.bounds().center() == copy
                && s.search.preview.offset().y < px(-20.)
                && crate::clipboard::read(cx).and_then(|i| i.text())
                    == Some(format!("nori://local/page/{child}")),
            "sticky preview copy"
        );
        Ok(())
    })??;
    press(cx, window, Menu::Person).await?;
    for k in ["enter", "escape"] {
        key(cx, window, k).await?;
    }
    press(cx, window, Menu::Sort).await?;
    for k in ["down", "enter"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.search.filters.sort == Sort::EditedDesc
            && s.search.filters.me)?,
        "sort and author"
    );
    press(cx, window, Menu::Add).await?;
    key(cx, window, "enter").await?;
    cx.background_executor()
        .timer(Duration::from_millis(270))
        .await;
    let (grid, month) =
        window.update(cx, |s, _, _| (s.search.calendar.bounds(), s.search.month()))?;
    let cell = |index: usize| {
        gpui::point(
            grid.left() + px(DAY_PAD + (index % 7) as f32 * DAY_SIZE + DAY_SIZE / 2.),
            grid.top() + px(DAY_TOP + ((index / 7) as f32 + 2.5) * DAY_SIZE),
        )
    };
    let sunday_offset = month.weekday().to_sunday_zero_offset() as usize;
    for day in [5, 11] {
        let p = cell(sunday_offset + day - 1);
        pointer(cx, window, p, p).await?;
    }
    let picked = window.update(cx, |s, _, _| s.search.filters.range)?;
    ensure!(
        picked.is_some_and(|r| r.start.day() == 5 && r.end.day() == 11),
        "select calendar range {picked:?} in {grid:?}"
    );
    press(cx, window, Menu::DateField).await?;
    ensure!(
        window.update(cx, |s, _, _| s.search.field_menu)?,
        "date field"
    );
    for k in ["up", "enter", "enter"] {
        key(cx, window, k).await?;
    }
    let (filters, ids) = window.update(cx, |s, _, cx| (s.search.filters.clone(), s.results(cx)))?;
    ensure!(
        filters.field == DateField::Created && filters.range.is_some() && ids == [child],
        "today {filters:?} -> {ids:?}"
    );
    let (from, to) = window.update(cx, |s, _, _| {
        (
            s.search.anchor(Menu::Title).bounds().center(),
            s.search.anchor(Menu::Person).bounds().center(),
        )
    })?;
    pointer(cx, window, from, to).await?;
    ensure!(
        window.update(cx, |s, _, _| s.workspace.filter_order.0[0]
            == crate::search::Pill::Person
            && s.search.filters.title)?,
        "reorder filter without toggling"
    );
    press(cx, window, Menu::Settings).await?;
    for k in ["enter", "escape", "escape", "ctrl-p"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, cx| s.workspace.saved_search.as_ref()
            == Some(&filters)
            && s.search.filters == filters
            && s.results(cx) == [child])?,
        "persist filters"
    );
    key(cx, window, "ctrl-enter").await?;
    ensure!(
        window.update(cx, |s, _, _| s.tabs.len() == tabs + 1
            && s.id() == child
            && s.popup.is_none())?,
        "open search in new tab"
    );
    window.update(cx, |s, _, cx| {
        s.workspace.search_filters = shown;
        s.workspace.search_preview = preview;
        s.save(cx);
    })?;
    Ok(())
}

async fn exercise_trash(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::{Block, Kind, Popup, reference::*, search::Menu};
    use gpui::px;
    async fn click(
        cx: &mut AsyncApp,
        w: WindowHandle<Nori>,
        handle: gpui::ScrollHandle,
    ) -> Result<()> {
        let b = handle.bounds();
        ensure!(
            b.size.width > px(0.) && b.size.height > px(0.),
            "missing control {b:?}"
        );
        pointer(cx, w, b.center(), b.center()).await?;
        cx.background_executor()
            .timer(Duration::from_millis(260))
            .await;
        Ok(())
    }
    let (live, discard, child, keep, saved) = window.update(cx, |s, w, cx| {
        let saved = s.workspace.saved_search.take();
        s.create(false, w, cx);
        let live = s.id();
        let discard = s.workspace.add_child(live, None, "Zxq discard".into());
        let child = s.workspace.add_child(discard, None, "Zxq child".into());
        let keep = s.workspace.add_child(live, None, "Zxq keep".into());
        s.workspace.pages[discard].blocks[0].kind = Kind::Heading;
        s.workspace.pages[discard].blocks[0].text = "Read-only heading".into();
        s.workspace.pages[discard].blocks.push(Block {
            kind: Kind::Table,
            table: Some(Default::default()),
            ..Default::default()
        });
        s.workspace.trash(discard);
        s.workspace.trash(keep);
        s.workspace.pages[discard].edited = Some(900);
        s.workspace.pages[keep].edited = Some(500);
        s.activate(w, cx);
        s.list_scroll.scroll_to_bottom();
        (live, discard, child, keep, saved)
    })?;
    cx.background_executor()
        .timer(Duration::from_millis(320))
        .await;
    let trigger = window.update(cx, |s, _, _| s.trash.trigger.clone())?;
    click(cx, window, trigger.clone()).await?;
    let (rect, height, open) = window.update(cx, |s, w, _| {
        (
            s.trash.panel.bounds(),
            w.viewport_size().height,
            s.popup == Some(Popup::Trash),
        )
    })?;
    ensure!(
        open && (rect.size.width - px(TRASH_WIDTH)).abs() < px(1.)
            && (rect.size.height - (height - px(TAB_HEIGHT)) * (TRASH_VH / 100.)).abs() < px(1.)
            && (rect.left() - trigger.bounds().right()).abs() < px(1.5)
            && rect.bottom() <= height + px(1.),
        "Trash placement, trigger {:?}, panel {rect:?} height {height:?}",
        trigger.bounds()
    );
    let page = window.update(cx, |s, _, _| s.search.anchor(Menu::Page).clone())?;
    click(cx, window, page).await?;
    key(cx, window, "enter").await?;
    ensure!(
        window.update(cx, |s, _, cx| s.search.filters.parents == [live]
            && s.trash_ids(cx).contains(&discard))?,
        "Trash location filter"
    );
    for k in ["backspace", "escape"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.search.filters.parents.is_empty())?,
        "clear Trash location filter"
    );
    let person = window.update(cx, |s, _, _| s.search.anchor(Menu::Person).clone())?;
    click(cx, window, person).await?;
    key(cx, window, "backspace").await?;
    ensure!(
        window.update(cx, |s, _, _| s.search.menu == Some(Menu::Person)
            && !s.search.filters.me)?,
        "Trash author picker"
    );
    for k in ["escape", "escape", "ctrl-p", "z", "x", "q"] {
        key(cx, window, k).await?;
    }
    cx.background_executor()
        .timer(Duration::from_millis(260))
        .await;
    let link = window.update(cx, |s, _, _| s.trash.link.clone())?;
    click(cx, window, link).await?;
    let (open, query, ids) = window.update(cx, |s, _, cx| {
        (
            s.popup == Some(Popup::Trash),
            s.query.read(cx).content.clone(),
            s.trash_ids(cx),
        )
    })?;
    ensure!(
        open && query == "zxq" && ids == [discard, keep],
        "search transfer {open} {query:?} {ids:?}"
    );
    for k in ["down", "enter"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.trash_preview() == Some(discard)
            && s.trash.document.locked
            && s.trash.grids.grids.contains_key(
                &s.trash
                    .document
                    .blocks
                    .iter()
                    .position(|b| b.kind == Kind::Table)
                    .unwrap()
            ))?,
        "preview heading and table"
    );
    key(cx, window, "x").await?;
    key(cx, window, "escape").await?;
    cx.background_executor()
        .timer(Duration::from_millis(250))
        .await;
    ensure!(
        window.update(cx, |s, _, _| s.id() == live
            && s.trash.preview.is_none()
            && s.workspace.in_trash(discard)
            && s.workspace.pages[discard].blocks[0].text == "Read-only heading")?,
        "preview was read only"
    );
    for cancel in [true, false] {
        let delete = window.update(cx, |s, _, _| s.trash.first_delete.clone())?;
        click(cx, window, delete).await?;
        ensure!(
            window.update(cx, |s, _, _| s.trash.confirm == Some(discard)
                && s.workspace.in_trash(discard))?,
            "permanent deletion requires confirmation"
        );
        let (modal, accept, view) = window.update(cx, |s, w, _| {
            (
                s.dialog.panel.bounds(),
                s.dialog.accept.bounds(),
                w.viewport_size(),
            )
        })?;
        ensure!(
            (modal.size.width - px(DIALOG_WIDTH)).abs() < px(1.)
                && (modal.center().x - view.width / 2.).abs() < px(1.)
                && (modal.center().y - (view.height + px(TAB_HEIGHT)) / 2.).abs() < px(1.)
                && (accept.size.height - px(SEARCH_BTN)).abs() < px(1.)
                && (accept.left() - modal.left() - px(DIALOG_PAD)).abs() < px(1.),
            "dialog layout {modal:?} {accept:?} on {view:?}"
        );
        if cancel {
            key(cx, window, "tab").await?;
            key(cx, window, "enter").await?;
            ensure!(
                window.update(cx, |s, _, _| s.trash.confirm.is_none()
                    && s.workspace.in_trash(child))?,
                "cancel deletion"
            );
        } else {
            let accept = window.update(cx, |s, _, _| s.dialog.accept.clone())?;
            click(cx, window, accept).await?;
        }
    }
    ensure!(
        window.update(cx, |s, _, cx| s.workspace.pages[child].purged
            && s.trash_ids(cx) == [keep])?,
        "delete only selected tree"
    );
    let restore = window.update(cx, |s, _, _| s.trash.first_restore.clone())?;
    click(cx, window, restore).await?;
    ensure!(
        window.update(cx, |s, _, cx| s.workspace.live(keep)
            && s.workspace.parent_of(keep) == Some(live)
            && s.trash_ids(cx).is_empty()
            && s.workspace.valid_structure())?,
        "restore page to original parent"
    );
    key(cx, window, "escape").await?;
    window.update(cx, |s, _, cx| {
        s.workspace.saved_search = saved;
        s.save(cx);
    })?;
    Ok(())
}

async fn exercise_slash(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::{Block, Kind, Popup, block::Color, pages::Destination, reference::*};
    use gpui::px;
    let original = "Café middle tail";
    let start = "Café ".len();
    let end = start + "middle".len();
    window.update(cx, |s, w, cx| {
        s.create(false, w, cx);
        let mut row = Block {
            text: original.into(),
            ..Default::default()
        };
        row.marks.toggle(start..end, Format::Bold);
        s.page_mut().blocks = vec![
            row,
            Block {
                level: 1,
                text: "child".into(),
                ..Default::default()
            },
            Block {
                text: "next".into(),
                ..Default::default()
            },
        ]
        .into();
        s.rebuild(w, cx);
        s.fields[1].update(cx, |f, cx| f.select(start..end, w, cx));
        s.save(cx);
    })?;
    cx.background_executor()
        .timer(Duration::from_millis(230))
        .await;
    key(cx, window, "/").await?;
    let (panel, anchor, count) = window.update(cx, |s, _, cx| {
        (
            s.results_scroll.bounds(),
            s.command_anchor(1, cx),
            s.block_options(1, cx).len(),
        )
    })?;
    let anchor = anchor.ok_or_else(|| anyhow::anyhow!("no command origin"))?;
    ensure!(
        (panel.left() - anchor.left() - px(MENU_PAD)).abs() < px(1.1)
            && (panel.size.width - px(SLASH_WIDTH - 2. * MENU_PAD)).abs() < px(1.1),
        "slash list {panel:?} anchored at {anchor:?}"
    );
    ensure!(
        window.update(cx, |s, _, cx| s.popup == Some(Popup::Slash(1))
            && s.fields[1].read(cx).command_hint == Some(SLASH_HINT)
            && s.page().blocks[0].text == "Café / tail"
            && s.results_scroll
                .bounds_for_item(1)
                .is_some_and(|b| b.size.height == px(SLASH_ROW)))?,
        "query and row height"
    );
    key(cx, window, "up").await?;
    ensure!(
        window.update(cx, |s, _, _| s.selected == count)?,
        "footer focus"
    );
    for k in ["down", "h", "2", "enter"] {
        key(cx, window, k).await?
    }
    ensure!(
        window.update(cx, |s, _, _| {
            let b = &s.page().blocks;
            b.len() == 4
                && b[0].text == original
                && b[0].marks.active(start..end, Format::Bold)
                && b[1].text == "child"
                && b[2].kind == Kind::Subheading
                && b[2].level == 0
                && b[2].text.is_empty()
                && b[3].text == "next"
        })?,
        "preserve selected rich text and insert after descendants"
    );
    key(cx, window, "ctrl-z").await?;
    ensure!(
        window.update(cx, |s, _, cx| s.page().blocks.len() == 3
            && s.page().blocks[0].text == original
            && s.fields[1].read(cx).selected_range == (start..end))?,
        "one undo restores the original range"
    );
    window.update(cx, |s, w, cx| s.focus_field(1, start, w, cx))?;
    for k in ["/", "r", "e", "d", "enter"] {
        key(cx, window, k).await?
    }
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[0].color
            == Color::named("Red text")
            && s.page().blocks[0].text == original)?,
        "inline slash color changes the original row"
    );
    for k in ["/", "l", "t", "p", "enter"] {
        key(cx, window, k).await?
    }
    ensure!(
        window.update(cx, |s, _, _| s.popup
            == Some(Popup::Destination(Destination::Link(0))))?,
        "link chooser"
    );
    key(cx, window, "escape").await?;
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks.len() == 3
            && s.page().blocks[0].text == original)?,
        "cancelled link leaves no blank row"
    );
    window.update(cx, |s, w, cx| s.focus_field(1, start, w, cx))?;
    for k in ["/", "j", "j", "j"] {
        key(cx, window, k).await?
    }
    ensure!(
        window.update(cx, |s, _, cx| s.popup == Some(Popup::Slash(1))
            && s.block_options(1, cx).is_empty())?,
        "three misses keep only footer"
    );
    key(cx, window, "enter").await?;
    ensure!(
        window.update(cx, |s, _, cx| s.popup.is_none()
            && s.page().blocks[0].text == "Café /jjjmiddle tail"
            && s.fields[1].read(cx).selected_range == (start + 4..start + 4)
            && s.fields[1].read(cx).command_hint.is_none())?,
        "close preserves literal query and caret"
    );
    for k in ["/", "r", "e", "d", "z", "z", "z", "z"] {
        key(cx, window, k).await?
    }
    ensure!(
        window.update(cx, |s, _, _| s.popup.is_none()
            && s.page().blocks[0].text == "Café /jjj/redzzzzmiddle tail")?,
        "dismiss on fourth miss"
    );
    // Check the footer stays on screen after the list scrolls to its last color.
    key(cx, window, "/").await?;
    for k in ["up", "up"] {
        key(cx, window, k).await?;
    }
    let (list, offset, footer) = window.update(cx, |s, _, _| {
        (
            s.results_scroll.bounds(),
            s.results_scroll.offset(),
            s.slash.footer.bounds(),
        )
    })?;
    ensure!(
        offset.y < px(0.) && footer.top() >= list.bottom() && footer.size.height == px(SLASH_ROW),
        "scrolled list {list:?}, offset {offset:?}, footer {footer:?}"
    );
    pointer(cx, window, footer.center(), footer.center()).await?;
    ensure!(
        window.update(cx, |s, _, cx| s.popup.is_none()
            && s.fields[1].read(cx).selected_range.start == start + 13)?,
        "pointer dismissal keeps middle caret"
    );
    Ok(())
}

async fn exercise_inbox(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::reference::*;
    use gpui::{Hsla, point, px, rgb};
    // Layout edges are rounded to physical pixels by GPUI.
    let pixel = window.update(cx, |_, w, _| px(1. / w.scale_factor() + 0.001))?;
    let near = |a: gpui::Pixels, b: gpui::Pixels| (a - b).abs() <= pixel;
    let settle = Duration::from_millis(INBOX_MS as u64 + 100);
    async fn control(cx: &mut AsyncApp, window: WindowHandle<Nori>, index: usize) -> Result<()> {
        let p = window.update(cx, |s, _, _| s.inbox.buttons[index].bounds().center())?;
        pointer(cx, window, p, p).await
    }
    window.update(cx, |s, w, cx| {
        s.create(false, w, cx);
        s.panel.expanded = true;
        s.workspace.inbox = Default::default();
        s.focus_field(1, 0, w, cx);
        s.save(cx);
    })?;
    cx.background_executor().timer(settle).await;
    let (trigger, editor, primary) = window.update(cx, |s, _, _| {
        (
            s.inbox.trigger.bounds(),
            s.scroll.bounds(),
            s.panel.reserved,
        )
    })?;
    ensure!(
        trigger.size.height == px(INBOX_BUTTON),
        "Inbox trigger {trigger:?}"
    );
    key(cx, window, "ctrl-alt-u").await?;
    let (open, slide, alpha) = window.update(cx, |s, w, _| {
        let b = s.inbox.surface.bounds();
        let a = w.painted_frame().0.quads.iter().find_map(|q| {
            let rect = q.bounds.map(|x| px(x.0 / w.scale_factor()));
            let color = q.background.as_solid()?;
            (color == Hsla::from(rgb(CANVAS)).opacity(color.a)
                && (rect.size.width - px(INBOX_WIDTH)).abs() < px(1.)
                && (rect.top() - px(TAB_HEIGHT)).abs() < px(1.))
            .then_some(color.a)
        });
        (s.inbox.open, b, a)
    })?;
    ensure!(
        open && slide.left() < px(primary)
            && alpha.is_some_and(|a| (INBOX_ALPHA - 0.01..1.).contains(&a)),
        "opening Inbox {open}, {slide:?}, opacity {alpha:?}"
    );
    cx.background_executor().timer(settle).await;
    let (bounds, pin, filter, under) = window.update(cx, |s, _, _| {
        (
            s.inbox.surface.bounds(),
            s.inbox.buttons[0].bounds(),
            s.inbox.buttons[2].bounds(),
            s.scroll.bounds(),
        )
    })?;
    ensure!(
        near(bounds.left(), px(primary))
            && near(bounds.top(), px(TAB_HEIGHT))
            && near(bounds.size.width, px(INBOX_WIDTH))
            && under == editor,
        "peek {bounds:?}, original {editor:?}, resulting {under:?}"
    );
    ensure!(
        near(pin.top(), bounds.top() + px(INBOX_TOP))
            && near(filter.right(), bounds.right() - px(INBOX_RIGHT))
            && near(filter.size.width, px(INBOX_BUTTON))
            && near(
                filter.left() - pin.left(),
                px(2. * (INBOX_BUTTON + INBOX_GAP))
            ),
        "Inbox header {pin:?}, {filter:?}"
    );
    control(cx, window, 2).await?;
    cx.background_executor().timer(settle).await;
    let menu = window.update(cx, |s, _, _| s.inbox.menu.bounds())?;
    ensure!(
        near(menu.size.width, px(INBOX_MENU_WIDTH))
            && near(menu.left(), filter.left())
            && near(menu.top(), filter.bottom() + px(INBOX_MENU_GAP)),
        "filter popup {menu:?} from {filter:?}"
    );
    for k in ["down", "down", "enter"] {
        key(cx, window, k).await?
    }
    ensure!(
        window.update(cx, |s, _, _| s.inbox.open
            && s.popup.is_none()
            && s.workspace.inbox.filter == 1)?,
        "Unread by keyboard"
    );
    control(cx, window, 2).await?;
    cx.background_executor().timer(settle).await;
    let archive = point(
        menu.center().x,
        menu.bottom() - px(MENU_PAD + 1.5 * MENU_ROW + MENU_GAP),
    );
    pointer(cx, window, archive, archive).await?;
    ensure!(
        window.update(cx, |s, _, _| s.inbox.open
            && s.popup.is_none()
            && s.workspace.inbox.filter == 2)?,
        "Archived by pointer"
    );
    control(cx, window, 0).await?;
    ensure!(
        window.update(cx, |s, _, _| s.workspace.inbox.pinned
            && (s.scroll.bounds().left() - editor.left() - px(INBOX_WIDTH)).abs()
                < px(1.))?,
        "pinned inbox reserves editor space"
    );
    key(cx, window, "escape").await?;
    ensure!(
        window.update(cx, |s, _, _| s.inbox.open)?,
        "Escape keeps docked pane"
    );
    let edge = window.update(cx, |s, _, _| s.inbox.divider.bounds().center())?;
    pointer(
        cx,
        window,
        edge,
        point(px(primary + INBOX_MAX + 30.), edge.y),
    )
    .await?;
    ensure!(
        window.update(cx, |s, _, _| s.workspace.inbox.width == INBOX_MAX)?,
        "resize to maximum"
    );
    key(cx, window, "left").await?;
    let saved = window.update(cx, |s, _, _| Workspace::read(&s.file))??;
    ensure!(
        saved.inbox.pinned
            && saved.inbox.restored
            && saved.inbox.width == INBOX_MAX - SIDE_STEP
            && saved.inbox.filter == 2,
        "persisted pin, width and filter"
    );
    control(cx, window, 1).await?;
    cx.background_executor().timer(settle).await;
    ensure!(
        window.update(cx, |s, _, _| !s.inbox.open && s.scroll.bounds() == editor)?,
        "close restores document bounds"
    );
    pointer(cx, window, trigger.center(), trigger.center()).await?;
    cx.background_executor().timer(settle).await;
    ensure!(
        window.update(cx, |s, _, _| s.inbox.open
            && near(
                s.inbox.surface.bounds().size.width,
                px(INBOX_MAX - SIDE_STEP)
            )
            && s.workspace.inbox.pinned)?,
        "reopen pinned"
    );
    control(cx, window, 0).await?;
    control(cx, window, 2).await?;
    for k in ["up", "enter"] {
        key(cx, window, k).await?
    }
    ensure!(
        window.update(cx, |s, _, _| s.workspace.inbox.filter == 3
            && !s.workspace.inbox.pinned)?,
        "All workspace updates"
    );
    let outside = point(editor.right() - px(60.), editor.bottom() - px(60.));
    pointer(cx, window, outside, outside).await?;
    ensure!(
        window.update(cx, |s, _, _| !s.inbox.open)?,
        "click away dismisses peek"
    );
    key(cx, window, "ctrl-alt-u").await?;
    cx.background_executor().timer(settle).await;
    control(cx, window, 2).await?;
    key(cx, window, "escape").await?;
    ensure!(
        window.update(cx, |s, _, _| s.inbox.open && s.popup.is_none())?,
        "Escape dismisses filter first"
    );
    let edge = window.update(cx, |s, _, _| s.inbox.divider.bounds().center())?;
    pointer(
        cx,
        window,
        edge,
        point(px(primary + INBOX_MIN - 25.), edge.y),
    )
    .await?;
    ensure!(
        window.update(cx, |s, _, _| s.workspace.inbox.width == INBOX_MIN)?,
        "minimum Inbox width"
    );
    let edge = window.update(cx, |s, _, _| s.inbox.divider.bounds().center())?;
    pointer(cx, window, edge, edge).await?;
    ensure!(
        window.update(cx, |s, _, _| !s.inbox.open)?,
        "clicking the separator closes Inbox"
    );
    Ok(())
}

async fn exercise_calendar(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::{Popup, reference::*};
    use gpui::{point, px};
    let pixel = window.update(cx, |_, w, _| px(1. / w.scale_factor() + 0.001))?;
    let near = |a: gpui::Pixels, b: gpui::Pixels| (a - b).abs() <= pixel;
    let settle = Duration::from_millis(300);
    // Use the default Home tab temporarily. Earlier sections customize and
    // persist this workspace and check their state again after the last test.
    let navigation = window.update(cx, |s, w, cx| {
        s.create(false, w, cx);
        s.panel.expanded = true;
        s.panel.customize = false;
        s.workspace.hide_setup = false;
        let saved = std::mem::take(&mut s.workspace.navigation);
        s.list_scroll = Default::default();
        s.focus_field(1, 0, w, cx);
        s.save(cx);
        saved
    })?;
    cx.background_executor().timer(settle).await;
    let before = window.update(cx, |_, w, cx| w.focused(cx))?;
    let (upcoming, tasks, progress, viewport) = window.update(cx, |s, w, _| {
        let ui = &s.calendar_ui;
        (
            ui.upcoming.bounds(),
            ui.tasks.each_ref().map(|h| h.bounds()),
            ui.progress.bounds(),
            w.viewport_size(),
        )
    })?;
    ensure!(
        tasks.iter().all(|b| near(b.size.height, px(SETUP_TASK_H)))
            && near(progress.size.height, px(SETUP_TRACK_H))
            && near(
                progress.size.width,
                (tasks[0].size.width - px(SETUP_INSET * 2.)) / 4.
            ),
        "checklist task spacing and progress {tasks:?} {progress:?}"
    );
    let p = upcoming.center();
    pointer(cx, window, p, p).await?;
    cx.background_executor().timer(settle).await;
    let (direct, panel, choices) = window.update(cx, |s, _, _| {
        let ui = &s.calendar_ui;
        (
            s.popup == Some(Popup::Calendar) && ui.providers && ui.step.is_none(),
            ui.provider_panel.bounds(),
            ui.choices.each_ref().map(|h| h.bounds()),
        )
    })?;
    ensure!(
        direct
            && near(panel.size.width, px(PROVIDER_W))
            && near(panel.center().x, viewport.width / 2.)
            && near(panel.center().y, (viewport.height + px(TAB_HEIGHT)) / 2.)
            && choices.iter().all(|b| near(b.size.height, px(PROVIDER_H))
                && near(b.size.width, px(PROVIDER_W - PROVIDER_X * 2.)))
            && near(
                choices[1].top() - choices[0].bottom(),
                px(PROVIDER_ICON_GAP)
            ),
        "direct provider geometry {direct} {upcoming:?} {panel:?} {choices:?} {viewport:?}"
    );
    key(cx, window, "down").await?;
    key(cx, window, "enter").await?;
    ensure!(
        window.update(cx, |s, _, _| s.calendar_ui.feedback
            && s.calendar_ui.selected == Some(0))?,
        "provider explanation"
    );
    key(cx, window, "escape").await?;
    ensure!(
        window.update(cx, |s, w, cx| s.popup.is_none() && w.focused(cx) == before)?,
        "direct provider closes and restores focus"
    );
    for task in [2, 3, 1] {
        cx.background_executor().timer(settle).await;
        let p = tasks[task].center();
        pointer(cx, window, p, p).await?;
        cx.background_executor().timer(settle).await;
        let (parent, b, cta) = window.update(cx, |s, _, _| {
            let ui = &s.calendar_ui;
            (
                s.popup == Some(Popup::Calendar)
                    && ui.step.is_some()
                    && !ui.providers
                    && !ui.feedback,
                ui.setup_panel.bounds(),
                ui.connect.bounds(),
            )
        })?;
        ensure!(
            parent
                && near(
                    b.size.width,
                    px(SETUP_WIDTH).min(viewport.width - px(SETUP_GUTTER))
                )
                && near(
                    b.size.height,
                    px(SETUP_HEIGHT).min(viewport.height - px(SETUP_GUTTER + TAB_HEIGHT))
                ),
            "setup {task} dimensions {b:?} {parent}"
        );
        if task == 2 {
            ensure!(
                near(cta.size.height, px(SETUP_CTA_H))
                    && near(cta.size.width, b.size.width / 2. - px(SETUP_BODY_X * 2.)),
                "setup action {cta:?}"
            );
            pointer(cx, window, cta.center(), cta.center()).await?;
            cx.background_executor().timer(settle).await;
            ensure!(
                window.update(cx, |s, _, _| s.calendar_ui.providers
                    && s.calendar_ui.step.is_some())?,
                "nested chooser"
            );
            let p = choices[2].center();
            pointer(cx, window, p, p).await?;
            ensure!(
                window.update(cx, |s, _, _| s.calendar_ui.feedback)?,
                "provider click stays local"
            );
            key(cx, window, "escape").await?;
            ensure!(
                window.update(cx, |s, _, _| s.popup == Some(Popup::Calendar)
                    && !s.calendar_ui.providers
                    && !s.calendar_ui.feedback)?,
                "escape returns to setup"
            );
            key(cx, window, "escape").await?;
        } else if task == 3 {
            let p = point(px(4.), viewport.height / 2.);
            pointer(cx, window, p, p).await?;
        } else {
            key(cx, window, "tab").await?;
            key(cx, window, "enter").await?;
            ensure!(
                window.update(cx, |s, _, _| s.calendar_ui.feedback
                    && !s.calendar_ui.providers
                    && s.calendar_ui.progress.bounds() == progress)?,
                "audio access remains disabled"
            );
            key(cx, window, "escape").await?;
        }
        ensure!(
            window.update(cx, |s, _, _| s.popup.is_none())?,
            "setup closed {task}"
        );
    }
    cx.background_executor().timer(settle).await;
    let p = window.update(cx, |s, _, _| s.calendar_ui.dismiss.bounds().center())?;
    hover_at(cx, window, p.x.into(), p.y.into()).await?;
    pointer(cx, window, p, p).await?;
    ensure!(
        window
            .update(cx, |s, _, _| Workspace::read(&s.file))??
            .hide_setup,
        "persist checklist dismissal"
    );
    window.update(cx, |s, _, cx| {
        s.workspace.navigation = navigation;
        s.save(cx);
    })?;
    Ok(())
}

async fn exercise_help(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::{Popup, reference::*};
    use gpui::{point, px};
    let pixel = window.update(cx, |_, w, _| px(1. / w.scale_factor() + 0.001))?;
    let near = |a: gpui::Pixels, b: gpui::Pixels| (a - b).abs() <= pixel;
    let settle = Duration::from_millis(300);
    window.update(cx, |s, w, cx| {
        s.create(false, w, cx);
        s.panel.expanded = true;
        s.panel.customize = false;
        s.focus_field(1, 0, w, cx);
        s.save(cx)
    })?;
    cx.background_executor().timer(settle).await;
    let (trigger, previous) =
        window.update(cx, |s, w, cx| (s.help.trigger.bounds(), w.focused(cx)))?;
    pointer(cx, window, trigger.center(), trigger.center()).await?;
    cx.background_executor().timer(settle).await;
    let (menu, more) =
        window.update(cx, |s, _, _| (s.help.panel.bounds(), s.help.more.bounds()))?;
    ensure!(
        near(menu.size.width, px(HELP_W))
            && menu.size.height >= px(HELP_FEED_H + 2. * MENU_ROW)
            && near(trigger.left(), menu.left())
            && near(trigger.top() - menu.bottom(), px(HELP_GAP)),
        "help popup geometry {menu:?} vs {trigger:?}"
    );
    if std::env::var_os("NORI_TEST_PREVIEW").is_some() {
        window.update(cx, |_, w, _| -> Result<()> {
            w.render_to_image()?.save("target/phoenix-news.png")?;
            Ok(())
        })??;
    }
    hover_at(cx, window, more.center().x.into(), more.center().y.into()).await?;
    cx.background_executor()
        .timer(Duration::from_millis(450))
        .await;
    let (child, sub) = window.update(cx, |s, _, _| (s.help.child, s.help.branch.bounds()))?;
    ensure!(
        child && near(sub.left(), menu.right()) && sub.size.width >= px(HELP_MIN) - pixel,
        "hover More {child} {menu:?} {sub:?}"
    );
    key(cx, window, "escape").await?;
    ensure!(
        window.update(cx, |s, _, _| s.popup == Some(Popup::Help)
            && !s.help.child
            && s.help.selected == Some(1))?,
        "escape from More"
    );
    key(cx, window, "right").await?;
    key(cx, window, "enter").await?;
    cx.background_executor().timer(settle).await;
    if std::env::var_os("NORI_TEST_PREVIEW").is_some() {
        window.update(cx, |_, w, _| -> Result<()> {
            w.render_to_image()?.save("target/phoenix-keys.png")?;
            Ok(())
        })??;
    }
    let (modal, open, count, overflow, size) = window.update(cx, |s, w, _| {
        let b = &s.help.browser;
        (
            b.modal.bounds(),
            s.popup == Some(Popup::Shortcuts),
            b.count,
            b.overflow.bounds(),
            w.viewport_size(),
        )
    })?;
    ensure!(
        open && count == 100
            && near(
                modal.size.width,
                px(KEY_WIDTH).min(size.width - px(KEY_GUTTER))
            )
            && near(
                modal.size.height,
                px(KEY_HEIGHT).min(size.height - px(KEY_GUTTER + TAB_HEIGHT))
            )
            && near(modal.center().x, size.width / 2.)
            && near(overflow.size.height, px(KEY_PILL_H)),
        "shortcut catalog {open} {count} {modal:?} {overflow:?}"
    );
    let p = overflow.center();
    pointer(cx, window, p, p).await?;
    cx.background_executor().timer(settle).await;
    let category = window.update(cx, |s, _, _| {
        let b = &s.help.browser;
        if b.open && b.popup.bounds().size.width >= px(HELP_MIN) - pixel {
            b.choices.first().copied()
        } else {
            None
        }
    })?;
    ensure!(category.is_some(), "more categories");
    key(cx, window, "down").await?;
    key(cx, window, "enter").await?;
    cx.background_executor().timer(settle).await;
    let (active, y) = window.update(cx, |s, _, _| {
        (s.help.browser.active, s.help.browser.list.offset().y)
    })?;
    ensure!(
        Some(active) == category && y < px(0.),
        "category jump {active} {category:?} {y:?}"
    );
    let p = window.update(cx, |s, _, _| s.help.browser.search.bounds().center())?;
    pointer(cx, window, p, p).await?;
    cx.background_executor().timer(settle).await;
    let state = window.update(cx, |s, w, cx| {
        use gpui::Focusable;
        let b = &s.help.browser;
        (
            s.popup == Some(Popup::Shortcuts),
            b.searching,
            s.query.read(cx).focus_handle(cx).is_focused(w),
            b.clear.bounds(),
            b.search.bounds(),
        )
    })?;
    ensure!(
        state.0 && state.1 && state.2,
        "shortcut search did not receive focus {state:?} {p:?}"
    );
    for ch in ["/", "e", "m", "o", "j", "i"] {
        key(cx, window, ch).await?;
    }
    let (q, count, active) = window.update(cx, |s, _, cx| {
        (
            s.query.read(cx).content.to_string(),
            s.help.browser.count,
            s.help.browser.active,
        )
    })?;
    ensure!(
        q == "/emoji" && count == 1 && active == 6,
        "filter shortcuts {q} {count} {active}"
    );
    key(cx, window, "z").await?;
    ensure!(
        window.update(cx, |s, _, _| s.help.browser.count == 0)?,
        "no shortcut results"
    );
    let p = window.update(cx, |s, _, _| s.help.browser.clear.bounds().center())?;
    pointer(cx, window, p, p).await?;
    cx.background_executor().timer(settle).await;
    ensure!(
        window.update(cx, |s, _, _| s.help.browser.count == 100
            && !s.help.browser.searching)?,
        "clear shortcut search"
    );
    key(cx, window, "escape").await?;
    ensure!(
        window.update(cx, |s, w, cx| s.popup.is_none()
            && w.focused(cx) == previous)?,
        "help restores focus"
    );
    key(cx, window, "ctrl-alt-/").await?;
    cx.background_executor().timer(settle).await;
    ensure!(
        window.update(cx, |s, _, _| s.popup == Some(Popup::Shortcuts))?,
        "desktop shortcut"
    );
    let outside = point(px(4.), modal.center().y);
    pointer(cx, window, outside, outside).await?;
    ensure!(
        window.update(cx, |s, _, _| s.popup.is_none())?,
        "outside dismiss"
    );
    Ok(())
}

fn check_page_emoji(s: &Nori, w: &gpui::Window) -> Result<()> {
    use crate::reference::PAGE_EMOJI;
    use gpui::px;
    let slot = s.header.icon.bounds();
    let dpi = w.scale_factor();
    let scene = w.painted_frame().0;
    let image = scene
        .polychrome_sprites
        .iter()
        .find(|sprite| {
            sprite
                .bounds
                .map(|x| px(x.0 / dpi))
                .contains(&slot.center())
        })
        .ok_or_else(|| anyhow::anyhow!("no page emoji in the GPUI scene"))?;
    let b = image.bounds;
    let size = image.tile.bounds.size;
    ensure!(
        b.size.width.0 == size.width.0 as f32
            && b.size.height.0 == size.height.0 as f32
            && size.width == size.height
            && (b.size.width.0 - PAGE_EMOJI * dpi).abs() <= 1.,
        "emoji texture {size:?} resampled into {b:?}"
    );
    let center = b.map(|x| px(x.0 / dpi)).center();
    ensure!(
        (center.x - slot.center().x).abs() <= px(0.51 / dpi)
            && (center.y - slot.center().y).abs() <= px(0.51 / dpi),
        "emoji painted off center"
    );
    let backing = scene.quads.iter().find(|q| {
        let bounds = q.bounds.map(|x| px(x.0 / dpi));
        bounds.contains(&center)
            && bounds.size.width < px(2. * PAGE_EMOJI)
            && bounds.size.height < px(2. * PAGE_EMOJI)
            && q.background.as_solid().is_some_and(|c| c.a > 0.)
    });
    ensure!(backing.is_none(), "unexpected hover fill behind page emoji");
    Ok(())
}

async fn exercise_tab_strip(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::{Tab, reference::*, theme::Theme};
    use gpui::{PlatformInput, ScrollDelta, ScrollEvent, point, px};
    let settle = Duration::from_millis(245);
    let (saved, active, theme) = window.update(cx, |s, w, cx| {
        let saved = std::mem::take(&mut s.tabs);
        let state = (saved, s.active, s.workspace.preferences.theme);
        let id = s.workspace.add_child(
            state.0[state.1].id,
            None,
            "A long title for checking the desktop tab strip".into(),
        );
        s.tabs = (0..5)
            .map(|i| Tab {
                id,
                pinned: i == 0,
                ..Default::default()
            })
            .collect();
        s.active = 1;
        s.workspace.preferences.theme = Theme::Dark;
        s.activate(w, cx);
        state
    })?;
    cx.background_executor().timer(settle).await;
    let close = window.update(cx, |s, w, _| -> Result<_> {
        let bounds = |i: usize| s.tabs[i].ui.bounds.bounds();
        let tol = px(1.1 / w.scale_factor());
        let fades = |i: usize| {
            w.painted_quads()
                .iter()
                .filter_map(|q| {
                    let b = q.bounds.map(|v| px(v.0 / w.scale_factor()));
                    (q.background.as_solid().is_none()
                        && bounds(i).contains(&b.center())
                        && (b.size.width - px(TITLE_FADE)).abs() <= tol)
                        .then_some(b)
                })
                .collect::<Vec<_>>()
        };
        let list = s.list_scroll.bounds();
        ensure!(
            (list.right() + px(15.) - px(s.panel.width)).abs() <= tol
                && s.list_scroll.max_offset().x == px(0.),
            "long page title expanded the sidebar {list:?} past {} (overflow {:?})",
            s.panel.width,
            s.list_scroll.max_offset()
        );
        let inactive = bounds(2);
        let title = fades(2);
        ensure!(
            title.len() == 1
                && (title[0].right() + px(PAD_MAX) - inactive.right()).abs() <= tol
                && (title[0].top() - inactive.top() - px(6.)).abs() <= tol
                && fades(1).is_empty(),
            "title gradient {title:?} on {inactive:?}, active {:?}",
            fades(1)
        );
        ensure!(
            (bounds(0).size.width - px(TAB_PIN)).abs() <= tol && fades(0).len() == 1,
            "pinned tab without an icon lost its label {:?}",
            bounds(0)
        );
        ensure!(
            (bounds(1).size.height - px(TAB_HEIGHT)).abs() <= tol,
            "tab height {:?}",
            bounds(1)
        );
        Ok(point(
            inactive.right() - px(TAB_CLOSE_INSET + CLOSE_AREA / 2.),
            inactive.center().y,
        ))
    })??;
    hover_at(cx, window, close.x.into(), close.y.into()).await?;
    cx.background_executor().timer(settle).await;
    window.update(cx, |s, w, _| -> Result<()> {
        let tab = s.tabs[2].ui.bounds.bounds();
        let fade = w.painted_quads().iter().find_map(|q| {
            let b = q.bounds.map(|v| px(v.0 / w.scale_factor()));
            (q.background.as_solid().is_none()
                && tab.contains(&b.center())
                && (b.size.width - px(CLOSE_FADE)).abs() <= px(1.))
            .then_some(b)
        });
        ensure!(
            fade.is_some_and(
                |b| (tab.right() - b.right() - px(CLOSE_AREA + TAB_CLOSE_INSET)).abs() <= px(1.2)
            ),
            "tab close gradient {fade:?}, tab {tab:?}"
        );
        if std::env::var_os("NORI_TEST_PREVIEW").is_some() {
            w.render_to_image()?.save("target/tab-strip.png")?;
        }
        Ok(())
    })??;
    pointer(cx, window, close, close).await?;
    window.update(cx, |s, _, cx| -> Result<()> {
        ensure!(
            s.active == 1 && s.tabs.len() == 4,
            "closing inactive tab changed selection"
        );
        s.tab_drag = Some((3, 1));
        s.workspace.preferences.theme = Theme::Light;
        cx.notify();
        Ok(())
    })??;
    cx.background_executor().timer(settle).await;
    window.update(cx, |s, w, cx| -> Result<()> {
        let shared = s.tabs[1].ui.bounds.bounds().left();
        let parts = w
            .painted_quads()
            .iter()
            .filter(|q| {
                q.background.as_solid() == Some(gpui::Hsla::from(gpui::rgba(TAB_DROP_COLOR)))
            })
            .map(|q| q.bounds.map(|x| px(x.0 / w.scale_factor())))
            .collect::<Vec<_>>();
        ensure!(
            parts.len() == 2
                && parts
                    .iter()
                    .all(|b| (b.size.width - px(TAB_DROP_HALF)).abs() < px(1.)
                        && (b.left() - shared).abs().min((b.right() - shared).abs()) < px(1.)),
            "shared tab drag marker {parts:?} at {shared:?}"
        );
        s.tab_drag = None;
        let id = s.id();
        s.tabs.extend((0..60).map(|_| Tab {
            id,
            ..Default::default()
        }));
        s.tab_scroll.set_offset(point(px(0.), px(0.)));
        cx.notify();
        Ok(())
    })??;
    cx.background_executor().timer(settle).await;
    let strip = window.update(cx, |s, _, _| s.tab_scroll.bounds())?;
    for (delta, expected) in [
        (
            ScrollDelta::Pixels(point(px(0.), px(-TAB_WHEEL_THRESHOLD))),
            0.,
        ),
        (ScrollDelta::Pixels(point(px(0.), px(-125.))), -125.),
        (ScrollDelta::Lines(point(0., 3.)), -5.),
        (ScrollDelta::Pixels(point(px(-25.), px(0.))), -30.),
    ] {
        cx.update_window(window.into(), |_, w, cx| {
            w.dispatch_event(
                PlatformInput::Scroll(ScrollEvent {
                    position: strip.center(),
                    delta,
                    ..Default::default()
                }),
                cx,
            )
        })?;
        cx.background_executor()
            .timer(Duration::from_millis(110))
            .await;
        let x = window.update(cx, |s, _, _| s.tab_scroll.offset().x)?;
        ensure!(
            (x - px(expected)).abs() <= px(1.),
            "wheel {delta:?} translated to {x:?}, expected {expected}"
        );
    }
    window.update(cx, |s, w, cx| s.select_tab(s.tabs.len() - 1, w, cx))?;
    cx.background_executor().timer(settle).await;
    window.update(cx, |s, w, cx| -> Result<()> {
        let selected = s.tabs[s.active].ui.bounds.bounds();
        ensure!(
            strip.contains(&selected.center()) && selected.right() <= strip.right() + px(1.),
            "offscreen selection {selected:?} in {strip:?}"
        );
        s.tabs = saved;
        s.active = active;
        s.workspace.preferences.theme = theme;
        s.activate(w, cx);
        Ok(())
    })??;
    Ok(())
}

async fn exercise_tasks(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::{Block, Kind, reference::*, selection::Selection};
    use gpui::{point, px};
    window.update(cx, |s, w, cx| {
        s.create(false, w, cx);
        let p = s.page_mut();
        p.title = "Before the walk".into();
        p.icon.clear();
        p.blocks = [
            (Kind::Todo(false), "Check the trail conditions"),
            (Kind::Todo(true), "Download the route"),
            (Kind::Text, "Pack the day bag"),
            (Kind::Todo(false), "Fill the water bottles"),
            (Kind::Todo(false), "Bring a notebook"),
        ]
        .into_iter()
        .map(|(kind, text)| Block {
            kind,
            text: text.into(),
            ..Default::default()
        })
        .collect();
        s.rebuild(w, cx);
        s.focus_field(1, 0, w, cx);
        s.save(cx);
    })?;
    cx.background_executor()
        .timer(Duration::from_millis(240))
        .await;
    let pos = window.update(cx, |s, w, cx| -> Result<_> {
        let line = s.fields[1].read(cx).text_bounds().unwrap();
        let center = point(
            line.left() - px(WRAPPER_PAD_X + LIST_COLUMN / 2.),
            line.center().y,
        );
        if std::env::var_os("NORI_TEST_PREVIEW").is_some() {
            w.render_to_image()?.save("target/task-layout.png")?;
        }
        s.set_selection(
            Selection {
                anchor: (1, 0),
                head: (4, s.page().blocks[3].text.len()),
            },
            w,
            cx,
        );
        Ok(center)
    })??;
    let states = |s: &Nori| {
        s.page()
            .blocks
            .iter()
            .filter_map(|b| {
                if let Kind::Todo(done) = b.kind {
                    Some(done)
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
    };
    pointer(cx, window, pos, pos).await?;
    let actual = window.update(cx, |s, _, _| states(s))?;
    ensure!(
        actual == [true, true, true, false],
        "selected task click {actual:?}"
    );
    key(cx, window, "ctrl-z").await?;
    ensure!(
        window.update(cx, |s, _, _| states(s))? == [false, true, false, false],
        "single transaction task undo"
    );
    window.update(cx, |s, w, cx| {
        s.clear_selection(cx);
        s.focus_field(5, 0, w, cx);
    })?;
    key(cx, window, "ctrl-enter").await?;
    ensure!(
        window.update(cx, |s, _, _| states(s))? == [false, true, false, true],
        "keyboard task toggle"
    );
    window.update(cx, |s, w, cx| {
        s.page_mut().locked = true;
        s.focus.focus(w, cx);
        cx.notify();
    })?;
    cx.background_executor()
        .timer(Duration::from_millis(140))
        .await;
    pointer(cx, window, pos, pos).await?;
    ensure!(
        window.update(cx, |s, _, _| states(s))? == [false, true, false, true],
        "locked task changed"
    );
    window.update(cx, |s, _, cx| {
        s.page_mut().locked = false;
        cx.notify();
    })?;
    Ok(())
}

async fn exercise_quote(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::{Block, Kind, block::Color, list::BlockStyle, reference::*};
    use gpui::px;
    let original = window.update(cx, |s, w, cx| {
        s.create(false, w, cx);
        s.workspace.large_quotes = false;
        s.page_mut().blocks = vec![Block::default(), Block::default(), Block::default()].into();
        s.rebuild(w, cx);
        s.focus_field(1, 0, w, cx);
        s.save(cx);
        w.content_zoom()
    })?;
    for k in [
        "/", "q", "u", "o", "t", "e", "enter", "a", "ctrl-/", "down", "down", "enter", "down",
        "enter",
    ] {
        key(cx, window, k).await?;
    }
    window.update(cx, |s, w, cx| -> Result<()> {
        ensure!(
            s.page().blocks[0].kind == Kind::Quote
                && s.page().blocks[0].style == BlockStyle::Large
                && s.workspace.large_quotes,
            "quote menu preference"
        );
        s.focus_field(2, 0, w, cx);
        Ok(())
    })??;
    for k in ["/", "q", "u", "o", "t", "e", "enter", "-", "space", "b"] {
        key(cx, window, k).await?;
    }
    window.update(cx, |s, w, cx| -> Result<()> {
        let p = s.page();
        ensure!(
            p.hidden_title(1)
                && p.blocks[1].style == BlockStyle::Large
                && p.blocks[2].kind == Kind::Bullet
                && p.blocks[2].level == 1
                && p.blocks[2].text == "b"
                && s.focused_field(w, cx) == Some(3),
            "quote shortcut {:?}",
            p.blocks
                .iter()
                .map(|b| (b.kind, b.level, &b.text))
                .collect::<Vec<_>>()
        );
        ensure!(
            Workspace::read(&s.file)?.large_quotes,
            "preference was lost on disk"
        );
        s.focus_field(3, 0, w, cx);
        Ok(())
    })??;
    key(cx, window, "up").await?;
    ensure!(
        window.update(cx, |s, w, cx| s.focused_field(w, cx) == Some(1))?,
        "Up entered a hidden quote title"
    );
    window.update(cx, |s, w, cx| {
        s.workspace.large_quotes = false;
        let p = s.page_mut();
        p.title = "Notes from the trail".into();
        p.icon.clear();
        p.blocks = [
            (
                Kind::Text,
                0,
                "At daybreak, the valley was still in shadow.",
            ),
            (
                Kind::Quote,
                0,
                "The trail follows the river for the first mile.",
            ),
            (
                Kind::Text,
                1,
                "Stay on the west bank until you reach the footbridge.",
            ),
            (Kind::Quote, 1, "The old crossing is closed."),
            (Kind::Callout, 2, "Follow the blue markers past the bend."),
            (Kind::Text, 0, "We reached the ridge just before noon."),
            (Kind::Callout, 0, ""),
            (Kind::Quote, 1, ""),
            (Kind::Text, 2, "Leave the gate as you found it."),
        ]
        .into_iter()
        .map(|(kind, level, text)| Block {
            kind,
            level,
            text: text.into(),
            ..Default::default()
        })
        .collect();
        p.blocks[1].style = BlockStyle::Large;
        p.blocks[3].color = Color::named("Blue text");
        p.blocks[4].color = Color::named("Blue background");
        s.save(cx);
        s.rebuild(w, cx);
        s.focus.focus(w, cx);
    })?;
    for zoom in [1., 0.8, 1.1] {
        window.update(cx, |_, w, cx| {
            w.set_content_zoom(zoom);
            cx.notify();
        })?;
        cx.background_executor()
            .timer(Duration::from_millis(320))
            .await;
        window.update(cx, |s, w, cx| -> Result<()> {
            let bounds = |i: usize| s.fields[i].read(cx).text_bounds().unwrap();
            let tol = px(2.1 / w.scale_factor());
            let step = px(QUOTE_BORDER + QUOTE_GAP);
            ensure!(
                (bounds(2).left() - bounds(1).left() - step).abs() <= tol
                    && (bounds(3).left() - bounds(2).left()).abs() <= tol
                    && (bounds(4).left() - bounds(3).left() - step).abs() <= tol
                    && (bounds(6).left() - bounds(1).left()).abs() <= tol,
                "quote offsets at {zoom} {:?}",
                (1..=6).map(bounds).collect::<Vec<_>>()
            );
            ensure!(
                bounds(2).size.height > bounds(1).size.height
                    && (bounds(2).size.height - bounds(3).size.height).abs() <= tol,
                "large quote typography"
            );
            let edge = WRAPPER_PAD_Y + CALLOUT_PADDING + CALLOUT_BORDER;
            ensure!(
                s.editor_state.frame_ends.get(&4).is_some_and(|ends| ends
                    == &[
                        (1, BLOCK_PAD_Y),
                        (3, 2. * BLOCK_PAD_Y),
                        (4, 2. * BLOCK_PAD_Y + edge)
                    ]),
                "mixed frame bottom edges"
            );
            let bar_x = bounds(1).left() - px(BLOCK_PAD_X);
            let mut bars = w
                .painted_quads()
                .iter()
                .map(|q| q.bounds.map(|n| px(n.0 / w.scale_factor())))
                .filter(|b| {
                    (b.left() - bar_x).abs() <= tol
                        && (b.size.width - px(QUOTE_BORDER)).abs() <= tol
                        && b.size.height > px(10.)
                        && b.top() >= bounds(2).top() - tol
                        && b.bottom() < bounds(6).top()
                })
                .collect::<Vec<_>>();
            bars.sort_by(|a, b| a.top().partial_cmp(&b.top()).unwrap());
            ensure!(
                bars.len() == 4
                    && bars
                        .windows(2)
                        .all(|p| (p[0].bottom() - p[1].top()).abs() <= tol),
                "quote bar continuity at {zoom} {bars:?}"
            );
            if zoom == 1. && std::env::var_os("NORI_TEST_PREVIEW").is_some() {
                w.render_to_image()?.save("target/quote-layout.png")?;
            }
            Ok(())
        })??;
    }
    window.update(cx, |_, w, cx| {
        w.set_content_zoom(original);
        cx.notify();
    })?;
    Ok(())
}

async fn exercise_callout_layout(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::{Block, Kind, block::Color, reference::*};
    use gpui::px;
    let original = window.update(cx, |s, w, cx| {
        let original = w.content_zoom();
        s.create(false, w, cx);
        let page = s.page_mut();
        page.title = "Field notes".into();
        page.icon.clear();
        page.blocks = [
            (
                Kind::Callout,
                0,
                "",
                Some(CALLOUT_DEFAULT_ICON),
                "Gray background",
            ),
            (Kind::Heading, 1, "Before the walk", None, ""),
            (
                Kind::Text,
                1,
                "Meet by the visitor center at sunrise.",
                None,
                "",
            ),
            (
                Kind::Callout,
                1,
                "Bring a pencil and a pocket notebook.",
                Some("\u{1f4dd}"),
                "Blue background",
            ),
            (
                Kind::Text,
                0,
                "Take the footbridge and turn left at the first fork.",
                None,
                "",
            ),
            (
                Kind::Callout,
                0,
                "The river trail closes at dusk.",
                Some(""),
                "Default background",
            ),
            (
                Kind::Callout,
                0,
                "Look for herons along the marsh.",
                Some("\u{1f426}"),
                "Green background",
            ),
        ]
        .into_iter()
        .map(|(kind, level, text, icon, color)| Block {
            kind,
            level,
            text: text.into(),
            callout_icon: icon.map(str::to_owned),
            color: Color::named(color),
            ..Default::default()
        })
        .collect();
        s.rebuild(w, cx);
        s.focus.focus(w, cx);
        s.save(cx);
        original
    })?;
    for zoom in [1., 1.1, 0.8] {
        window.update(cx, |_, w, cx| {
            w.set_content_zoom(zoom);
            cx.notify();
        })?;
        cx.background_executor()
            .timer(Duration::from_millis(350))
            .await;
        window.update(cx, |s, w, cx| -> Result<()> {
            let bounds = |idx: usize| s.fields[idx].read(cx).text_bounds().unwrap();
            let icon = |idx: usize| s.editor_state.callouts[&s.page().blocks[idx].key].bounds();
            let inset = px(CALLOUT_BORDER + CALLOUT_PADDING + BLOCK_PAD_X);
            let tol = px(2. / w.scale_factor());
            ensure!(
                (bounds(2).left() - bounds(3).left()).abs() <= tol
                    && (bounds(4).left() - bounds(3).left() - inset - px(CALLOUT_ICON)).abs()
                        <= tol
                    && (bounds(5).left() + inset - bounds(6).left()).abs() <= tol
                    && (bounds(7).left() - bounds(6).left() - px(CALLOUT_ICON)).abs() <= tol,
                "nested left edges at {zoom} {:?}",
                (2..=7).map(bounds).collect::<Vec<_>>()
            );
            ensure!(
                (icon(0).left() - icon(6).left()).abs() <= tol
                    && (icon(3).right() + px(BLOCK_PAD_X) - bounds(4).left()).abs() <= tol,
                "nested icon alignment at {zoom}"
            );
            if zoom == 1. && std::env::var_os("NORI_TEST_PREVIEW").is_some() {
                w.render_to_image()?.save("target/callout-layout.png")?;
            }
            Ok(())
        })??;
    }
    window.update(cx, |_, w, cx| {
        w.set_content_zoom(original);
        cx.notify();
    })?;
    cx.background_executor()
        .timer(Duration::from_millis(240))
        .await;
    exercise_callout_drag(cx, window).await
}

async fn exercise_callout_drag(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::{reference::*, tree::Placement};
    use gpui::{MouseButton, MouseMoveEvent, PlatformInput, point, px};
    let edge = px(WRAPPER_PAD_Y + CALLOUT_BORDER + CALLOUT_PADDING);
    let (start, inner, outer) = window.update(cx, |s, _, cx| {
        let line = s.fields[3].read(cx).text_bounds().unwrap();
        let tail = s.scroll.bounds_for_item(5).unwrap();
        let outer = point(tail.center().x, tail.bottom() - px(5.)) + s.scroll.offset();
        (
            point(line.left() - px(27.), line.center().y),
            outer - point(px(0.), edge),
            outer,
        )
    })?;
    start_block_drag(cx, window, start, inner).await?;
    for (target, inset) in [(3, edge), (0, px(0.))] {
        if target == 0 {
            cx.update_window(window.into(), |_, w, cx| {
                w.dispatch_event(
                    PlatformInput::MouseMove(MouseMoveEvent {
                        position: outer,
                        pressed_button: Some(MouseButton::Left),
                        ..Default::default()
                    }),
                    cx,
                )
            })?;
            cx.background_executor()
                .timer(Duration::from_millis(130))
                .await;
        }
        window.update(cx, |s, w, _| -> Result<()> {
            ensure!(
                s.editor_state.drop_line == Some((target, Placement::Below)),
                "wrong target for callout {target} {:?}",
                s.editor_state.drop_line
            );
            let ghost = s.effects.ghost.as_ref().unwrap().as_bytes(0).unwrap();
            let visible = ghost.as_chunks::<4>().0.iter().filter(|p| p[3] > 0).count();
            ensure!(visible > 100 && visible < ghost.len() / 8,
                "paragraph preview should contain text on transparent pixels, {visible} visible pixels");
            let row = s.scroll.bounds_for_item(target + 2).unwrap();
            let x = s.editor_state.callouts[&s.page().blocks[target].key]
                .bounds()
                .left()
                - px(CALLOUT_PADDING + CALLOUT_BORDER);
            let right = row.right() + s.scroll.offset().x;
            let y = outer.y + px(5.) - inset;
            let lines = w
                .painted_quads()
                .iter()
                .filter(|q| {
                    q.background.as_solid() == Some(gpui::Hsla::from(gpui::rgba(DROP_COLOR)))
                })
                .map(|q| q.bounds.map(|p| px(p.0 / w.scale_factor())))
                .collect::<Vec<_>>();
            let tol = px(2. / w.scale_factor());
            ensure!(
                lines.iter().any(|line| (line.left() - x).abs() <= tol
                    && (line.right() - right).abs() <= tol
                    && (line.top() - y).abs() <= tol
                    && (line.size.height - px(DROP_LINE)).abs() <= tol),
                "callout {target} marker {lines:?}, expected {x:?}..{right:?} at {y:?}"
            );
            Ok(())
        })??;
    }
    finish_block_drag(cx, window, outer).await?;
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[3].level == 0
            && s.page().blocks[3].text.starts_with("Meet by")
            && s.page().tree_end(0) == 3)?,
        "drop after outer callout must promote the nested paragraph"
    );
    // The last child can leave its own frame without dragging its parent's padding.
    let (start, end, height) = window.update(cx, |s, _, _| {
        let row = s.scroll.bounds_for_item(4).unwrap();
        let offset = s.scroll.offset();
        (
            point(
                row.left() + px(INSERT_SIZE + GRIP_WIDTH / 2.),
                row.top() + px(BLOCK_PAD_Y + GRIP_HEIGHT / 2.),
            ) + offset,
            point(row.center().x, row.bottom() - px(5.)) + offset,
            row.size.height - edge,
        )
    })?;
    start_block_drag(cx, window, start, end).await?;
    window.update(cx, |s, w, _| -> Result<()> {
        ensure!(
            s.editor_state.drop_line == Some((0, Placement::Below)),
            "last child can target parent"
        );
        let pixels = s.effects.ghost.as_ref().unwrap().as_bytes(0).unwrap();
        let visible = pixels
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[3] > 0)
            .count();
        ensure!(
            pixels[3] == 0 && visible > pixels.len() / 8,
            "nested callout should keep its own fill and transparent corners"
        );
        let h = s.effects.ghost.as_ref().unwrap().size(0).height.0 as f32;
        ensure!(
            (h - f32::from(height) * w.scale_factor()).abs() <= 2.,
            "nested preview {h} includes outer padding"
        );
        Ok(())
    })??;
    finish_block_drag(cx, window, end).await?;
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[2].level == 0
            && s.page().tree_end(0) == 2)?,
        "release last child outside its parent"
    );
    Ok(())
}

async fn exercise_callout(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::{Block, Kind, Popup, block::Color, reference::*};
    use gpui::{point, px};
    let settle = Duration::from_millis(280);
    let page_icon = window.update(cx, |s, w, cx| {
        s.create(false, w, cx);
        s.workspace.callout_defaults = Default::default();
        s.page_mut().icon = "\u{1f34e}".into();
        s.page_mut().blocks = vec![Block::default(), Block::default()].into();
        s.rebuild(w, cx);
        s.focus_field(1, 0, w, cx);
        s.save(cx);
        s.page().icon.clone()
    })?;
    for k in ["/", "c", "a", "l", "l", "o", "u", "t", "enter", "a"] {
        key(cx, window, k).await?;
    }
    cx.background_executor().timer(settle).await;
    let (id, icon) = window.update(cx, |s, w, cx| -> Result<_> {
        let row = &s.page().blocks[0];
        ensure!(
            row.kind == Kind::Callout && row.text == "a",
            "slash callout text '{}', {:?}",
            row.text,
            row.kind
        );
        ensure!(
            row.callout_symbol() == CALLOUT_DEFAULT_ICON
                && row.color == Color::named("Gray background"),
            "callout defaults"
        );
        let icon = s.editor_state.callouts[&row.key].bounds();
        let text = s.fields[1].read(cx).text_bounds().unwrap();
        let tol = px(1.2 / w.scale_factor());
        ensure!(
            (icon.size.width - px(CALLOUT_ICON)).abs() <= tol
                && (text.left() - icon.right() - px(BLOCK_PAD_X)).abs() <= tol
                && (text.top() - icon.top() - px(BLOCK_PAD_Y - CALLOUT_Y)).abs() <= tol,
            "icon/text geometry {icon:?} {text:?}"
        );
        Ok((row.key, icon))
    })??;
    pointer(cx, window, icon.center(), icon.center()).await?;
    cx.background_executor().timer(settle).await;
    window.update(cx, |s, w, _| -> Result<()> {
        let picker = s.header.picker.bounds();
        ensure!(
            s.popup == Some(Popup::CalloutIcon(id, false))
                && (picker.size.width - px(PAGE_PICK_W)).abs() < px(1.1),
            "callout picker {picker:?} at {:?}, viewport {:?}",
            icon,
            w.viewport_size()
        );
        Ok(())
    })??;
    for k in ["r", "o", "c", "k", "e", "t", "enter"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.popup.is_none()
            && s.page().icon == page_icon
            && s.page().blocks[0].callout_symbol() == "\u{1f680}")?,
        "selection changed wrong icon"
    );
    key(cx, window, "ctrl-z").await?;
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[0].callout_symbol()
            == CALLOUT_DEFAULT_ICON)?,
        "undo callout icon"
    );
    key(cx, window, "ctrl-shift-z").await?;
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[0].callout_symbol()
            == "\u{1f680}")?,
        "redo callout icon"
    );
    window.update(cx, |s, w, cx| s.focus_field(1, 1, w, cx))?;
    key(cx, window, "enter").await?;
    key(cx, window, "b").await?;
    cx.background_executor().timer(settle).await;
    window.update(cx, |s, w, cx| -> Result<()> {
        ensure!(
            s.page().blocks[1].text == "b" && s.page().blocks[1].level == 1,
            "Enter inside callout"
        );
        let first = s.fields[1].read(cx).text_bounds().unwrap();
        let child = s.fields[2].read(cx).text_bounds().unwrap();
        let after = s.fields[3].read(cx).text_bounds().unwrap();
        ensure!(
            (first.left() - child.left()).abs() < px(1.1)
                && (child.right() - first.right()).abs() < px(1.1)
                && after.left() < first.left(),
            "nested alignment {first:?} {child:?} {after:?}"
        );
        let fill = gpui::Hsla::from(crate::theme::rgb(
            s.page().blocks[0].color.unwrap().fill().unwrap(),
        ));
        for pos in [first.center(), child.center()] {
            ensure!(
                w.painted_quads().iter().any(|q| q
                    .bounds
                    .map(|x| px(x.0 / w.scale_factor()))
                    .contains(&pos)
                    && q.background.as_solid() == Some(fill)),
                "missing callout fill at {pos:?}"
            );
        }
        s.set_block_color(1, Color::named("Blue background").unwrap(), false, w, cx);
        s.apply_block_action(3, "Callout", w, cx);
        Ok(())
    })??;
    cx.background_executor().timer(settle).await;
    let edit = window.update(cx, |s, w, cx| -> Result<_> {
        let second = &s.page().blocks[2];
        ensure!(
            second.callout_symbol() == "\u{1f680}"
                && second.color == Color::named("Blue background"),
            "remember icon and color"
        );
        s.open_block_menu(0, point(px(200.), px(190.)), w, cx);
        Ok(CALLOUT_EDIT)
    })??;
    cx.background_executor().timer(settle).await;
    let action = window.update(cx, |s, _, cx| s.block_item_bounds(1, edit, cx).center())?;
    pointer(cx, window, action, action).await?;
    cx.background_executor().timer(settle).await;
    let remove = window.update(cx, |s, _, _| -> Result<_> {
        let bounds = s.header.picker.bounds();
        ensure!(
            s.popup == Some(Popup::CalloutIcon(id, true))
                && (bounds.size.height - px(CALLOUT_MENU_HEIGHT)).abs() < px(1.1),
            "menu picker {bounds:?}"
        );
        Ok(s.header.remove.bounds().center())
    })??;
    pointer(cx, window, remove, remove).await?;
    window.update(cx, |s, w, cx| -> Result<()> {
        ensure!(
            s.page().blocks[0].callout_symbol().is_empty() && s.page().icon == page_icon,
            "remove callout icon"
        );
        s.open_block_menu(0, point(px(200.), px(190.)), w, cx);
        let actions = s.block_options(1, cx);
        ensure!(
            actions.contains(&CALLOUT_ADD) && !actions.contains(&CALLOUT_EDIT),
            "add icon menu {actions:?}"
        );
        s.popup = None;
        s.page_mut().blocks.push(Block {
            kind: Kind::Callout,
            ..Default::default()
        });
        s.save(cx);
        s.rebuild(w, cx);
        let saved = Workspace::read(&s.file)?;
        let blocks = &saved.pages[s.id()].blocks;
        ensure!(
            blocks[0].callout_symbol().is_empty()
                && blocks[2].callout_symbol() == "\u{1f680}"
                && blocks[3].callout_symbol().is_empty()
                && blocks[3].color == Color::named("Blue background"),
            "saved callout defaults"
        );
        s.page_mut().blocks[0].callout_icon = Some(CALLOUT_DEFAULT_ICON.into());
        s.page_mut().blocks[1].kind = Kind::Heading;
        s.save(cx);
        s.rebuild(w, cx);
        s.focus_field(1, 1, w, cx);
        Ok(())
    })??;
    cx.background_executor().timer(settle).await;
    ensure!(
        window.update(cx, |s, w, cx| s.focused_field(w, cx) == Some(1)
            && s.page().blocks[0].text == "a")?,
        "callout title before deletion"
    );
    key(cx, window, "backspace").await?;
    for (small, offset) in [(false, CALLOUT_H1), (true, CALLOUT_H1_SMALL)] {
        window.update(cx, |s, _, cx| {
            s.page_mut().small = small;
            cx.notify();
        })?;
        cx.background_executor().timer(settle).await;
        let center = window.update(cx, |s, w, cx| -> Result<_> {
            ensure!(
                s.page().hidden_title(0) && s.focused_field(w, cx) == Some(2),
                "cleared title did not focus first child (small={small}) {:?}",
                s.focused_field(w, cx)
            );
            let icon = s.editor_state.callouts[&id].bounds();
            let heading = s.fields[2].read(cx).text_bounds().unwrap();
            let top = s.scroll.bounds_for_item(3).unwrap().top() + s.scroll.offset().y;
            ensure!(
                (heading.left() - icon.right() - px(BLOCK_PAD_X)).abs() <= px(1.1)
                    && (icon.top() - top - px(offset)).abs() <= px(1.1),
                "heading icon alignment {small} {icon:?} {heading:?} at {top:?}"
            );
            Ok(icon.center())
        })??;
        pointer(cx, window, center, center).await?;
        cx.background_executor().timer(settle).await;
        ensure!(
            window.update(cx, |s, _, _| s.popup == Some(Popup::CalloutIcon(id, false)))?,
            "first child covered callout icon"
        );
        key(cx, window, "escape").await?;
    }
    key(cx, window, "up").await?;
    ensure!(
        window.update(cx, |s, w, cx| s.focused_field(w, cx))? == Some(0),
        "Up landed in an invisible callout title"
    );
    key(cx, window, "down").await?;
    window.update(cx, |s, w, cx| -> Result<()> {
        ensure!(
            s.focused_field(w, cx) == Some(2),
            "Down missed first callout child"
        );
        s.page_mut().small = false;
        Ok(())
    })??;
    Ok(())
}

async fn exercise_zoom(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::{Popup, Tab};
    use gpui::{
        MouseDownEvent, MouseMoveEvent, MouseUpEvent, PlatformInput, ScrollDelta, ScrollEvent,
        point, px,
    };
    let (size, scale) = window.update(cx, |s, w, cx| {
        s.create(false, w, cx);
        s.page_mut().icon = "\u{1f680}".into();
        s.save(cx);
        s.focus_field(1, 0, w, cx);
        (w.viewport_size(), w.scale_factor())
    })?;
    key(cx, window, "ctrl-=").await?;
    let other = window
        .update(cx, |s, w, cx| -> Result<_> {
            ensure!(
                w.content_zoom() == 1.1 && (w.scale_factor() - scale * 1.1).abs() < 0.001,
                "zoom with editor focus {}",
                w.content_zoom()
            );
            ensure!(
                (w.viewport_size().width * 1.1 - size.width).abs() < px(0.01),
                "logical viewport"
            );
            ensure!(
                Workspace::read(&s.file)?.preferences.zoom.factor() == 1.1,
                "saved desktop zoom"
            );
            Ok(open_desktop(
                s.shared.clone(),
                s.file.clone(),
                Some(Tab::default_page(&s.workspace)),
                cx,
            ))
        })??
        .await?;
    ensure!(
        other.update(cx, |_, w, _| w.content_zoom())? == 1.1,
        "initial secondary scale"
    );
    key(cx, other, "ctrl-shift-=").await?;
    ensure!(
        window.update(cx, |_, w, _| w.content_zoom())? == 1.2,
        "shared desktop zoom"
    );
    other.update(cx, |_, w, _| w.remove_window())?;
    window.update(cx, |_, w, cx| w.bounds_changed(cx))?;
    cx.background_executor()
        .timer(Duration::from_millis(220))
        .await;
    let target = window.update(cx, |s, w, _| -> Result<_> {
        ensure!(
            (w.viewport_size().height * 1.2 - size.height).abs() < px(0.01),
            "resize preserves zoom"
        );
        Ok(s.app_menu.trigger.bounds().center())
    })??;
    let position = target * 1.2;
    for event in [
        PlatformInput::MouseMove(MouseMoveEvent {
            position,
            ..Default::default()
        }),
        PlatformInput::MouseDown(MouseDownEvent {
            position,
            button: gpui::MouseButton::Left,
            click_count: 1,
            ..Default::default()
        }),
        PlatformInput::MouseUp(MouseUpEvent {
            position,
            button: gpui::MouseButton::Left,
            click_count: 1,
            ..Default::default()
        }),
    ] {
        cx.update_window(window.into(), |_, w, cx| {
            w.dispatch_platform_input(event, cx)
        })?;
        cx.background_executor()
            .timer(Duration::from_millis(70))
            .await;
    }
    ensure!(
        window.update(cx, |s, w, _| s.popup == Some(Popup::AppMenu)
            && (w.mouse_position().y - target.y).abs() < px(0.01))?,
        "scaled hit test {target:?}"
    );
    key(cx, window, "escape").await?;
    for k in ["f10", "down", "down", "right", "down", "down", "enter"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, w, _| s.popup.is_none() && w.content_zoom() == 1.3)?,
        "View > Zoom In"
    );
    cx.update_window(window.into(), |_, w, cx| {
        w.dispatch_platform_input(
            PlatformInput::Scroll(ScrollEvent {
                position,
                modifiers: gpui::Modifiers {
                    control: true,
                    ..Default::default()
                },
                delta: ScrollDelta::Lines(point(0., -1.)),
                ..Default::default()
            }),
            cx,
        )
    })?;
    ensure!(
        window.update(cx, |_, w, _| w.content_zoom() == 1.2)?,
        "ctrl wheel"
    );
    key(cx, window, "ctrl--").await?;
    ensure!(
        window.update(cx, |_, w, _| w.content_zoom() == 1.1)?,
        "ctrl minus"
    );
    let center = window.update(cx, |s, _, _| s.header.icon.bounds().center())?;
    hover_at(cx, window, center.x.into(), center.y.into()).await?;
    let settle = Duration::from_millis(360);
    cx.background_executor().timer(settle).await;
    window.update(cx, |s, w, _| check_page_emoji(s, w))??;
    key(cx, window, "ctrl-p").await?;
    cx.background_executor().timer(settle).await;
    let crop = window.update(cx, |s, _, _| {
        s.effects.panel.as_ref().map(|(area, _)| *area)
    })?;
    ensure!(crop.is_some(), "search opened with a backdrop");
    key(cx, window, "ctrl-=").await?;
    cx.background_executor().timer(settle).await;
    window.update(cx, |s, w, _| -> Result<()> {
        let top = 44. / 1.2; // ceil(36 * 1.2) platform pixels
        let viewport = w.viewport_size();
        let expected = top + (f32::from(viewport.height) - top) * 0.09;
        let results = s.effects.search.bounds();
        ensure!(
            s.popup == Some(Popup::Search)
                && (results.top() - px(expected)).abs() <= px(1. / w.scale_factor())
                && (results.center().x - viewport.width / 2.).abs() <= px(1. / w.scale_factor()),
            "zoomed search {results:?}"
        );
        ensure!(
            s.effects
                .panel
                .as_ref()
                .is_some_and(|(area, _)| Some(*area) != crop),
            "stale backdrop crop after zoom"
        );
        Ok(())
    })??;
    key(cx, window, "escape").await?;
    for limit in [0.5, 4.9] {
        window.update(cx, |s, w, cx| {
            s.workspace.preferences.zoom =
                s.workspace
                    .preferences
                    .zoom
                    .step(if limit < 1. { -100 } else { 100 });
            s.sync_zoom(w);
            cx.notify();
        })?;
        cx.background_executor()
            .timer(Duration::from_millis(360))
            .await;
        ensure!(
            window.update(cx, |s, w, _| {
                let viewport = w.viewport_size();
                let editor = f32::from(viewport.width) - s.panel.reserved;
                (viewport.width * limit - size.width).abs() < px(0.01)
                    && editor > 0.
                    && s.tab_scroll.bounds().size.width > px(0.)
                    && (viewport.width >= px(s.panel.width) || s.panel.reserved == 0.)
            })?,
            "zoom limit {limit}"
        );
    }
    key(cx, window, "ctrl-0").await?;
    ensure!(
        window.update(cx, |s, w, cx| w.viewport_size() == size
            && w.scale_factor() == scale
            && s.shared.read(cx).preferences.zoom.factor() == 1.)?,
        "reset"
    );
    Ok(())
}

async fn exercise_application(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::{Popup, reference::*};
    use gpui::px;
    let settle = Duration::from_millis(330);
    let pixel = window.update(cx, |_, w, _| px(1. / w.scale_factor() + 0.001))?;
    window.update(cx, |s, w, cx| {
        s.workspace.hide_beta = false;
        s.create(false, w, cx);
        s.panel.expanded = true;
        s.panel.customize = false;
        s.focus_field(1, 0, w, cx);
        s.save(cx);
    })?;
    cx.background_executor().timer(settle).await;
    let (left, right, dismiss) = window.update(cx, |s, w, _| -> Result<_> {
        let [left, right] = s.app_menu.arrows.each_ref().map(|h| h.bounds());
        let beta = s.app_menu.beta.bounds();
        let close = s.app_menu.beta_close.bounds();
        ensure!(
            (left.size.width - px(TAB_CONTROL)).abs() <= pixel
                && (right.left() - left.right() - px(TAB_NAV_GAP)).abs() <= pixel,
            "desktop nav {left:?} {right:?}"
        );
        ensure!(
            (beta.size.height - px(BETA_H)).abs() <= pixel
                && (beta.right() + px(TAB_CAPTION_WIDTH) - w.viewport_size().width).abs() <= pixel
                && (close.size.width - px(BETA_GLYPH)).abs() <= pixel,
            "desktop CTA {beta:?} {close:?}"
        );
        Ok((left.center(), right.center(), close.center()))
    })??;
    let current = window.update(cx, |s, _, _| s.id())?;
    pointer(cx, window, left, left).await?;
    ensure!(
        window.update(cx, |s, _, _| s.id() != current)?,
        "back arrow"
    );
    pointer(cx, window, right, right).await?;
    ensure!(
        window.update(cx, |s, _, _| s.id() == current)?,
        "forward arrow"
    );
    let (count, active, previous) = window.update(cx, |s, _, _| {
        let t = &mut s.tabs[s.active];
        let previous = *t.back.last().unwrap();
        t.back.splice(0..0, std::iter::repeat_n(previous, 12));
        (s.tabs.len(), s.active, previous)
    })?;
    pointer_button(
        cx,
        window,
        left,
        left,
        Default::default(),
        1,
        gpui::MouseButton::Right,
    )
    .await?;
    cx.background_executor().timer(settle).await;
    window.update(cx, |s, w, _| -> Result<()> {
        let menu = s.results_scroll.bounds();
        ensure!(
            s.popup == Some(Popup::TabHistory(false))
                && s.menu_selection.is_none()
                && s.history_entries(false).count() == TAB_HISTORY_LIMIT as usize,
            "history order or focus"
        );
        ensure!(
            (menu.left() - px(s.panel.reserved + TAB_HISTORY_X)).abs() <= pixel
                && (menu.top() - px(TAB_HEIGHT + TAB_HISTORY_Y)).abs() <= pixel
                && menu.size.width >= px(TAB_HISTORY_MIN) - pixel
                && menu.size.height
                    <= w.viewport_size().height * (TAB_HISTORY_HEIGHT / 100.) + pixel,
            "history bounds {menu:?}"
        );
        Ok(())
    })??;
    key(cx, window, "up").await?;
    ensure!(
        window.update(cx, |s, _, _| s.menu_selection
            == Some(TAB_HISTORY_LIMIT as usize - 1))?,
        "wrap history"
    );
    for k in ["down", "enter"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.tabs[s.active].current() == previous
            && s.popup.is_none())?,
        "go back via list"
    );
    pointer_button(
        cx,
        window,
        right,
        right,
        Default::default(),
        1,
        gpui::MouseButton::Middle,
    )
    .await?;
    ensure!(
        window.update(cx, |s, _, _| s.popup == Some(Popup::TabHistory(true)))?,
        "forward menu"
    );
    key(cx, window, "escape").await?;
    let ctrl = gpui::Modifiers {
        control: true,
        ..Default::default()
    };
    pointer_with(cx, window, right, right, ctrl, 1).await?;
    ensure!(
        window.update(cx, |s, _, _| s.active == active
            && s.tabs.len() == count + 1
            && s.tabs[s.active + 1].id == current
            && s.tabs[s.active].current() == previous)?,
        "background navigation"
    );
    pointer(cx, window, right, right).await?;
    pointer(cx, window, dismiss, dismiss).await?;
    ensure!(
        window.update(cx, |s, _, _| s.workspace.hide_beta && s.popup.is_none())?,
        "beta dismissed"
    );
    window.update(cx, |s, w, cx| s.focus_field(1, 0, w, cx))?;
    for k in ["m", "e", "n", "u"] {
        key(cx, window, k).await?;
    }
    let trigger = window.update(cx, |s, _, _| s.app_menu.trigger.bounds())?;
    ensure!(
        (trigger.size.width - px(APP_BUTTON)).abs() <= pixel,
        "Windows app button {trigger:?}"
    );
    pointer(cx, window, trigger.center(), trigger.center()).await?;
    cx.background_executor().timer(settle).await;
    let (ok, root, edit) = window.update(cx, |s, _, _| {
        let menu = &s.app_menu.menu;
        (
            s.popup == Some(Popup::AppMenu),
            menu.bounds(),
            menu.bounds_for_item(1),
        )
    })?;
    ensure!(
        ok && (root.left() - px(APP_X)).abs() <= pixel
            && (root.top() - px(TAB_HEIGHT + APP_BELOW)).abs() <= pixel
            && edit.is_some(),
        "app menu anchor {root:?}"
    );
    let p = edit.unwrap().center();
    hover_at(cx, window, p.x.into(), p.y.into()).await?;
    cx.background_executor()
        .timer(Duration::from_millis(480))
        .await;
    let (group, sub, select) = window.update(cx, |s, _, _| {
        let menu = &s.app_menu.branch;
        (
            s.app_menu.group,
            menu.bounds(),
            menu.bounds_for_item(APP_MENU[1].1.len() - 1),
        )
    })?;
    ensure!(
        group == Some(1) && (root.right() - sub.left()).abs() <= pixel && select.is_some(),
        "Edit submenu {group:?} {root:?} {sub:?}"
    );
    let p = select.unwrap().center();
    pointer(cx, window, p, p).await?;
    ensure!(
        window.update(cx, |s, _, cx| s.popup.is_none()
            && s.fields[1].read(cx).selected_range == (0..4))?,
        "Edit Select All routed to editor"
    );
    key(cx, window, "f10").await?;
    for i in 0..APP_MENU.len() {
        if i != 0 {
            key(cx, window, "down").await?;
        }
        key(cx, window, "right").await?;
        let (expanded, group, bounds) = window.update(cx, |s, _, _| {
            (
                s.app_menu.expanded,
                s.app_menu.group,
                s.app_menu.branch.bounds(),
            )
        })?;
        ensure!(
            expanded && group == Some(i) && bounds.size.width >= px(HELP_MIN) - pixel,
            "application branch {i} {group:?} {bounds:?}"
        );
        key(cx, window, "left").await?;
    }
    key(cx, window, "down").await?;
    key(cx, window, "right").await?;
    key(cx, window, "enter").await?;
    ensure!(
        window.update(cx, |s, _, _| s.popup == Some(Popup::NewTab))?,
        "file menu new tab"
    );
    key(cx, window, "escape").await?;
    Ok(())
}

async fn exercise_footer(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::{
        Popup,
        reference::*,
        ui::{LibraryMenu, LibraryView},
    };
    use gpui::px;
    let settle = Duration::from_millis(330);
    let pixel = window.update(cx, |_, w, _| px(1. / w.scale_factor() + 0.001))?;
    let near = |a: gpui::Pixels, b: gpui::Pixels| (a - b).abs() <= pixel;
    let (doc, before, count) = window.update(cx, |s, w, cx| {
        s.create(false, w, cx);
        s.panel.expanded = true;
        s.panel.customize = false;
        s.page_mut().title = "Zqx library sample".into();
        s.page_mut().favorite = true;
        s.rebuild(w, cx);
        s.save(cx);
        (s.id(), s.workspace.recent.clone(), s.workspace.pages.len())
    })?;
    cx.background_executor().timer(settle).await;
    let (space, grid) = window.update(cx, |s, _, _| {
        (s.footer.workspace.bounds(), s.footer.grid.bounds())
    })?;
    ensure!(
        near(space.size.height, px(SPACE_BUTTON)) && near(grid.size.width, px(SPACE_BUTTON)),
        "workspace controls {space:?} {grid:?}"
    );
    pointer(cx, window, space.center(), space.center()).await?;
    cx.background_executor().timer(settle).await;
    let (ok, panel, current) = window.update(cx, |s, _, _| {
        (
            s.popup == Some(Popup::Workspace),
            s.footer.panel.bounds(),
            s.footer.current.bounds(),
        )
    })?;
    ensure!(
        ok && near(panel.left(), space.left() + px(SPACE_SHIFT))
            && near(panel.bottom(), space.top() - px(SPACE_GAP))
            && near(panel.size.width, px(SPACE_WIDTH))
            && near(current.size.height, px(SPACE_ROW)),
        "workspace switcher {space:?} {panel:?} {current:?}"
    );
    key(cx, window, "escape").await?;
    pointer(cx, window, grid.center(), grid.center()).await?;
    cx.background_executor().timer(settle).await;
    let (ok, panel, item) = window.update(cx, |s, _, _| {
        (
            s.popup == Some(Popup::Footer),
            s.footer.panel.bounds(),
            s.footer.panel.bounds_for_item(0),
        )
    })?;
    ensure!(
        ok && near(panel.left(), grid.left())
            && near(panel.bottom(), grid.top() - px(FOOTER_GAP))
            && near(panel.size.width, px(FOOTER_WIDTH))
            && item.is_some(),
        "grid menu {grid:?} {panel:?}"
    );
    let p = item.unwrap().center();
    pointer(cx, window, p, p).await?;
    key(cx, window, "ctrl-d").await?;
    ensure!(
        window.update(cx, |s, _, _| s.library_view() == Some(LibraryView::Recent)
            && s.workspace.recent == before
            && s.workspace.pages.len() == count
            && s.popup.is_none()
            && Workspace::read(&s.file).is_ok_and(|d| {
                let (tabs, index) = super::Tab::restore(&d);
                tabs[index].library == Some(LibraryView::Recent) && index == s.active
            }))?,
        "Library opening and persisted tab, or a hidden document changed"
    );
    let filter = window.update(cx, |s, _, _| {
        s.library.triggers[LibraryMenu::Filter as usize].bounds()
    })?;
    pointer(cx, window, filter.center(), filter.center()).await?;
    cx.background_executor().timer(settle).await;
    let (ok, menu) = window.update(cx, |s, _, _| {
        (
            s.popup == Some(Popup::LibraryMenu(LibraryMenu::Filter)),
            s.library.menu.bounds(),
        )
    })?;
    ensure!(
        ok && near(menu.right(), filter.right())
            && near(menu.top(), filter.bottom() + px(SPACE_GAP)),
        "Library filter {filter:?} {menu:?}"
    );
    key(cx, window, "enter").await?;
    ensure!(
        window.update(cx, |s, _, _| {
            let rows = s.library_rows();
            rows.contains(&doc) && rows.iter().all(|&i| s.workspace.pages[i].favorite)
        })?,
        "favorite filter"
    );
    for k in ["ctrl-f", "z", "q", "x"] {
        key(cx, window, k).await?
    }
    cx.background_executor().timer(settle).await;
    let width = window.update(cx, |s, _, _| s.library.query_box.bounds().size.width)?;
    ensure!(
        near(width, px(LIB_QUERY_W)),
        "expanded Library query {width:?}"
    );
    ensure!(
        window.update(cx, |s, _, cx| s.library.searching
            && s.library.query.read(cx).content.as_ref() == "zqx"
            && s.library_rows() == [doc])?,
        "Library query"
    );
    for k in ["down", "enter"] {
        key(cx, window, k).await?
    }
    ensure!(
        window.update(cx, |s, _, _| s.library_view().is_none()
            && s.id() == doc
            && s.page().name() == "Zqx library sample")?,
        "open search result"
    );
    for (k, view) in [("alt-left", Some(LibraryView::Recent)), ("alt-right", None)] {
        key(cx, window, k).await?;
        ensure!(
            window.update(cx, |s, _, _| s.library_view() == view && s.id() == doc)?,
            "history after {k}"
        );
    }
    pointer(cx, window, grid.center(), grid.center()).await?;
    for k in ["down", "enter"] {
        key(cx, window, k).await?
    }
    let (view, create) =
        window.update(cx, |s, _, _| (s.library_view(), s.library.create.bounds()))?;
    ensure!(
        view == Some(LibraryView::Meetings),
        "Notetaker route {view:?}"
    );
    pointer(cx, window, create.center(), create.center()).await?;
    ensure!(
        window.update(cx, |s, _, _| s.library_view().is_none()
            && s.page().meeting_note
            && s.id() == count)?,
        "new meeting note"
    );
    key(cx, window, "alt-left").await?;
    ensure!(
        window.update(cx, |s, _, _| s.library_view()
            == Some(LibraryView::Meetings)
            && s.library_rows().contains(&count))?,
        "meeting note in Library"
    );
    pointer(cx, window, grid.center(), grid.center()).await?;
    for k in ["end", "enter"] {
        key(cx, window, k).await?
    }
    cx.background_executor().timer(settle).await;
    let (ok, trash) = window.update(cx, |s, _, _| {
        (
            s.popup == Some(Popup::Trash) && s.trash.from_footer,
            s.trash.panel.bounds(),
        )
    })?;
    ensure!(
        ok && near(grid.left(), trash.left())
            && near(trash.bottom(), grid.top() - px(FOOTER_TRASH_GAP)),
        "Trash from grid {grid:?} {trash:?}"
    );
    key(cx, window, "escape").await?;
    window.update(cx, |s, w, cx| s.open(doc, false, w, cx))?;
    Ok(())
}

async fn exercise_settings(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::{
        Popup, Tab,
        reference::*,
        theme::Theme,
        ui::{Field, LibraryView, StartPage},
    };
    use gpui::px;
    let settle = Duration::from_millis(320);
    if let Some(shortcut) = window.update(cx, |s, _, _| {
        let bounds = s.app_menu.beta.bounds();
        (!s.workspace.hide_beta && bounds.size.width > px(50.)).then_some(bounds.center())
    })? {
        pointer(cx, window, shortcut, shortcut).await?;
        cx.background_executor().timer(settle).await;
        window.update(cx, |s, w, _| -> Result<()> {
            ensure!(
                s.popup == Some(Popup::Settings)
                    && s.settings.page == 2
                    && s.settings
                        .scroll
                        .bounds()
                        .contains(&s.sync.connect.bounds().center()),
                "Connect Notion must expose the token action"
            );
            if std::env::var_os("NORI_TEST_PREVIEW").is_some() {
                w.render_to_image()?.save("target/phoenix-sync.png")?;
            }
            Ok(())
        })??;
        let (original, target, point) = window.update(cx, |s, _, _| {
            let target = s
                .tabs
                .iter()
                .enumerate()
                .find(|(i, tab)| {
                    *i != s.active
                        && s.tab_scroll
                            .bounds()
                            .contains(&tab.ui.bounds.bounds().center())
                })
                .expect("visible inactive tab")
                .0;
            (s.active, target, s.tabs[target].ui.bounds.bounds().center())
        })?;
        pointer(cx, window, point, point).await?;
        cx.background_executor().timer(settle).await;
        window.update(cx, |s, w, cx| -> Result<()> {
            ensure!(
                s.popup.is_none() && s.active == target,
                "Settings blocked a tab click"
            );
            s.select_tab(original, w, cx);
            Ok(())
        })??;
    }
    let (doc, old, pixel) = window.update(cx, |s, w, cx| {
        s.create(false, w, cx);
        s.panel.expanded = true;
        s.panel.customize = false;
        s.page_mut().icon = "🌲".into();
        s.save(cx);
        (
            s.id(),
            s.workspace.preferences.clone(),
            px(1. / w.scale_factor() + 0.001),
        )
    })?;
    let near = |a: gpui::Pixels, b: gpui::Pixels| (a - b).abs() <= pixel;
    cx.background_executor().timer(settle).await;
    let p = window.update(cx, |s, _, _| s.footer.workspace.bounds().center())?;
    pointer(cx, window, p, p).await?;
    cx.background_executor().timer(settle).await;
    let p = window.update(cx, |s, _, _| s.footer.settings.bounds().center())?;
    pointer(cx, window, p, p).await?;
    cx.background_executor().timer(settle).await;
    let (ok, modal, nav, view, theme) = window.update(cx, |s, w, _| {
        (
            s.popup == Some(Popup::Settings),
            s.settings.modal.bounds(),
            s.settings.sidebar.bounds(),
            w.viewport_size(),
            s.settings.controls[Field::Theme as usize].bounds(),
        )
    })?;
    ensure!(
        ok && near(
            modal.size.width,
            (view.width * (PREF_VW / 100.)).min(px(PREF_MAX))
        ) && near(
            modal.size.height,
            view.height - px(PREF_MARGIN + TAB_HEIGHT)
        ) && near(modal.center().x, view.width / 2.)
            && near(nav.size.width, px(PREF_SIDE))
            && near(nav.left(), modal.left())
            && theme.left() > nav.right(),
        "settings geometry {modal:?} {nav:?} {view:?} {theme:?}"
    );
    pointer(cx, window, theme.center(), theme.center()).await?;
    cx.background_executor().timer(settle).await;
    let (ok, opts) = window.update(cx, |s, _, _| {
        (
            s.settings.dropdown == Some(Field::Theme),
            s.settings.menu.bounds(),
        )
    })?;
    ensure!(
        ok && near(opts.size.width, px(PREF_MENU)) && near(opts.right(), theme.right()),
        "theme menu {opts:?}"
    );
    key(cx, window, "up").await?;
    key(cx, window, "enter").await?;
    cx.background_executor().timer(settle).await;
    ensure!(
        window.update(cx, |s, w, _| s.workspace.preferences.theme == Theme::Light
            && w.painted_frame()
                .0
                .quads
                .iter()
                .any(|q| q.background.as_solid()
                    == Some(gpui::rgb(LIGHT_SIDE).into())
                    && near(
                        px(q.bounds.size.width.0 / w.scale_factor()),
                        px(PREF_SIDE)
                    )))?,
        "light sidebar did not paint"
    );
    for k in [
        "tab", "space", "tab", "space", "tab", "enter", "down", "enter", "tab", "enter", "end",
        "enter",
    ] {
        key(cx, window, k).await?
    }
    let (newline, search, start, default) = window.update(cx, |s, _, _| {
        let p = &s.workspace.preferences;
        (p.newline, p.new_tab_search, p.fresh_start, p.default_page)
    })?;
    ensure!(
        newline && !search && start && default == StartPage::Library,
        "preferences {newline} {search} {start} {default:?}"
    );
    for k in ["ctrl-f", "n", "a", "m", "e", "enter"] {
        key(cx, window, k).await?
    }
    ensure!(
        window.update(cx, |s, _, _| s.settings.page == 1
            && s.popup == Some(Popup::Settings))?,
        "settings search navigation"
    );
    for k in ["enter", "ctrl-a", "n", "o", "r", "i", "enter"] {
        key(cx, window, k).await?
    }
    let (name, icon) = window.update(cx, |s, _, _| {
        (
            s.workspace.preferences.name.clone(),
            s.settings.icon.bounds(),
        )
    })?;
    ensure!(
        name == "nori" && near(icon.size.width, px(PREF_ICON_BOX)),
        "workspace name {name:?}, icon {icon:?}"
    );
    key(cx, window, "ctrl-tab").await?;
    ensure!(
        window.update(cx, |s, _, _| s.settings.page == 2)?,
        "sync tab"
    );
    cx.background_executor().timer(settle).await;
    let token = window.update(cx, |s, w, cx| -> Result<_> {
        let button = s.sync.connect.bounds();
        ensure!(
            !s.sync.connected
                && s.settings.scroll.bounds().contains(&button.center())
                && button.size.width > px(80.),
            "offline connection button {button:?}"
        );
        if std::env::var_os("NORI_TEST_PREVIEW").is_some() {
            w.render_to_image()?.save("target/settings-sync.png")?;
        }
        crate::clipboard::write(
            cx,
            gpui::ClipboardItem::new_string("not a token".to_owned()),
        );
        Ok(button.center())
    })??;
    pointer(cx, window, token, token).await?;
    window.update(cx, |s, _, cx| -> Result<()> {
        ensure!(
            !s.sync.connected && s.sync.message.contains("token"),
            "invalid token must not connect"
        );
        s.sync.connected = true;
        s.sync.message.clear();
        cx.notify();
        Ok(())
    })??;
    cx.background_executor().timer(settle).await;
    if std::env::var_os("NORI_TEST_PREVIEW").is_some() {
        window.update(cx, |_, w, _| -> Result<()> {
            w.render_to_image()?.save("target/settings-connected.png")?;
            Ok(())
        })??;
    }
    let add = window.update(cx, |s, _, _| s.sync.add.bounds().center())?;
    pointer(cx, window, add, add).await?;
    window.update(cx, |s, _, cx| -> Result<()> {
        ensure!(
            s.sync.message.contains("page link") && s.workspace.notion.is_empty(),
            "invalid links cannot create pages"
        );
        s.sync.connected = false;
        s.sync.message.clear();
        s.settings.scroll.set_offset(Default::default());
        cx.notify();
        Ok(())
    })??;
    cx.background_executor().timer(settle).await;
    for (page, name) in [(3, "files"), (4, "updates")] {
        key(cx, window, "ctrl-tab").await?;
        cx.background_executor().timer(settle).await;
        window.update(cx, |s, w, _| -> Result<()> {
            ensure!(s.settings.page == page, "Settings page {name}");
            if std::env::var_os("NORI_TEST_PREVIEW").is_some() {
                w.render_to_image()?
                    .save(format!("target/settings-{name}.png"))?;
            }
            Ok(())
        })??;
    }
    for _ in 0..3 {
        key(cx, window, "ctrl-shift-tab").await?;
    }
    cx.background_executor().timer(settle).await;
    let icon = window.update(cx, |s, _, _| s.settings.icon.bounds())?;
    pointer(cx, window, icon.center(), icon.center()).await?;
    cx.background_executor().timer(settle).await;
    ensure!(
        window.update(cx, |s, _, _| s.workspace_picker()
            && near(s.header.picker.bounds().size.width, px(PAGE_PICK_W)))?,
        "workspace icon picker"
    );
    for k in ["r", "o", "c", "k", "e", "t", "enter"] {
        key(cx, window, k).await?
    }
    ensure!(
        window.update(cx, |s, _, _| s.popup == Some(Popup::Settings)
            && !s.workspace_picker()
            && s.workspace.preferences.icon == "🚀"
            && s.page().icon == "🌲")?,
        "workspace icon should not replace document icon"
    );
    // Changing settings sections and closing the modal both honor a dirty name.
    for k in ["tab", "enter", "x", "ctrl-shift-tab"] {
        key(cx, window, k).await?
    }
    cx.background_executor().timer(settle).await;
    ensure!(
        window.update(cx, |s, _, _| s.settings.page == 1
            && s.dialog.panel.bounds().size.width > px(0.))?,
        "unsaved settings confirmation"
    );
    for k in ["tab", "enter"] {
        key(cx, window, k).await?
    }
    ensure!(
        window.update(cx, |s, _, _| s.settings.page == 0
            && s.workspace.preferences.name == "nori")?,
        "discard name and switch settings page"
    );
    for k in ["ctrl-tab", "tab", "enter", "y", "escape"] {
        key(cx, window, k).await?
    }
    cx.background_executor().timer(settle).await;
    key(cx, window, "enter").await?;
    ensure!(
        window.update(cx, |s, _, _| s.popup.is_none()
            && s.workspace.preferences.name == "noriy")?,
        "accept name and close settings"
    );
    let saved = window.update(cx, |s, _, _| Workspace::read(&s.file))??;
    let (tabs, idx) = Tab::startup(&saved);
    ensure!(
        tabs.len() == 1
            && tabs[idx].library == Some(LibraryView::Recent)
            && saved.preferences.name == "noriy"
            && saved.preferences.icon == "🚀"
            && saved.preferences.theme == Theme::Light,
        "startup settings round trip"
    );
    key(cx, window, "ctrl-t").await?;
    ensure!(
        window.update(cx, |s, _, _| s.library_view() == Some(LibraryView::Recent)
            && s.popup.is_none())?,
        "New Tab Search off"
    );
    key(cx, window, "ctrl-w").await?;
    window.update(cx, |s, w, cx| {
        s.open(doc, false, w, cx);
        s.show(Popup::Comments, w, cx);
    })?;
    cx.background_executor().timer(settle).await;
    for k in ["a", "enter", "b"] {
        key(cx, window, k).await?
    }
    let (content, newline, posts) = window.update(cx, |s, _, cx| {
        (
            s.comment.read(cx).content.to_string(),
            s.comment.read(cx).newline_on_enter,
            s.page().comments.len(),
        )
    })?;
    ensure!(
        newline && content == "a\nb" && posts == 0,
        "comment Enter key {content:?}, newline {newline}, posts {posts}"
    );
    key(cx, window, "ctrl-enter").await?;
    ensure!(
        window.update(cx, |s, _, _| s.page().comments == ["a\nb"])?,
        "Ctrl+Enter submits comment"
    );
    window.update(cx, |s, w, cx| {
        s.workspace.preferences = old;
        s.open(doc, false, w, cx);
    })?;
    cx.background_executor().timer(settle).await;
    Ok(())
}

async fn exercise_share(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::{Popup, reference::*, ui::share::View};
    use gpui::{Focusable, px};
    let settle = Duration::from_millis(260);
    let pixel = window.update(cx, |s, w, cx| {
        s.create(false, w, cx);
        s.save(cx);
        px(1. / w.scale_factor() + 0.001)
    })?;
    let near = |a: gpui::Pixels, b: gpui::Pixels| (a - b).abs() <= pixel;
    cx.background_executor().timer(settle).await;
    let (trigger, previous, id) = window.update(cx, |s, w, cx| {
        (s.share.trigger.bounds(), w.focused(cx), s.id())
    })?;
    pointer(cx, window, trigger.center(), trigger.center()).await?;
    cx.background_executor().timer(settle).await;
    let (shown, panel, tabs, invite, access, copy) = window.update(cx, |s, _, _| {
        (
            s.popup == Some(Popup::Share),
            s.share.panel.bounds(),
            s.share.tabs.each_ref().map(|h| h.bounds()),
            s.share.prompt.bounds(),
            s.share.access.bounds(),
            s.share.copy.bounds(),
        )
    })?;
    ensure!(
        shown
            && near(panel.size.width, px(SHARE_WIDTH))
            && near(panel.right(), trigger.right())
            && near(panel.top(), trigger.bottom() + px(SHARE_GAP))
            && near(invite.size.height, px(SHARE_FIELD_H))
            && tabs[0].left() < tabs[1].left()
            && tabs[1].bottom() < invite.top()
            && access.top() > invite.bottom()
            && copy.top() > access.bottom()
            && copy.bottom() < panel.bottom(),
        "share layout {shown} {trigger:?} {panel:?} {tabs:?} {invite:?} {access:?} {copy:?}"
    );
    pointer(cx, window, access.center(), access.center()).await?;
    cx.background_executor().timer(settle).await;
    let (view, choices) = window.update(cx, |s, _, _| (s.share.view, s.share.choices.bounds()))?;
    ensure!(
        view == View::Access
            && near(choices.left(), access.left())
            && choices.top() >= access.bottom()
            && choices.size.width > px(180.),
        "permission dropdown {view:?} {choices:?} {access:?}"
    );
    let row = gpui::point(
        choices.center().x,
        choices.bottom() - px(SHARE_FIELD_H / 2.),
    );
    pointer(cx, window, row, row).await?;
    ensure!(
        window.update(cx, |s, _, _| s.share.view == View::Access)?,
        "offline scope click"
    );
    key(cx, window, "escape").await?;
    ensure!(
        window.update(cx, |s, _, _| s.popup == Some(Popup::Share)
            && s.share.view == View::Share)?,
        "nested Escape"
    );
    pointer(cx, window, tabs[1].center(), tabs[1].center()).await?;
    ensure!(
        window.update(cx, |s, _, _| s.share.view == View::Publish)?,
        "publish tab"
    );
    key(cx, window, "left").await?;
    pointer(cx, window, invite.center(), invite.center()).await?;
    ensure!(
        window.update(cx, |s, w, cx| s.share.view == View::Invite
            && s.share.query.focus_handle(cx).is_focused(w))?,
        "invite focus"
    );
    key(cx, window, "x").await?;
    key(cx, window, "enter").await?;
    ensure!(
        window.update(cx, |s, _, cx| s.share.view == View::Invite
            && s.share.query.read(cx).content.as_ref() == "x")?,
        "invite draft"
    );
    key(cx, window, "escape").await?;
    ensure!(
        window.update(cx, |s, _, cx| s.share.view == View::Share
            && s.share.query.read(cx).content.is_empty())?,
        "reset invite"
    );
    key(cx, window, "escape").await?;
    ensure!(
        window.update(cx, |s, w, cx| s.popup.is_none()
            && w.focused(cx) == previous
            && s.id() == id)?,
        "Share focus return"
    );
    key(cx, window, "ctrl-shift-o").await?;
    ensure!(
        window.update(cx, |s, _, _| s.popup == Some(Popup::Share))?,
        "share shortcut"
    );
    key(cx, window, "tab").await?;
    key(cx, window, "tab").await?;
    key(cx, window, "enter").await?;
    ensure!(
        window.update(cx, |s, _, _| s.share.view == View::Access)?,
        "keyboard access"
    );
    key(cx, window, "escape").await?;
    let outside = gpui::point(panel.left() - px(26.), panel.center().y);
    pointer(cx, window, outside, outside).await?;
    ensure!(
        window.update(cx, |s, _, _| s.popup.is_none())?,
        "share dismissal"
    );
    key(cx, window, "ctrl-alt-shift-f").await?;
    ensure!(
        window.update(cx, |s, _, _| s.page().favorite)?,
        "favorite shortcut"
    );
    key(cx, window, "ctrl-alt-shift-f").await?;
    ensure!(
        window.update(cx, |s, _, _| !s.page().favorite)?,
        "remove favorite"
    );
    Ok(())
}

async fn exercise_toasts(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::reference::*;
    use gpui::px;
    let settle = Duration::from_millis(TOAST_MS as u64 + 150);
    let pixel = window.update(cx, |s, w, cx| {
        s.create(false, w, cx);
        s.toasts = Default::default();
        s.panel.expanded = true;
        s.toasts.post("Copied to clipboard");
        s.toasts.post("Local page link copied");
        cx.notify();
        px(1. / w.scale_factor() + 0.001)
    })?;
    cx.background_executor().timer(settle).await;
    let (cards, left, view) = window.update(cx, |s, w, _| {
        (s.toasts.bounds(), px(s.panel.reserved), w.viewport_size())
    })?;
    let near = |a: gpui::Pixels, b: gpui::Pixels| (a - b).abs() <= pixel;
    ensure!(cards.len() == 2, "notification count");
    let (newest, close, _) = cards[0];
    ensure!(
        near(newest.left(), left + px(TOAST_MARGIN))
            && near(newest.bottom(), view.height - px(TOAST_MARGIN))
            && near(newest.size.width, px(TOAST_W))
            && near(close.size.width, px(TOAST_CLOSE))
            && near(cards[1].0.bottom() + px(TOAST_GAP), newest.top()),
        "toast layout {cards:?} {left:?} {view:?}"
    );
    hover_at(
        cx,
        window,
        newest.center().x.into(),
        newest.center().y.into(),
    )
    .await?;
    cx.background_executor()
        .timer(Duration::from_millis(90))
        .await;
    window.update(cx, |s, _, cx| {
        s.toasts.post("Local page link copied");
        cx.notify()
    })?;
    cx.background_executor()
        .timer(Duration::from_millis(
            (TOAST_TIMEOUT + TOAST_MS + 170.) as u64,
        ))
        .await;
    let remaining = window.update(cx, |s, _, _| s.toasts.bounds())?;
    ensure!(
        remaining.len() == 1 && remaining[0].0 == newest && remaining[0].2,
        "hover and expiration {remaining:?}"
    );
    let before = window.update(cx, |_, w, cx| w.focused(cx))?;
    pointer(cx, window, close.center(), close.center()).await?;
    cx.background_executor().timer(settle).await;
    ensure!(
        window.update(cx, |s, w, cx| s.toasts.bounds().is_empty()
            && w.focused(cx) == before)?,
        "toast close"
    );
    Ok(())
}

async fn exercise_media(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::{Popup, reference::*};
    use gpui::{Focusable, point, px};
    let settle = Duration::from_millis(300);
    let (id, pixel) = window.update(cx, |s, w, cx| {
        s.create(false, w, cx);
        s.page_mut().icon = "🌲".into();
        s.workspace.media = Default::default();
        s.workspace.recent_emojis.clear();
        s.save(cx);
        (s.id(), px(1. / w.scale_factor() + 0.001))
    })?;
    let near = |a: gpui::Pixels, b: gpui::Pixels| (a - b).abs() <= pixel;
    cx.background_executor().timer(settle).await;
    let (origin, before) = window.update(cx, |s, w, cx| (s.header.icon.bounds(), w.focused(cx)))?;
    pointer(cx, window, origin.center(), origin.center()).await?;
    cx.background_executor().timer(settle).await;
    let (popup, filter, hand, nav, shuffle) = window.update(cx, |s, _, _| {
        let h = &s.header;
        (
            h.picker.bounds(),
            h.filter.bounds(),
            h.options.bounds(),
            h.nav.bounds(),
            h.shuffle.bounds(),
        )
    })?;
    ensure!(
        near(popup.size.width, px(PAGE_PICK_W))
            && near(popup.size.height, px(MEDIA_HEIGHT))
            && near(origin.left(), popup.left())
            && near(origin.bottom() + px(PAGE_PICK_GAP), popup.top())
            && hand.left() > shuffle.right()
            && nav.bottom() <= popup.bottom() + pixel
            && near(hand.size.height, px(MEDIA_ACTION))
            && near(filter.size.height, px(SIDE_NAME_H)),
        "Media geometry {popup:?} {origin:?} {filter:?} {hand:?} {nav:?} {shuffle:?}"
    );
    key(cx, window, "right").await?;
    let horizontal = window.update(cx, |s, _, _| s.selected)?;
    ensure!(horizontal == 1, "horizontal focus {horizontal}");
    key(cx, window, "left").await?;
    key(cx, window, "up").await?;
    ensure!(
        window.update(cx, |s, _, _| s.selected == 0)?,
        "arrow should stop at the first row"
    );
    let category = window.update(cx, |s, _, _| {
        s.header.nav.bounds_for_item(4).unwrap().center()
    })?;
    pointer(cx, window, category, category).await?;
    cx.background_executor().timer(settle).await;
    ensure!(
        window.update(cx, |s, _, _| s.header.grid.offset().y < px(-MEDIA_HEIGHT))?,
        "category jump"
    );
    pointer(cx, window, shuffle.center(), shuffle.center()).await?;
    ensure!(
        window.update(cx, |s, _, _| s.popup == Some(Popup::Icons)
            && !s.page().icon.is_empty())?,
        "shuffle should stay open"
    );
    pointer(cx, window, hand.center(), hand.center()).await?;
    cx.background_executor().timer(settle).await;
    let choices = window.update(cx, |s, _, _| s.header.choice_panel.bounds())?;
    ensure!(
        near(
            choices.size.width,
            px(MEDIA_CELL * MEDIA_HANDS.len() as f32 + 2. * MEDIA_HAND_PAD)
        ) && choices.top() >= hand.bottom(),
        "hand picker {choices:?}"
    );
    key(cx, window, "escape").await?;
    ensure!(
        window.update(cx, |s, w, cx| s.popup == Some(Popup::Icons)
            && s.workspace.media.tone().is_none()
            && s.page_ui.input.focus_handle(cx).is_focused(w))?,
        "Escape must restore filter"
    );
    for k in [
        "w", "a", "v", "i", "n", "g", "space", "h", "a", "n", "d", "enter",
    ] {
        key(cx, window, k).await?;
    }
    cx.background_executor().timer(settle).await;
    let variants = window.update(cx, |s, _, _| s.header.choice_panel.bounds())?;
    ensure!(
        window.update(cx, |s, _, _| s.popup == Some(Popup::Icons))?
            && variants.left() < hand.left()
            && near(variants.size.width, choices.size.width),
        "open matching emoji variants {variants:?}"
    );
    for k in ["right", "right", "right", "enter"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, w, cx| s.popup.is_none()
            && s.page().icon == "👋🏽"
            && s.workspace.media.tone() == Some(3)
            && w.focused(cx) == before)?,
        "set and remember skin tone"
    );
    pointer(cx, window, origin.center(), origin.center()).await?;
    cx.background_executor().timer(settle).await;
    pointer(cx, window, hand.center(), hand.center()).await?;
    for k in ["right", "enter"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.workspace.media.tone() == Some(4)
            && s.page().icon == "👋🏽")?,
        "changing the preference must not edit the page"
    );
    for k in ["h", "o", "u", "s", "e"] {
        key(cx, window, k).await?;
    }
    let icons = window.update(cx, |s, _, _| s.header.tabs[1].bounds().center())?;
    pointer(cx, window, icons, icons).await?;
    ensure!(
        window.update(cx, |s, _, cx| s.page_ui.input.read(cx).content.as_ref()
            == "house")?,
        "filter across tabs"
    );
    key(cx, window, "enter").await?;
    cx.background_executor().timer(settle).await;
    let colors = window.update(cx, |s, _, _| s.header.choice_panel.bounds())?;
    ensure!(
        near(
            colors.size.width,
            px(5. * MEDIA_CELL + 4. * MEDIA_VARIANT_GAP + 2. * MEDIA_VARIANT_PAD)
        ) && colors.size.height >= px(MEDIA_CELL * 2.),
        "icon variants {colors:?}"
    );
    key(cx, window, "down").await?;
    key(cx, window, "right").await?;
    key(cx, window, "enter").await?;
    ensure!(
        window.update(cx, |s, _, _| s.popup.is_none()
            && s.page().icon == "icon:home:blue"
            && s.workspace
                .media
                .recent_icons
                .first()
                .is_some_and(|key| key == "home"))?,
        "blue home result {:?}",
        window.update(cx, |s, _, _| (
            s.popup.is_none(),
            s.page().icon.clone(),
            s.workspace.media.recent_icons.clone()
        ))?
    );
    pointer(cx, window, origin.center(), origin.center()).await?;
    cx.background_executor().timer(settle).await;
    pointer(cx, window, hand.center(), hand.center()).await?;
    cx.background_executor().timer(settle).await;
    let palette = window.update(cx, |s, _, _| s.header.choice_panel.bounds())?;
    let swatch = point(
        palette.left()
            + px(MEDIA_COLOR_PAD + MEDIA_SWATCH / 2. + (MEDIA_SWATCH + MEDIA_COLOR_GAP) * 2.),
        palette.top() + px(2. * MEDIA_COLOR_PAD + MEDIA_SWATCH / 2.),
    );
    pointer(cx, window, swatch, swatch).await?;
    let (still_asking, toggle) = window.update(cx, |s, _, _| {
        (
            s.workspace.media.color().is_none(),
            s.header.ask.bounds().center(),
        )
    })?;
    ensure!(still_asking, "disabled swatches must not set a default");
    pointer(cx, window, toggle, toggle).await?;
    ensure!(
        window.update(cx, |s, _, _| s.workspace.media.color() == Some(0))?,
        "turn off Ask every time"
    );
    pointer(cx, window, swatch, swatch).await?;
    ensure!(
        window.update(cx, |s, _, _| s.workspace.media.color() == Some(2)
            && s.popup == Some(Popup::Icons))?,
        "color preference {palette:?}"
    );
    for k in ["h", "o", "u", "s", "e", "enter"] {
        key(cx, window, k).await?;
    }
    let saved = window.update(cx, |s, _, _| Workspace::read(&s.file))??;
    ensure!(
        saved.media.tone() == Some(4)
            && saved.media.color() == Some(2)
            && saved.pages[id].icon == "icon:home:brown"
            && saved.recent_emojis.first().is_some_and(|e| e == "👋"),
        "saved picker state"
    );
    Ok(())
}

async fn exercise_links(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::reference::{LINK_GAP, LINK_WIDTH};
    use gpui::{Focusable, px};
    let destination = window.update(cx, |s, w, cx| {
        s.create(false, w, cx);
        let id = s.id();
        s.page_mut().title = "Link target".into();
        s.save(cx);
        s.create(false, w, cx);
        s.page_mut().blocks[0].text = "before cat after".into();
        s.rebuild(w, cx);
        s.save(cx);
        s.fields[1].update(cx, |f, cx| f.select(7..10, w, cx));
        id
    })?;
    cx.background_executor()
        .timer(Duration::from_millis(250))
        .await;
    key(cx, window, "ctrl-b").await?;
    key(cx, window, "ctrl-k").await?;
    cx.background_executor()
        .timer(Duration::from_millis(280))
        .await;
    window.update(cx, |s, w, cx| -> Result<()> {
        let b = s.links.panel.bounds();
        let target = s.fields[1].read(cx).comment_origin().unwrap();
        let pixel = px(1. / w.scale_factor() + 0.001);
        ensure!(
            (b.size.width - px(LINK_WIDTH)).abs() <= pixel
                && (b.center().x - target.x).abs() <= pixel
                && (b.top() - target.y - px(LINK_GAP)).abs() <= pixel,
            "link panel {b:?} selection {target:?}"
        );
        ensure!(
            s.links.query.read(cx).focus_handle(cx).is_focused(w),
            "new link focus"
        );
        ensure!(
            s.workspace.recent.get(1) == Some(&destination),
            "visit order {:?}",
            s.workspace.recent
        );
        Ok(())
    })??;
    key(cx, window, "down").await?;
    ensure!(
        window.update(cx, |s, _, _| s.links.selected == 1)?,
        "recent keyboard"
    );
    key(cx, window, "enter").await?;
    let url = format!("nori://local/page/{destination}");
    window.update(cx, |s, _, _| -> Result<()> {
        ensure!(
            s.editor_state.link_field.is_none(),
            "create link did not close"
        );
        ensure!(
            s.page().blocks[0].marks.link_at(7) == Some((7..10, url.clone())),
            "wrong selected page"
        );
        Ok(())
    })??;
    key(cx, window, "ctrl-k").await?;
    ensure!(
        window.update(cx, |s, w, cx| s
            .links
            .title
            .read(cx)
            .focus_handle(cx)
            .is_focused(w))?,
        "title focus"
    );
    for k in ["b", "i", "r", "d"] {
        key(cx, window, k).await?;
    }
    window.update(cx, |s, _, _| -> Result<()> {
        let b = &s.page().blocks[0];
        ensure!(
            b.text == "before bird after"
                && b.marks.link_at(8) == Some((7..11, url.clone()))
                && b.marks.active(7..11, Format::Bold),
            "live title {:?} {:?}",
            b.text,
            b.marks
        );
        Ok(())
    })??;
    key(cx, window, "enter").await?;
    key(cx, window, "ctrl-z").await?;
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[0].text == "before cat after"
            && s.page().blocks[0].marks.link_at(7).is_some())?,
        "title undo must preserve the link"
    );
    key(cx, window, "ctrl-k").await?;
    key(cx, window, "tab").await?;
    window.update(cx, |s, w, cx| -> Result<()> {
        use gpui::EntityInputHandler;
        ensure!(
            s.links.query.read(cx).focus_handle(cx).is_focused(w),
            "destination focus"
        );
        s.links.query.update(cx, |q, cx| {
            q.replace_text_in_range(
                None,
                &format!("https://example.com/{}", "folder/".repeat(26)),
                w,
                cx,
            )
        });
        Ok(())
    })??;
    cx.background_executor()
        .timer(Duration::from_millis(250))
        .await;
    window.update(cx, |s, w, cx| -> Result<()> {
        use gpui::EntityInputHandler;
        let panel = s.links.panel.bounds();
        let q = s.links.query.read(cx);
        let start = q.command_bounds(0).unwrap().origin;
        let end = q.command_bounds(q.content.len()).unwrap().origin;
        ensure!(
            start.x < panel.left() && panel.contains(&end) && start.y == end.y,
            "long URL should scroll to caret {start:?}..{end:?} {panel:?}"
        );
        s.links.query.update(cx, |q, cx| {
            q.select(0..q.content.len(), w, cx);
            q.replace_text_in_range(None, "https://example.com", w, cx);
        });
        Ok(())
    })??;
    key(cx, window, "enter").await?;
    window.update(cx, |s, w, cx| -> Result<()> {
        ensure!(
            s.page().blocks[0].marks.link_at(7) == Some((7..10, "https://example.com".into())),
            "destination update"
        );
        ensure!(
            s.links.title.read(cx).focus_handle(cx).is_focused(w),
            "edited link return to title"
        );
        Ok(())
    })??;
    cx.background_executor()
        .timer(Duration::from_millis(300))
        .await;
    let point = window.update(cx, |s, _, _| s.links.remove.bounds().center())?;
    pointer(cx, window, point, point).await?;
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[0].marks.link_at(7).is_none()
            && s.page().blocks[0].marks.active(7..10, Format::Bold))?,
        "remove link at {point:?}"
    );
    for k in ["ctrl-k", "z", "z", "z", "z", "z", "enter"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.editor_state.link_field.is_some()
            && s.page().blocks[0].marks.link_at(7).is_none())?,
        "invalid URL accepted"
    );
    key(cx, window, "escape").await?;
    Ok(())
}

async fn exercise_find(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::reference::*;
    use gpui::{Focusable, px};
    window.update(cx, |s, w, cx| {
        s.create(false, w, cx);
        s.page_mut().blocks[0].text = "bat and bat".into();
        s.rebuild(w, cx);
        s.save(cx);
        s.focus_field(1, 0, w, cx);
    })?;
    for k in ["ctrl-f", "b", "a", "t"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.editor_state.find.pending.is_some())?,
        "debounce timer not started"
    );
    cx.background_executor()
        .timer(Duration::from_millis(FIND_DEBOUNCE as u64 + 100))
        .await;
    let (toggle, height) = window.update(cx, |s, w, _| -> Result<_> {
        let f = &s.editor_state.find;
        ensure!(
            f.hits.len() == 2 && f.current == 0,
            "find results {:?}",
            f.hits
        );
        let panel = f.panel.bounds();
        let pixel = px(1. / w.scale_factor() + 0.001);
        ensure!(
            (panel.size.width - px(FIND_WIDTH)).abs() <= pixel
                && (panel.top() - px(TAB_HEIGHT + TOPBAR_HEIGHT + FIND_OFFSET)).abs() <= pixel
                && (panel.right() + px(FIND_RIGHT) - w.viewport_size().width).abs() <= pixel,
            "find position {panel:?} in {:?}",
            w.viewport_size()
        );
        Ok((f.toggle.bounds().center(), panel.size.height))
    })??;
    key(cx, window, "ctrl-g").await?;
    ensure!(
        window.update(cx, |s, _, _| s.editor_state.find.current == 1)?,
        "next match"
    );
    key(cx, window, "ctrl-shift-g").await?;
    ensure!(
        window.update(cx, |s, _, _| s.editor_state.find.current == 0)?,
        "previous match"
    );
    pointer(cx, window, toggle, toggle).await?;
    cx.background_executor()
        .timer(Duration::from_millis(190))
        .await;
    window.update(cx, |s, w, cx| -> Result<()> {
        let f = &s.editor_state.find;
        ensure!(
            f.replace && s.replace_query.read(cx).focus_handle(cx).is_focused(w),
            "replace toggle {toggle:?} in {:?}",
            f.panel.bounds()
        );
        ensure!(
            f.panel.bounds().size.height > height + px(2. * REPLACE_PAD + REPLACE_FONT),
            "replace expansion"
        );
        Ok(())
    })??;
    for k in ["c", "a", "t"] {
        key(cx, window, k).await?;
    }
    let all = window.update(cx, |s, _, _| s.editor_state.find.all.bounds().center())?;
    pointer(cx, window, all, all).await?;
    cx.background_executor()
        .timer(Duration::from_millis(430))
        .await;
    let undo = window.update(cx, |s, _, _| -> Result<_> {
        ensure!(
            !s.editor_state.find.open && s.page().blocks[0].text == "cat and cat",
            "replace all {all:?}, {:?}",
            s.page().blocks[0].text
        );
        s.toasts
            .undo_position()
            .ok_or_else(|| anyhow::anyhow!("Undo missing"))
    })??;
    pointer(cx, window, undo, undo).await?;
    window.update(cx, |s, _, _| -> Result<()> {
        ensure!(
            s.page().blocks[0].text == "bat and bat"
                && s.editor_state.find.open
                && s.editor_state.find.replace
                && s.editor_state.find.hits.len() == 2,
            "Undo at {undo:?}"
        );
        Ok(())
    })??;
    key(cx, window, "escape").await?;
    ensure!(
        window.update(cx, |s, w, cx| s.focused_field(w, cx) == Some(1)
            && s.fields[1].read(cx).selected_range == (0..3))?,
        "Escape did not select match"
    );
    Ok(())
}

async fn exercise_formatting(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::{Popup, reference::*};
    use gpui::{point, px};
    let original = "Energy E=mc^2 follows";
    let settle = || Duration::from_millis((FORMAT_DELAY + FORMAT_MS + 115.) as u64);
    window.update(cx, |s, w, cx| {
        s.create(false, w, cx);
        s.page_mut().blocks[0].text = original.into();
        s.page_mut().blocks[0].kind = crate::Kind::Heading;
        s.rebuild(w, cx);
        s.save(cx);
        s.fields[1].update(cx, |f, cx| f.select(7..13, w, cx));
    })?;
    cx.background_executor().timer(settle()).await;
    let link = window.update(cx, |s, w, _| -> Result<_> {
        let b = &s.editor_state.bar;
        let strip = b.strip.bounds();
        let pixel = px(1. / w.scale_factor() + 0.001);
        ensure!(
            b.visible
                && (strip.size.height - px(FORMAT_HEIGHT)).abs() < pixel
                && strip.contains(&b.link.bounds().center())
                && b.turn.bounds().size.width > px(64.)
                && b.bold.bounds().size.width == px(FORMAT_BUTTON_WIDTH),
            "selection strip {strip:?} turn {:?} bold {:?}",
            b.turn.bounds(),
            b.bold.bounds()
        );
        Ok(b.link.bounds())
    })??;
    pointer(cx, window, link.center(), link.center()).await?;
    cx.background_executor()
        .timer(Duration::from_millis(300))
        .await;
    window.update(cx, |s, w, _| -> Result<()> {
        let b = s.links.panel.bounds();
        let pixel = px(1. / w.scale_factor() + 0.001);
        ensure!(
            s.editor_state.link_field == Some(1)
                && (link.center().x - b.center().x).abs() <= pixel
                && (b.top() - link.bottom() - px(FORMAT_LINK_GAP)).abs() <= pixel,
            "toolbar link alignment {link:?} {b:?}"
        );
        Ok(())
    })??;
    key(cx, window, "escape").await?;
    cx.background_executor().timer(settle()).await;
    let formula = window.update(cx, |s, _, _| s.editor_state.bar.equation.bounds().center())?;
    pointer(cx, window, formula, formula).await?;
    cx.background_executor()
        .timer(Duration::from_millis(260))
        .await;
    window.update(cx, |s, _, cx| -> Result<()> {
        ensure!(
            s.equation.field == Some(1)
                && s.equation.input.read(cx).content.as_ref() == "E=mc^2"
                && (s.equation.panel.bounds().size.width - px(EQ_WIDTH)).abs() <= px(1.)
                && s.equation.error.is_none(),
            "equation editor at {formula:?}, error {:?}",
            s.equation.error
        );
        Ok(())
    })??;
    key(cx, window, "enter").await?;
    cx.background_executor()
        .timer(Duration::from_millis(200))
        .await;
    let at = window.update(cx, |s, w, cx| -> Result<_> {
        let block = &s.page().blocks[0];
        ensure!(
            block.text == "Energy \u{fffc} follows"
                && block.marks.equations().next() == Some((7, "E=mc^2")),
            "formula data {:?} {:?}",
            block.text,
            block.marks
        );
        ensure!(
            block.marks.markdown(&block.text) == "Energy $$E=mc^2$$ follows",
            "formula Markdown"
        );
        let q = s.fields[1].read(cx);
        let a = q.command_bounds(7).unwrap();
        let b = q.command_bounds(10).unwrap();
        let pos = point((a.left() + b.left()) / 2., a.center().y);
        ensure!(
            b.left() - a.left() > px(36.),
            "inline object advance {a:?} {b:?}"
        );
        let scale = w.scale_factor();
        ensure!(
            w.painted_frame()
                .0
                .polychrome_sprites
                .iter()
                .any(|sprite| sprite.bounds.map(|v| px(v.0 / scale)).contains(&pos)),
            "formula not painted at {pos:?}"
        );
        Ok(pos)
    })??;
    pointer(cx, window, at, at).await?;
    window.update(cx, |s, w, cx| -> Result<()> {
        use gpui::EntityInputHandler;
        ensure!(s.equation.field == Some(1), "click to edit");
        s.equation
            .input
            .update(cx, |q, cx| q.replace_text_in_range(None, r"\frac{", w, cx));
        Ok(())
    })??;
    key(cx, window, "enter").await?;
    ensure!(
        window.update(cx, |s, _, _| s.equation.error.is_some()
            && s.equation.field.is_some())?,
        "invalid equation accepted"
    );
    for k in ["escape", "ctrl-z"] {
        key(cx, window, k).await?;
    }
    window.update(cx, |s, w, cx| -> Result<()> {
        ensure!(s.page().blocks[0].text == original, "formula undo");
        s.fields[1].update(cx, |f, cx| f.select(0..6, w, cx));
        Ok(())
    })??;
    cx.background_executor().timer(settle()).await;
    let react = window.update(cx, |s, _, _| s.editor_state.bar.react.bounds().center())?;
    pointer(cx, window, react, react).await?;
    ensure!(
        window.update(cx, |s, _, _| s.popup == Some(Popup::Reaction))?,
        "reaction picker"
    );
    for k in ["r", "o", "c", "k", "e", "t", "enter"] {
        key(cx, window, k).await?;
    }
    window.update(cx, |s, _, _| -> Result<()> {
        let block = &s.page().blocks[0];
        let id = block
            .marks
            .threads()
            .next()
            .ok_or_else(|| anyhow::anyhow!("missing reaction"))?;
        let post = &s.workspace.threads[&id].posts[0];
        ensure!(
            post.reaction
                && post.body == "🚀"
                && s.page().icon.is_empty()
                && block.marks.style_at(6).threads.is_empty(),
            "reaction target"
        );
        Ok(())
    })??;
    window.update(cx, |s, w, cx| {
        s.create(false, w, cx);
        s.page_mut().blocks[0].text = "red fox".into();
        s.rebuild(w, cx);
        s.save(cx);
        s.fields[1].update(cx, |f, cx| f.select(0..3, w, cx));
    })?;
    cx.background_executor().timer(settle()).await;
    let suggest = window.update(cx, |s, _, _| s.editor_state.bar.suggest.bounds().center())?;
    pointer(cx, window, suggest, suggest).await?;
    ensure!(
        window.update(cx, |s, _, _| s.editor_state.suggesting)?,
        "suggestion not started"
    );
    for k in ["b", "l", "u", "e", "ctrl-alt-shift-x"] {
        key(cx, window, k).await?;
    }
    let id = window.update(cx, |s, w, cx| -> Result<_> {
        let b = &s.page().blocks[0];
        ensure!(
            !s.editor_state.suggesting && b.text == "redblue fox",
            "suggesting={} text={:?}",
            s.editor_state.suggesting,
            b.text
        );
        let Some((id, false)) = b.marks.style_at(0).suggestion else {
            anyhow::bail!("missing deletion");
        };
        ensure!(
            b.marks.style_at(6).suggestion == Some((id, true)),
            "split proposal"
        );
        ensure!(
            crate::suggest::context(b, id) == ["red", "blue"],
            "suggestion diff"
        );
        s.open_thread(id, Some(0), w, cx);
        Ok(id)
    })??;
    for (accept, expected) in [(true, "blue fox"), (false, "red fox")] {
        cx.background_executor().timer(settle()).await;
        let button = window.update(cx, |s, _, _| {
            if accept {
                s.discussion.accept.bounds()
            } else {
                s.discussion.reject.bounds()
            }
        })?;
        ensure!(button.size.width > px(0.), "no review control");
        pointer(cx, window, button.center(), button.center()).await?;
        window.update(cx, |s, _, _| -> Result<()> {
            ensure!(
                s.page().blocks[0].text == expected && s.thread_locations().is_empty(),
                "review failed {:?}",
                s.page().blocks[0].text
            );
            Ok(())
        })??;
        if accept {
            key(cx, window, "ctrl-z").await?;
            window.update(cx, |s, w, cx| -> Result<()> {
                ensure!(
                    s.page().blocks[0].text == "redblue fox"
                        && s.thread_locations() == [(id, Some(0))],
                    "review undo"
                );
                s.open_thread(id, Some(0), w, cx);
                Ok(())
            })??;
        }
    }
    Ok(())
}

async fn exercise_advanced(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::{Block, Kind, reference::*};
    use gpui::px;
    window.update(cx, |s, w, cx| {
        s.create(false, w, cx);
        let mut blocks = vec![Block::default(); 70];
        for (i, kind, text) in [
            (3, Kind::Heading, "First section"),
            (33, Kind::Heading3, "Middle"),
            (53, Kind::Subheading, "End"),
        ] {
            blocks[i].kind = kind;
            blocks[i].text = text.into();
        }
        s.page_mut().blocks = blocks.into();
        s.rebuild(w, cx);
        s.save(cx);
        s.focus_field(1, 0, w, cx);
    })?;
    cx.background_executor()
        .timer(Duration::from_millis(280))
        .await;
    for (i, query, kind) in [
        (0, "toc", Kind::Contents),
        (1, "bread", Kind::Breadcrumb),
        (2, "latex", Kind::Equation),
    ] {
        window.update(cx, |s, w, cx| s.focus_field(i + 1, 0, w, cx))?;
        key(cx, window, "/").await?;
        for offset in 0..query.len() {
            key(cx, window, &query[offset..offset + 1]).await?;
        }
        key(cx, window, "enter").await?;
        let actual = window.update(cx, |s, _, _| s.page().blocks[i].kind)?;
        ensure!(actual == kind, "/{query} inserted {actual:?}");
    }
    window.update(cx, |s, _, _| -> Result<()> {
        ensure!(
            s.equation.block && s.equation.field == Some(3),
            "display editor did not open on insertion"
        );
        let bounds = s.equation.panel.bounds();
        ensure!(
            bounds.size.height >= px(EQ_BLOCK_MIN)
                && (bounds.size.width - px(EQ_WIDTH)).abs() <= px(1.),
            "equation popup {bounds:?}"
        );
        Ok(())
    })??;
    for k in ["x", "+", "1", "enter"] {
        key(cx, window, k).await?;
    }
    let at = window.update(cx, |s, _, _| -> Result<_> {
        ensure!(
            s.equation.field.is_none() && s.page().blocks[2].text == "x+1",
            "display formula persisted as {:?}",
            s.page().blocks[2].text
        );
        let rail = s.outline.rail.bounds();
        ensure!(
            (rail.size.width - px(TOC_RAIL)).abs() < px(1.) && s.outline.active == Some(0),
            "outline {rail:?} active {:?}",
            s.outline.active
        );
        Ok(rail.center())
    })??;
    hover_at(cx, window, at.x.into(), at.y.into()).await?;
    cx.background_executor()
        .timer(Duration::from_millis(TOC_MS as u64 + 220))
        .await;
    let middle = window.update(cx, |s, _, _| -> Result<_> {
        let panel = s.outline.panel.bounds();
        ensure!(
            s.outline.expanded && (panel.size.width - px(TOC_WIDTH)).abs() < px(1.),
            "expanded outline {panel:?}"
        );
        Ok(s.outline.panel.bounds_for_item(1).unwrap().center() + s.outline.panel.offset())
    })??;
    pointer(cx, window, middle, middle).await?;
    hover_at(cx, window, 20., 20.).await?;
    cx.background_executor()
        .timer(Duration::from_millis(TOC_MS as u64 + 130))
        .await;
    let first = window.update(cx, |s, _, cx| -> Result<_> {
        ensure!(
            s.scroll.offset().y < px(-100.) && s.outline.active == Some(1) && !s.outline.expanded,
            "outline navigation {:?} {:?}",
            s.scroll.offset(),
            s.outline.active
        );
        ensure!(
            (s.outline.rail.bounds().center().y - at.y).abs() < px(1.),
            "outline moved when the document scrolled"
        );
        s.scroll.scroll_to_top_of_item(2);
        cx.notify();
        Ok(s.scroll.bounds().origin)
    })??;
    cx.background_executor()
        .timer(Duration::from_millis(250))
        .await;
    let end = window.update(cx, |s, _, _| -> Result<_> {
        let mut b = s.scroll.bounds_for_item(2).unwrap();
        b.origin += s.scroll.offset();
        ensure!(
            (b.top() - first.y).abs() < px(1.) && b.size.height > px(75.),
            "inline outline {b:?}"
        );
        Ok(gpui::point(b.center().x, b.bottom() - b.size.height / 6.))
    })??;
    pointer(cx, window, end, end).await?;
    ensure!(
        window.update(cx, |s, _, _| s.outline.active == Some(2))?,
        "inline link to last heading"
    );
    Ok(())
}

async fn exercise_inline(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::{Block, Popup, reference::*};
    use gpui::{Focusable, px};
    let original = "Café tail";
    let start = "Café".len();
    window.update(cx, |s, w, cx| {
        s.create(false, w, cx);
        let mut first = Block {
            text: original.into(),
            ..Default::default()
        };
        first.marks.toggle(0..start, Format::Bold);
        s.page_mut().blocks = vec![first, Block::default()].into();
        s.rebuild(w, cx);
        s.focus_field(1, start, w, cx);
        s.save(cx);
    })?;
    cx.background_executor()
        .timer(Duration::from_millis(200))
        .await;
    for k in ["/", "e", "m", "o", "j", "i", "enter"] {
        key(cx, window, k).await?;
    }
    window.update(cx, |s, w, cx| -> Result<()> {
        ensure!(
            s.popup == Some(Popup::InlineEmoji(1)) && s.page().blocks[0].text == "Café : tail",
            "emoji trigger {:?}",
            s.page().blocks[0].text
        );
        ensure!(
            s.fields[1].focus_handle(cx).is_focused(w),
            "filter should remain in document"
        );
        let b = s.header.picker.bounds();
        ensure!(
            (b.size.width - px(INLINE_EMOJI_W)).abs() < px(1.),
            "inline panel {b:?}"
        );
        Ok(())
    })??;
    for k in ["s", "m", "i", "l", "e"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.popup == Some(Popup::InlineEmoji(1))
            && s.slash.query == "smile")?,
        "inline filter state"
    );
    key(cx, window, "enter").await?;
    window.update(cx, |s, _, cx| -> Result<()> {
        let row = &s.page().blocks[0];
        let symbol = row
            .text
            .strip_prefix("Café ")
            .and_then(|text| text.strip_suffix(" tail"))
            .unwrap_or_default();
        ensure!(
            s.popup.is_none()
                && crate::emoji::glyph(symbol).is_some()
                && row.marks.active(0..start, Format::Bold),
            "inline symbol {:?}",
            row.text
        );
        ensure!(
            s.fields[1].read(cx).selected_range.start == start + 1 + symbol.len(),
            "caret after emoji"
        );
        Ok(())
    })??;
    key(cx, window, "ctrl-z").await?;
    window.update(cx, |s, w, cx| -> Result<()> {
        ensure!(
            s.page().blocks[0].text == original,
            "undo left {:?}",
            s.page().blocks[0].text
        );
        s.focus_field(2, 0, w, cx);
        Ok(())
    })??;
    key(cx, window, ":").await?;
    ensure!(
        window.update(cx, |s, _, _| !s.slash.emoji_visible())?,
        "colon alone"
    );
    key(cx, window, "c").await?;
    ensure!(
        window.update(cx, |s, _, _| s.popup == Some(Popup::InlineEmoji(2))
            && s.slash.emoji_visible())?,
        "typing :c opens menu"
    );
    key(cx, window, "escape").await?;
    ensure!(
        window.update(cx, |s, _, _| s.popup.is_none()
            && s.page().blocks[1].text == ":c")?,
        "dismiss keeps the query"
    );
    window.update(cx, |s, w, cx| s.focus_field(1, start, w, cx))?;
    for k in ["/", "i", "n", "l", "i", "n", "e"] {
        key(cx, window, k).await?;
    }
    let actions = window.update(cx, |s, _, cx| s.block_options(1, cx))?;
    ensure!(
        actions.first() == Some(&INSERT_MATH),
        "unexpected ranking {actions:?}"
    );
    key(cx, window, "enter").await?;
    ensure!(
        window.update(cx, |s, _, _| s.equation.field == Some(1)
            && !s.equation.block)?,
        "inline math popup"
    );
    for k in ["x", "enter"] {
        key(cx, window, k).await?;
    }
    window.update(cx, |s, _, _| -> Result<()> {
        let row = &s.page().blocks[0];
        ensure!(
            row.marks.equations().next() == Some((start, "x")) && row.text == "Café\u{fffc} tail",
            "math insertion {:?}",
            row.text
        );
        Ok(())
    })??;
    Ok(())
}

async fn exercise_mentions(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::{Block, Kind, Page, Popup, mention::Target, reference::*, ui::mentions::Choice};
    use gpui::{Focusable, px};
    let (source, dest, heading) = window.update(cx, |s, w, cx| {
        s.create(false, w, cx);
        let dest = s.workspace.pages.len();
        for i in 0..7 {
            s.workspace.pages.push(Page {
                title: format!("Zephyr {i}"),
                blocks: vec![Block::default()].into(),
                ..Default::default()
            });
        }
        let mut blocks: Vec<_> = (0..9).map(|_| Block::default()).collect();
        blocks[6].kind = Kind::Heading;
        blocks[6].text = "Flux heading".into();
        let key = blocks[6].key;
        s.page_mut().blocks = blocks.into();
        s.rebuild(w, cx);
        s.focus_field(1, 0, w, cx);
        s.save(cx);
        (s.id(), dest, key)
    })?;
    cx.background_executor()
        .timer(Duration::from_millis(220))
        .await;
    for k in ["@", "z", "e", "p", "h"] {
        key(cx, window, k).await?;
    }
    window.update(cx, |s, w, cx| -> Result<()> {
        ensure!(
            s.popup == Some(Popup::Mention(1)) && s.slash.query == "zeph",
            "@ filtering {:?}",
            s.page().blocks[0].text
        );
        let panel = s.mentions.panel.bounds();
        ensure!(
            s.fields[1].focus_handle(cx).is_focused(w)
                && panel.size.height > px(0.)
                && (panel.size.width - px(MENTION_WIDTH - 2. * MENU_PAD)).abs() < px(1.1),
            "mention menu {panel:?}"
        );
        ensure!(
            panel.size.height <= w.viewport_size().height * (MENTION_VH / 100.),
            "max height"
        );
        ensure!(
            s.mentions.items[MENTION_LIMIT as usize].action == Choice::More(RESULT_PAGES),
            "collapsed results"
        );
        Ok(())
    })??;
    for _ in 0..MENTION_LIMIT as usize {
        key(cx, window, "down").await?;
    }
    key(cx, window, "enter").await?;
    ensure!(
        window.update(cx, |s, _, _| s.mentions.expanded == Some(RESULT_PAGES)
            && s.mentions.items[6].action == Choice::Pick(Target::Page(dest + 6)))?,
        "expand matching pages"
    );
    for _ in 0..MENTION_LIMIT as usize {
        key(cx, window, "up").await?;
    }
    key(cx, window, "tab").await?;
    let width = window.update(cx, |s, _, cx| -> Result<_> {
        let row = &s.page().blocks[0];
        ensure!(
            row.text == "\u{fffc}"
                && row
                    .marks
                    .mentions()
                    .next()
                    .is_some_and(|(_, m)| m.target == Target::Page(dest)),
            "tab selection {:?} {:?}",
            row.text,
            row.marks
        );
        let field = s.fields[1].read(cx);
        let width =
            field.command_bounds(3).unwrap().left() - field.command_bounds(0).unwrap().left();
        ensure!(width > px(30.), "mention width {width:?}");
        Ok(width)
    })??;
    key(cx, window, "ctrl-z").await?;
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[0].text.is_empty())?,
        "single undo clears query"
    );
    key(cx, window, "ctrl-shift-z").await?;
    window.update(cx, |s, _, cx| {
        s.workspace.pages[dest].title = "Zephyr with a longer title".into();
        s.save(cx);
    })?;
    cx.background_executor()
        .timer(Duration::from_millis(240))
        .await;
    let at = window.update(cx, |s, _, cx| -> Result<_> {
        let f = s.fields[1].read(cx);
        let start = f.command_bounds(0).unwrap();
        ensure!(
            f.command_bounds(3)
                .is_some_and(|b| b.left() - start.left() > width),
            "renamed mention resized"
        );
        Ok(gpui::point(start.left() + px(28.), start.center().y))
    })??;
    pointer(cx, window, at, at).await?;
    window.update(cx, |s, w, cx| -> Result<()> {
        ensure!(s.id() == dest, "mention opens target");
        s.open(source, false, w, cx);
        s.focus_field(2, 0, w, cx);
        Ok(())
    })??;
    for k in ["@", "f", "l", "u", "x", "enter"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[1]
            .marks
            .mentions()
            .next()
            .is_some_and(|(_, m)| m.target == Target::Heading(heading)))?,
        "heading selection"
    );
    window.update(cx, |s, w, cx| s.focus_field(3, 0, w, cx))?;
    for k in ["/", "d", "a", "t", "e", "enter", "enter"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[2]
            .marks
            .mentions()
            .next()
            .is_some_and(|(_, m)| matches!(m.target,Target::Date(v) if !v.remind)))?,
        "date command"
    );
    window.update(cx, |s, w, cx| s.focus_field(4, 0, w, cx))?;
    for k in ["@", "m", "e"] {
        key(cx, window, k).await?;
    }
    window.update(cx, |s, _, _| -> Result<()> {
        ensure!(
            s.mentions.items[s.selected].action == Choice::Pick(Target::Person),
            "person match {:?} {:?}",
            s.slash.query,
            s.mentions
                .items
                .iter()
                .map(|entry| entry.action)
                .collect::<Vec<_>>()
        );
        Ok(())
    })??;
    key(cx, window, "enter").await?;
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[3]
            .marks
            .mentions()
            .next()
            .is_some_and(|(_, m)| m.target == Target::Person))?,
        "local person"
    );
    window.update(cx, |s, w, cx| s.focus_field(5, 0, w, cx))?;
    for k in ["[", "[", "x", "y", "q", "z", "]", "]"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.mentions.creating)?,
        "closing brackets starts create-in"
    );
    for k in ["z", "e", "p", "h", "enter"] {
        key(cx, window, k).await?;
    }
    window.update(cx, |s, _, _| -> Result<()> {
        let child = s.workspace.pages.len() - 1;
        ensure!(
            s.workspace.pages[child].title == "xyqz" && s.workspace.parent_of(child) == Some(dest),
            "created under chosen destination"
        );
        ensure!(
            s.page().blocks[4]
                .marks
                .mentions()
                .next()
                .is_some_and(|(_, m)| m.target == Target::Page(child)),
            "linked new page"
        );
        Ok(())
    })??;
    window.update(cx, |s, w, cx| s.focus_field(6, 0, w, cx))?;
    for k in ["+", "z", "e", "p", "h", "enter"] {
        key(cx, window, k).await?;
    }
    window.update(cx, |s, _, cx| -> Result<()> {
        ensure!(
            s.page().blocks[5]
                .marks
                .mentions()
                .next()
                .is_some_and(|(_, m)| m.target == Target::Page(dest)),
            "plus links a page"
        );
        ensure!(
            s.workspace.visible_text(&s.page().blocks[0]) == "Zephyr with a longer title",
            "search sees renamed target"
        );
        s.page_mut().locked = true;
        s.save(cx);
        cx.notify();
        Ok(())
    })??;
    cx.background_executor()
        .timer(Duration::from_millis(180))
        .await;
    window.update(cx, |s, w, cx| {
        s.page_mut().locked = false;
        s.save(cx);
        s.focus_field(8, 0, w, cx);
        cx.notify();
    })?;
    for k in ["@", "m", "e", "escape"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.popup.is_none()
            && s.page().blocks[7].text == "@me")?,
        "dismiss keeps literal text"
    );
    Ok(())
}

async fn exercise_dates(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::{Popup, mention::Target, reference::*, ui::date_menu::Action};
    use gpui::px;
    async fn choose(cx: &mut AsyncApp, window: WindowHandle<Nori>, action: Action) -> Result<()> {
        let at = window.update(cx, |s, _, _| {
            s.date_menu.controls[action as usize].bounds().center()
        })?;
        pointer(cx, window, at, at).await?;
        Ok(())
    }
    window.update(cx, |s, w, cx| {
        s.create(false, w, cx);
        s.focus_field(1, 0, w, cx);
    })?;
    cx.background_executor()
        .timer(Duration::from_millis(200))
        .await;
    for k in ["@", "t", "o", "d", "a", "y", "enter"] {
        key(cx, window, k).await?;
    }
    let at = window.update(cx, |s, _, cx| -> Result<_> {
        ensure!(
            s.page().blocks[0]
                .marks
                .mentions()
                .any(|(_, m)| matches!(m.target, Target::Date(_))),
            "missing today token"
        );
        let start = s.fields[1].read(cx).command_bounds(0).unwrap();
        Ok(gpui::point(start.left() + px(12.), start.center().y))
    })??;
    pointer(cx, window, at, at).await?;
    let day = window.update(cx, |s, _, _| -> Result<_> {
        let panel = s.date_menu.panel.bounds();
        ensure!(
            s.popup == Some(Popup::DateMention)
                && (panel.size.width - px(7. * DAY_SIZE + 2. * (DAY_PAD + MENU_PAD))).abs()
                    < px(1.1),
            "date panel {panel:?}"
        );
        let grid = &s.date_menu.grid;
        let week = grid.bounds_for_item(4).unwrap();
        Ok(week.center())
    })??;
    pointer(cx, window, day, day).await?;
    choose(cx, window, Action::End).await?;
    ensure!(
        window.update(cx, |s, _, _| s.date_menu.value.options.end.is_some())?,
        "date range"
    );
    choose(cx, window, Action::Time).await?;
    ensure!(
        window.update(cx, |s, _, _| s.date_menu.value.time.is_some()
            && s.date_menu.value.options.end_time.is_some())?,
        "time"
    );
    choose(cx, window, Action::Format).await?;
    ensure!(
        window.update(cx, |s, _, _| s.date_menu.sub == Some(Action::Format))?,
        "date format options"
    );
    for k in ["down", "enter"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.date_menu.value.date_mode() == 0)?,
        "date format"
    );
    choose(cx, window, Action::Zone).await?;
    for k in ["t", "o", "k", "y", "o", "enter"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.date_menu.value.zone().iana_name()
            == Some("Asia/Tokyo"))?,
        "time zone"
    );
    choose(cx, window, Action::Alarm).await?;
    for k in ["down", "down", "enter"] {
        key(cx, window, k).await?;
    }
    window.update(cx, |s, _, _| -> Result<()> {
        let v = s.date_menu.value;
        ensure!(
            v.alarm_index() == 2 && v.timestamp().is_some(),
            "alarm {v:?}"
        );
        let loaded: Workspace = serde_json::from_slice(&serde_json::to_vec(&s.workspace)?)?;
        ensure!(
            loaded.pages[s.id()].blocks[0]
                .marks
                .mentions()
                .any(|(_, m)| m.target == Target::Date(v)),
            "date menu round trip"
        );
        Ok(())
    })??;
    choose(cx, window, Action::Clear).await?;
    ensure!(
        window.update(cx, |s, _, _| s.popup.is_none()
            && s.page().blocks[0].text.is_empty())?,
        "clear date"
    );
    key(cx, window, "ctrl-z").await?;
    ensure!(
        window.update(cx, |s, _, _| s.page().blocks[0]
            .marks
            .mentions()
            .next()
            .is_some())?,
        "undo clear"
    );
    window.update(cx, |s, w, cx| {
        s.create(false, w, cx);
        s.focus_field(1, 0, w, cx);
    })?;
    for k in [
        "@", "t", "m", "space", "a", "t", "space", "1", "-", "4", "p", "m", "enter",
    ] {
        key(cx, window, k).await?;
    }
    ensure!(window.update(cx, |s,_,_| s.page().blocks[0].marks.mentions().any(|(_,m)|matches!(m.target,Target::Date(when) if when.time.is_some_and(|t|t.hour()==13) && when.options.end_time.is_some_and(|t|t.hour()==16) && when.options.end==Some(when.date))))?, "inline date range via keyboard");
    Ok(())
}

async fn exercise_hover(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::{
        Block, Kind,
        mention::{Mention, Target},
        reference::*,
    };
    use gpui::{Focusable, PlatformInput, ScrollEvent, point, px};
    const URL: &str = "https://example.com/hover";
    window.update(cx, |s, w, cx| {
        s.create(false, w, cx);
        let id = s.id();
        s.page_mut().title = "Hover destination".into();
        s.page_mut().icon = "🌲".into();
        s.page_mut().blocks = vec![
            Block {
                kind: Kind::Heading,
                text: "Heading".into(),
                ..Default::default()
            },
            Block {
                kind: Kind::Callout,
                color: crate::block::Color::named("Blue background"),
                ..Default::default()
            },
            Block {
                level: 1,
                kind: Kind::Quote,
                ..Default::default()
            },
            Block {
                level: 2,
                kind: Kind::Todo(true),
                text: "Body text".into(),
                ..Default::default()
            },
        ]
        .into();
        let heading = s.page().blocks[0].key;
        s.save(cx);
        s.create(false, w, cx);
        let mut page = Block {
            text: "see \u{fffc} and \u{fffc}".into(),
            ..Default::default()
        };
        for (at, target) in [(4, Target::Page(id)), (12, Target::Heading(heading))] {
            page.marks.apply(at..at + 3, |m| {
                m.mention = Some(Box::new(Mention {
                    target,
                    label: "destination".to_owned(),
                }))
            });
        }
        let mut link = Block {
            text: "Look at the link here".into(),
            ..Default::default()
        };
        link.marks.apply(8..16, |m| m.link = Some(URL.into()));
        link.marks.apply(12..16, |m| m.bold = true);
        s.page_mut().blocks = vec![link, page, Block::default()].into();
        s.rebuild(w, cx);
        s.focus_field(3, 0, w, cx);
        s.save(cx);
    })?;
    let wait = |ms| Duration::from_millis(ms);
    cx.background_executor().timer(wait(220)).await;
    let (page, heading, link, away) = window.update(cx, |s, _, cx| {
        let pos =
            |field: usize, index: usize| s.fields[field].read(cx).command_bounds(index).unwrap();
        (
            pos(2, 4),
            pos(2, 12),
            pos(1, 8),
            pos(3, 0).center() + point(px(70.), px(0.)),
        )
    })?;
    let on = |b: gpui::Bounds<gpui::Pixels>| point(b.left() + px(9.), b.center().y);
    hover_at(cx, window, on(page).x.into(), on(page).y.into()).await?;
    cx.background_executor().timer(wait(95)).await;
    ensure!(
        window.update(cx, |s, _, _| s.hover.waiting() && !s.hover.visible())?,
        "page hover should be delayed"
    );
    hover_at(cx, window, away.x.into(), away.y.into()).await?;
    cx.background_executor()
        .timer(wait(TOKEN_OPEN_MS as u64))
        .await;
    ensure!(
        window.update(cx, |s, _, _| !s.hover.waiting() && !s.hover.visible())?,
        "stale hover opened"
    );
    hover_at(cx, window, on(page).x.into(), on(page).y.into()).await?;
    cx.background_executor()
        .timer(wait(TOKEN_OPEN_MS as u64 + 150))
        .await;
    window.update(cx, |s, w, cx| -> Result<()> {
        let b = s.hover.panel.bounds();
        ensure!(
            s.hover.visible()
                && (b.size.width - px(TOKEN_CARD_W)).abs() < px(1.1)
                && b.size.height > px(TOKEN_CONTENT + TOKEN_COVER)
                && (b.top() - page.bottom() - px(TOKEN_GAP)).abs() < px(1.2)
                && (b.left() - page.left()).abs() < px(1.1),
            "page hover {b:?} at {page:?}"
        );
        let nested = w.painted_quads().iter().find_map(|q| {
            let bounds = q.bounds.map(|v| px(v.0 / w.scale_factor()));
            (b.contains(&bounds.center())
                && bounds.size.width > px(TOKEN_CARD_W / 2.)
                && bounds.size.height > px(TOKEN_RENDERER)
                && bounds.size.height < px(TOKEN_COVER)
                && q.background.as_solid().is_some_and(|color| color.s > 0.2))
            .then_some(bounds)
        });
        ensure!(nested.is_some(), "nested callout missing from page hover");
        if std::env::var_os("NORI_TEST_PREVIEW").is_some() {
            w.render_to_image()?.save("target/hover-nested.png")?;
        }
        ensure!(
            s.fields[3].read(cx).focus_handle(cx).is_focused(w),
            "preview moved focus"
        );
        Ok(())
    })??;
    cx.update_window(window.into(), |_, w, cx| {
        w.dispatch_event(
            PlatformInput::Scroll(ScrollEvent {
                position: on(page),
                ..Default::default()
            }),
            cx,
        )
    })?;
    ensure!(
        !window.update(cx, |s, _, _| s.hover.visible())?,
        "wheel dismissal"
    );
    hover_at(cx, window, on(heading).x.into(), on(heading).y.into()).await?;
    cx.background_executor()
        .timer(wait(TOKEN_OPEN_MS as u64 + 100))
        .await;
    ensure!(
        window.update(cx, |s, _, _| s.hover.visible()
            && (s.hover.panel.bounds().left() - heading.left()).abs() < px(1.1))?,
        "heading anchor"
    );
    hover_at(cx, window, on(link).x.into(), on(link).y.into()).await?;
    cx.background_executor().timer(wait(90)).await;
    let copy = window.update(cx, |s, _, _| -> Result<_> {
        let b = s.hover.panel.bounds();
        ensure!(
            s.hover.visible()
                && (b.left() - link.left()).abs() < px(1.1)
                && (b.top() - link.bottom() - px(TOKEN_GAP)).abs() < px(1.2)
                && b.size.height < px(TOKEN_CONTENT),
            "immediate link popup {b:?} at {link:?}"
        );
        Ok(s.hover.copy.bounds().center())
    })??;
    hover_at(cx, window, copy.x.into(), copy.y.into()).await?;
    cx.background_executor()
        .timer(wait(TOKEN_CLOSE_MS as u64 + 100))
        .await;
    ensure!(
        window.update(cx, |s, _, _| s.hover.visible())?,
        "pointer over copy keeps popup open"
    );
    pointer(cx, window, copy, copy).await?;
    ensure!(
        window.update(cx, |s, _, cx| !s.hover.visible()
            && crate::clipboard::read(cx).and_then(|x| x.text()).as_deref()
                == Some(URL))?,
        "link copy"
    );
    hover_at(cx, window, on(link).x.into(), on(link).y.into()).await?;
    cx.background_executor().timer(wait(110)).await;
    let edit = window.update(cx, |s, _, _| s.hover.edit.bounds().center())?;
    pointer(cx, window, edit, edit).await?;
    window.update(cx, |s, _, cx| -> Result<()> {
        ensure!(
            s.editor_state.link_field == Some(1)
                && !s.hover.visible()
                && s.links.title.read(cx).content.as_ref() == "the link"
                && s.links.query.read(cx).content.as_ref() == URL,
            "hover edit range"
        );
        Ok(())
    })??;
    key(cx, window, "escape").await?;
    hover_at(cx, window, away.x.into(), away.y.into()).await?;
    window.update(cx, |s, _, cx| {
        s.page_mut().locked = true;
        s.editor_state.bar.hide();
        s.save(cx);
        cx.notify();
    })?;
    cx.background_executor().timer(wait(235)).await;
    hover_at(cx, window, on(link).x.into(), on(link).y.into()).await?;
    cx.background_executor().timer(wait(120)).await;
    ensure!(
        window.update(cx, |s, _, _| s.hover.visible()
            && s.hover.copy.bounds().size.width > px(0.)
            && s.hover.edit.bounds().size.width == px(0.))?,
        "locked link should be copy-only"
    );
    hover_at(cx, window, away.x.into(), away.y.into()).await?;
    cx.background_executor()
        .timer(wait(TOKEN_CLOSE_MS as u64 + 75))
        .await;
    ensure!(
        !window.update(cx, |s, _, _| s.hover.visible())?,
        "delayed dismissal"
    );
    let old = window.update(cx, |s, w, cx| {
        s.page_mut().locked = false;
        s.save(cx);
        let old = s.active;
        s.create(true, w, cx);
        old
    })?;
    cx.background_executor().timer(wait(260)).await;
    let (active, inactive) = window.update(cx, |s, _, _| {
        (
            s.tabs[s.active].ui.bounds.bounds(),
            s.tabs[old].ui.bounds.bounds(),
        )
    })?;
    hover_at(
        cx,
        window,
        active.center().x.into(),
        active.center().y.into(),
    )
    .await?;
    ensure!(
        window.update(cx, |s, _, _| !s.hover.waiting() && !s.hover.visible())?,
        "active tab should not preview"
    );
    hover_at(
        cx,
        window,
        inactive.center().x.into(),
        inactive.center().y.into(),
    )
    .await?;
    cx.background_executor()
        .timer(wait(TOKEN_OPEN_MS as u64 + 120))
        .await;
    window.update(cx, |s, _, _| -> Result<()> {
        let b = s.hover.panel.bounds();
        ensure!(
            s.hover.visible()
                && s.active != old
                && (b.size.width - px(TOKEN_CARD_W)).abs() < px(1.1)
                && (b.top() - inactive.bottom() - px(TOKEN_GAP)).abs() < px(1.2),
            "inactive tab hover {b:?} at {inactive:?}"
        );
        Ok(())
    })??;
    pointer(cx, window, inactive.center(), inactive.center()).await?;
    ensure!(
        window.update(cx, |s, _, _| s.active == old && !s.hover.visible())?,
        "switch clears preview"
    );
    let cell = crate::table::Coord {
        block: 0,
        row: 0,
        col: 1,
    };
    let destination = window.update(cx, |s, w, cx| {
        let destination = format!("nori://local/page/{}", s.id());
        s.create(false, w, cx);
        let mut table = crate::table::Table::default();
        table.rows[0][1].text = "Visit".into();
        table.rows[0][1]
            .marks
            .apply(0..5, |m| m.link = Some(destination.clone()));
        s.page_mut().blocks = vec![
            Block {
                kind: Kind::Table,
                table: Some(Box::new(table)),
                ..Default::default()
            },
            Block::default(),
        ]
        .into();
        s.rebuild(w, cx);
        s.focus_field(2, 0, w, cx);
        s.save(cx);
        destination
    })?;
    cx.background_executor().timer(wait(230)).await;
    let label = window.update(cx, |s, _, cx| {
        s.tables
            .field(cell)
            .unwrap()
            .read(cx)
            .command_bounds(0)
            .unwrap()
    })?;
    hover_at(cx, window, on(label).x.into(), on(label).y.into()).await?;
    cx.background_executor().timer(wait(150)).await;
    let edit = window.update(cx, |s, _, _| s.hover.edit.bounds().center())?;
    ensure!(edit.x > px(0.), "table link edit control");
    pointer(cx, window, edit, edit).await?;
    ensure!(
        window.update(cx, |s, _, cx| s.tables.rich == Some(cell)
            && s.editor_state.link_field == Some(1)
            && s.links.title.read(cx).content.as_ref() == "Visit"
            && s.links.query.read(cx).content.as_ref() == destination)?,
        "wrong cell selected"
    );
    for k in ["g", "o", "escape"] {
        key(cx, window, k).await?;
    }
    ensure!(
        window.update(cx, |s, _, _| s.table(0).rows[0][1].text == "go"
            && s.table(0).rows[0][1].marks.link_at(0)
                == Some((0..2, destination.clone()))
            && s.page().blocks[0].text.is_empty())?,
        "link title edit should only change the original cell"
    );
    Ok(())
}

async fn exercise_backlinks(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::{Block, Kind, Page, Popup, reference::*};
    use gpui::px;
    let settle = Duration::from_millis(275);
    let (dest, first, origin) = window.update(cx, |s, w, cx| {
        s.create(false, w, cx);
        s.page_mut().title = "Linked target".into();
        let dest = s.id();
        let first = s.workspace.pages.len();
        for i in 0..12 {
            s.workspace.pages.push(Page {
                title: format!("Source {i}"),
                edited: Some(100 - i),
                blocks: vec![
                    Block::default(),
                    Block {
                        kind: Kind::PageLink,
                        target: Some(dest),
                        ..Default::default()
                    },
                ]
                .into(),
                ..Default::default()
            });
        }
        s.save(cx);
        (dest, first, s.workspace.pages[first].blocks[1].key)
    })?;
    cx.background_executor().timer(settle).await;
    let controls = window.update(cx, |s, _, _| s.header.controls.bounds().center())?;
    hover_at(cx, window, controls.x.into(), controls.y.into()).await?;
    cx.background_executor().timer(settle).await;
    let button = window.update(cx, |s, _, _| s.header.backlinks.button.bounds())?;
    ensure!(button.size.width > px(0.), "no backlinks control");
    pointer(cx, window, button.center(), button.center()).await?;
    cx.background_executor().timer(settle).await;
    let more = window.update(cx, |s, _, _| -> Result<_> {
        let panel = s.header.backlinks.panel.bounds();
        ensure!(
            s.popup == Some(Popup::Backlinks)
                && (panel.size.width - px(BACKLINK_W)).abs() < px(1.1)
                && (panel.left() - button.left()).abs() < px(1.1)
                && (panel.top() - button.bottom()).abs() < px(1.1),
            "backlinks popup {panel:?} on {button:?}"
        );
        let state = &s.header.backlinks;
        ensure!(
            state.limit == 10
                && state.list.bounds_for_item(10).is_some()
                && state.list.bounds_for_item(11).is_none(),
            "expected first batch and more"
        );
        Ok(state.more.bounds().center())
    })??;
    pointer(cx, window, more, more).await?;
    ensure!(
        window.update(cx, |s, _, _| s
            .header
            .backlinks
            .list
            .bounds_for_item(11)
            .is_some()
            && s.header.backlinks.list.bounds_for_item(12).is_none())?,
        "second batch"
    );
    key(cx, window, "escape").await?;
    ensure!(
        window.update(cx, |s, _, _| s.id() == dest && s.popup.is_none())?,
        "escape"
    );
    cx.background_executor().timer(settle).await;
    hover_at(cx, window, controls.x.into(), controls.y.into()).await?;
    cx.background_executor().timer(settle).await;
    pointer(cx, window, button.center(), button.center()).await?;
    cx.background_executor().timer(settle).await;
    let row = window.update(cx, |s, _, _| {
        s.header.backlinks.list.bounds_for_item(0).unwrap().center()
    })?;
    pointer(cx, window, row, row).await?;
    ensure!(
        window.update(cx, |s, _, _| s.id() == first
            && s.popup.is_none()
            && s.editor_state.halo == Some(origin))?,
        "click should reveal the originating block"
    );
    let tabs = window.update(cx, |s, w, cx| {
        s.open(dest, false, w, cx);
        s.page_mut().locked = true;
        s.save(cx);
        s.tabs.len()
    })?;
    cx.background_executor().timer(settle).await;
    hover_at(cx, window, controls.x.into(), controls.y.into()).await?;
    cx.background_executor().timer(settle).await;
    let locked = window.update(cx, |s, _, _| s.header.backlinks.button.bounds().center())?;
    pointer(cx, window, locked, locked).await?;
    cx.background_executor().timer(settle).await;
    key(cx, window, "down").await?;
    key(cx, window, "ctrl-enter").await?;
    ensure!(
        window.update(cx, |s, _, _| s.id() == first
            && s.tabs.len() == tabs + 1
            && s.workspace.pages[dest].locked)?,
        "backlink in new tab on a locked page"
    );
    Ok(())
}

fn column_fixture() -> Workspace {
    use crate::{Block, notion::Presentation::*};
    let mut ws = Workspace::sample();
    let mut blocks = vec![Block {
        presentation: Some(Group),
        ..Default::default()
    }];
    for n in 0..3 {
        blocks.push(Block {
            presentation: Some(Column(None)),
            level: 1,
            ..Default::default()
        });
        blocks.push(Block {
            level: 2,
            image: Some(crate::notion::media::Picture {
                path: format!(
                    "file:{}",
                    std::env::current_dir()
                        .unwrap()
                        .join("assets/phoenix.png")
                        .display()
                ),
                width: 1024,
                height: 1024,
            }),
            ..Default::default()
        });
        for _ in 0..=n {
            blocks.push(Block {
                kind: crate::Kind::Todo(false),
                level: 2,
                text: format!("Track {}", n + 1),
                ..Default::default()
            });
        }
    }
    blocks.push(Block {
        kind: crate::Kind::Heading,
        text: "After columns".into(),
        ..Default::default()
    });
    ws.pages[0].blocks = blocks.into();
    ws.tabs = vec![0];
    ws.active_tab = Some(0);
    ws
}

async fn exercise_columns(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use gpui::{point, px};
    let custom = std::env::var_os("NORI_COLUMN_FIXTURE").is_some();
    // A debug build decodes all GIF frames before presenting its first frame.
    cx.background_executor()
        .timer(Duration::from_millis(if custom { 12000 } else { 1900 }))
        .await;
    if custom && std::env::var_os("NORI_VIEW_PREVIEW").is_some() {
        let positions=window.update(cx,|s,_,_|s.page().blocks.iter().enumerate().filter_map(|(i,b)|matches!(&b.presentation,Some(crate::notion::Presentation::Card{kind,..}) if kind=="child_database").then_some(i)).collect::<Vec<_>>())?;
        ensure!(positions.len() >= 2, "expected two views");
        for (n, idx) in positions.into_iter().enumerate() {
            window.update(cx, |s, _, cx| {
                s.scroll.scroll_to_top_of_item(idx + 2);
                cx.notify();
            })?;
            cx.background_executor()
                .timer(Duration::from_millis(500))
                .await;
            window.update(cx, |s, w, _| -> Result<()> {
                w.render_to_image()?
                    .save(format!("target/native-view-{n}.png"))?;
                let h = s.scroll.bounds_for_item(idx + 2).unwrap().size.height;
                eprintln!("view {n} height {h:?}");
                ensure!(h > px(100.), "inline view missing");
                Ok(())
            })??;
        }
        return Ok(());
    }
    let click = window.update(cx, |s, w, cx| -> Result<_> {
        if custom {
            ensure!(
                !s.workspace.notion[&s.id()].dirty(s.page()),
                "local layout changed the sync baseline"
            );
            w.render_to_image()?.save("target/columns-preview.png")?;
        }
        let p = s.page();
        let rows: Vec<_> = p
            .blocks
            .iter()
            .enumerate()
            .filter(|(_, b)| b.image.is_some())
            .take(3)
            .map(|(i, _)| s.scroll.bounds_for_item(i + 2).unwrap())
            .collect();
        eprintln!("card rows {rows:?}");
        ensure!(
            rows.len() == 3
                && rows[0].size.height > px(90.)
                && rows
                    .windows(2)
                    .all(|pair| (pair[0].top() - pair[1].top()).abs() < px(2.)
                        && pair[0].right() < pair[1].left()),
            "expected three adjacent images"
        );
        let group = p
            .blocks
            .iter()
            .position(|b| matches!(b.presentation, Some(crate::notion::Presentation::Group)))
            .unwrap();
        let end = p.tree_end(group);
        let y = s.scroll.bounds_for_item(end + 2).unwrap().top();
        ensure!(
            (group + 1..end)
                .all(|i| s.scroll.bounds_for_item(i + 2).unwrap().bottom() <= y + px(1.)),
            "overlapping column group"
        );
        if custom {
            return Ok(None);
        }
        let index = p
            .blocks
            .iter()
            .rposition(|b| b.kind == crate::Kind::Todo(false))
            .unwrap();
        s.scroll.scroll_to_top_of_item(index + 2);
        cx.notify();
        Ok(Some(index))
    })??;
    if let Some(index) = click {
        cx.background_executor()
            .timer(Duration::from_millis(350))
            .await;
        let spot = window.update(cx, |s, _, _| {
            let bounds = s.scroll.bounds_for_item(index + 2).unwrap();
            eprintln!(
                "checkbox bounds {:?} offset {:?} viewport {:?}",
                bounds,
                s.scroll.offset(),
                s.scroll.bounds()
            );
            point(
                bounds.left() + px(crate::ui::gutter::GUTTER + crate::reference::LIST_COLUMN / 2.),
                bounds.center().y,
            ) + s.scroll.offset()
        })?;
        pointer(cx, window, spot, spot).await?;
        ensure!(
            window.update(cx, |s, _, _| s.page().blocks[index].kind
                == crate::Kind::Todo(true))?,
            "checkbox went to wrong column"
        );
    }
    Ok(())
}

// Use a contrasting cover to detect square image corners, including partway
// through a scroll. Inspect actual pixels at the current Windows display scale.
async fn exercise_edges(cx: &mut AsyncApp, window: WindowHandle<Nori>) -> Result<()> {
    use crate::{Popup, reference::*, theme::Theme};
    use gpui::{point, px};
    let path = std::env::temp_dir().join(format!("preview-{}.png", uuid::Uuid::new_v4()));
    image::RgbaImage::from_pixel(150, 300, image::Rgba([246, 24, 176, 255])).save(&path)?;
    let settle = Duration::from_millis(425);
    let capture = std::env::var_os("NORI_TEST_PREVIEW").is_some();
    for (name, theme) in [("light", Theme::Light), ("dark", Theme::Dark)] {
        window.update(cx, |s, w, cx| {
            s.workspace.preferences.theme = theme;
            s.workspace.search_preview = true;
            s.workspace.search_filters = true;
            s.create(false, w, cx);
            s.page_mut().title = "Preview edges".into();
            s.page_mut().cover = format!("file:{}", path.display());
            s.page_mut().blocks = (0..38)
                .map(|i| crate::Block {
                    text: format!("Paragraph {}", i + 1),
                    ..Default::default()
                })
                .collect();
            s.workspace.visit(s.id());
            s.activate(w, cx);
            cx.notify();
        })?;
        cx.background_executor().timer(settle).await;
        hover_at(cx, window, 800., 150.).await?;
        cx.background_executor().timer(settle).await;
        let button = window.update(cx, |s, _, _| s.header.reposition_button.bounds())?;
        ensure!(button.size.width > px(1.), "cover toolbar missing");
        pointer(cx, window, button.center(), button.center()).await?;
        cx.background_executor().timer(settle).await;
        pointer(
            cx,
            window,
            point(px(800.), px(200.)),
            point(px(800.), px(145.)),
        )
        .await?;
        let save = window.update(cx, |s, _, _| s.header.position_save.bounds().center())?;
        pointer(cx, window, save, save).await?;
        ensure!(
            window.update(cx, |s, _, _| s.page().cover_y() > 0.5)?,
            "cover position did not change"
        );
        key(cx, window, "ctrl-p").await?;
        for offset in [0, 32] {
            window.update(cx, |s, _, cx| {
                s.search
                    .preview
                    .set_offset(point(px(0.), px(-(offset as f32))));
                cx.notify();
            })?;
            cx.background_executor().timer(settle).await;
            window.update(cx, |s, w, _| -> Result<()> {
                let b = s.search.preview.bounds();
                let frame = w.render_to_image()?;
                if capture {
                    frame.save(format!("target/edges-{name}-{offset}.png"))?;
                }
                ensure!(
                    b.size.width > px(150.) && s.popup == Some(Popup::Search),
                    "no search preview"
                );
                let scale = w.scale_factor();
                let pixel = |x: gpui::Pixels, y: gpui::Pixels| {
                    frame
                        .get_pixel(
                            (f32::from(x) * scale).round() as u32,
                            (f32::from(y) * scale).round() as u32,
                        )
                        .0
                };
                let cover = |p: [u8; 4]| p[0] > 180 && p[1] < 70 && p[2] > 100;
                let mid = b.center().x;
                ensure!(
                    cover(pixel(mid, b.top() + px(5.))),
                    "missing preview cover {name} {b:?}"
                );
                ensure!(
                    !cover(pixel(mid, b.top() + px(CARD_COVER - offset as f32 + 6.))),
                    "cover behind title {name}"
                );
                for x in [b.left() + px(1.), b.right() - px(2.)] {
                    ensure!(
                        !cover(pixel(x, b.top() + px(1.))),
                        "square preview corner {name} at scroll {offset}"
                    );
                }
                Ok(())
            })??;
        }
        key(cx, window, "escape").await?;
        cx.background_executor().timer(settle).await;
        let shortcut = window.update(cx, |s, _, _| s.app_menu.beta.bounds().center())?;
        pointer(cx, window, shortcut, shortcut).await?;
        cx.background_executor().timer(settle).await;
        window.update(cx, |s, w, _| -> Result<()> {
            ensure!(s.popup == Some(Popup::Settings), "settings not open");
            let b = s.settings.modal.bounds();
            let scale = w.scale_factor();
            let frame = w.render_to_image()?;
            if capture {
                frame.save(format!("target/edges-{name}-settings.png"))?;
            }
            let pixel = |x: gpui::Pixels, y: gpui::Pixels| {
                frame
                    .get_pixel(
                        (f32::from(x) * scale).round() as u32,
                        (f32::from(y) * scale).round() as u32,
                    )
                    .0
            };
            for (x, inner) in [
                (b.left() + px(1.), b.left() + px(PREF_R + 2.)),
                (b.right() - px(2.), b.right() - px(PREF_R + 2.)),
            ] {
                for y in [b.top() + px(1.), b.bottom() - px(2.)] {
                    ensure!(
                        pixel(x, y) != pixel(inner, y),
                        "square settings corner {name} at {x:?} {y:?}"
                    );
                }
            }
            Ok(())
        })??;
        key(cx, window, "escape").await?;
        cx.background_executor().timer(settle).await;
    }
    std::fs::remove_file(path)?;
    Ok(())
}
