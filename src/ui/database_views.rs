//! Inline views project the cached source table. Row positions are never page identities.
use super::*;
mod layouts;
use crate::theme::{border, is_light};
use crate::{
    notion::{Presentation, database::Index},
    table::{Area, Coord, Table},
};
use layouts::Records;

fn pill(value: &str, tint: &str) -> Div {
    let (dark, light) = match tint {
        "red" => (0x96443e, 0xf9dedc),
        "purple" => (0x644c7b, 0xe9def5),
        "pink" => (0x873b60, 0xf6ddea),
        "orange" => (0x8a512f, 0xfbe3cd),
        "yellow" => (0x80642c, 0xffedbf),
        "blue" => (0x315c87, 0xd3e6f8),
        "green" => (0x366751, 0xd6ecdf),
        "brown" => (0x654e40, 0xeadfda),
        _ => (0x363533, 0xebeae8),
    };
    div()
        .max_w_full()
        .truncate()
        .text_size(px(12.))
        .line_height(px(19.))
        .px(px(6.))
        .rounded(px(4.))
        .text_color(rgb(TEXT))
        .bg(gpui::rgb(if is_light() { light } else { dark }))
        .child(value.to_owned())
}
fn prop(db: Option<&Index>, c: usize, value: &str, uid: usize, cx: &mut Context<Nori>) -> Div {
    let kind = db.map_or(
        if c == 1 {
            "url"
        } else if c == 2 {
            "multi_select"
        } else {
            ""
        },
        |db| db.kind(c),
    );
    if matches!(kind, "multi_select" | "status" | "select") && value != "Unavailable" {
        return row().gap(px(6.)).flex_wrap().children(
            value
                .split(", ")
                .filter(|v| !v.is_empty())
                .map(|v| pill(v, db.map_or("default", |d| d.color(c, v)))),
        );
    }
    if kind == "url"
        && (value.starts_with("https://") || value.starts_with("http://"))
        && crate::editor::valid_link(value)
    {
        let link = value.to_owned();
        let shown = value
            .split_once("://")
            .unwrap()
            .1
            .trim_start_matches("www.")
            .to_owned();
        return div().min_w_0().truncate().child(
            div()
                .id(("db-url", uid))
                .truncate()
                .underline()
                .cursor_pointer()
                .child(shown)
                .on_click(cx.listener(move |s, _, w, cx| {
                    cx.stop_propagation();
                    s.follow_link(&link, w, cx);
                })),
        );
    }
    div().truncate().child(value.to_owned())
}

fn preview(page: Option<&Page>, h: f32) -> Div {
    let mut cover = div()
        .relative()
        .w_full()
        .h(px(h))
        .flex_shrink_0()
        .rounded_t(px(9.))
        .overflow_hidden()
        .bg(gpui::rgb(if is_light() { 0xf5f5f4 } else { 0x2c2c2c }));
    if let Some(p) = page {
        let first = p
            .blocks
            .iter()
            .find(|b| b.image.is_some() || !b.text.trim().is_empty());
        if let Some(path) = first
            .and_then(|b| b.image.as_ref())
            .and_then(|pic| crate::emoji::local_path(&pic.path))
            .or_else(|| crate::emoji::local_path(&p.cover))
        {
            cover = cover.child(
                img(path)
                    .absolute()
                    .inset_0()
                    .size_full()
                    .rounded_t(px(9.))
                    .object_fit(ObjectFit::Cover),
            );
        } else if let Some(b) = first.filter(|b| !b.text.starts_with('[')) {
            cover = cover.child(
                div()
                    .p(px(14.))
                    .text_size(px(12.))
                    .line_height(px(18.))
                    .text_color(rgb(LABEL))
                    .line_clamp(4)
                    .child(b.text.clone()),
            );
        }
    }
    cover
}
fn gallery_grid(width: f32) -> (Div, f32) {
    let n = (((width + 16.) / 196.).floor() as u16).clamp(1, 12);
    let card = (width + 16.) / f32::from(n) - 16.;
    (
        div().w_full().grid().grid_cols(n).gap(px(16.)).pt(px(14.)),
        (card * 0.5625).clamp(74., 220.),
    )
}
fn card(
    table: &Table,
    r: usize,
    cols: &[(usize, f32)],
    db: Option<&Index>,
    p: Option<&Page>,
    h: f32,
    cx: &mut Context<Nori>,
) -> Stateful<Div> {
    let cells = &table.rows[r];
    let mut info = column().p(px(11.)).gap(px(8.)).child(
        row()
            .gap(px(7.))
            .items_start()
            .when_some(p.filter(|p| !p.icon.is_empty()), |e, p| {
                e.child(page_icon(p.display_icon()))
            })
            .child(
                div()
                    .min_w_0()
                    .line_clamp(3)
                    .text_size(px(15.))
                    .line_height(px(22.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(if cells[0].text.is_empty() {
                        "Untitled".to_owned()
                    } else {
                        cells[0].text.clone()
                    }),
            ),
    );
    for &(c, _) in cols {
        if c != 0 && !cells[c].text.is_empty() {
            info = info.child(prop(db, c, &cells[c].text, c, cx));
        }
    }
    column()
        .id(("gallery-record", r))
        .min_w_0()
        .cursor_pointer()
        .rounded(px(10.))
        .border_1()
        .border_color(border())
        .bg(gpui::rgb(if is_light() { 0xffffff } else { 0x252525 }))
        .hover(|el| el.bg(rgb(HOVER)))
        .text_size(px(13.))
        .line_height(px(18.))
        .overflow_hidden()
        .child(preview(p, h))
        .child(info)
}
fn action(id: &'static str, label: &'static str) -> Stateful<Div> {
    button(id)
        .text_size(px(13.))
        .text_color(rgb(LABEL))
        .child(label)
}
fn add() -> Stateful<Div> {
    row()
        .id("db-new")
        .cursor_pointer()
        .rounded(px(6.))
        .h(px(28.))
        .px(px(10.))
        .text_size(px(14.))
        .font_weight(FontWeight::MEDIUM)
        .bg(rgb(BLUE))
        .text_color(gpui::rgb(0xffffff))
        .hover(|e| e.bg(rgb(0x1975ce)))
        .child("New")
}
fn base() -> Div {
    column()
        .min_w_0()
        .flex_1()
        .text_size(px(14.))
        .line_height(px(21.))
        .py(px(5.))
}
fn bar(name: &str) -> Div {
    row()
        .gap(px(4.))
        .flex_wrap()
        .child(
            div()
                .min_w_0()
                .truncate()
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(22.))
                .line_height(px(31.))
                .child(name.to_owned()),
        )
        .child(div().flex_1())
}
fn new_record(s: &mut Nori, i: usize, w: &mut Window, cx: &mut Context<Nori>) {
    if s.page().locked {
        return;
    }
    let node = &mut s.page_mut().blocks[i];
    node.presentation = Some(Presentation::LocalDatabase { gallery: false });
    let at = Coord {
        block: i,
        row: node.table.as_ref().unwrap().rows.len() - 1,
        col: 0,
    };
    s.table_action(Area::single(at), TABLE_BELOW, w, cx);
}
pub(super) fn local(
    page: &Page,
    i: usize,
    kind: &str,
    sync: &SyncPanel,
    width: f32,
    cx: &mut Context<Nori>,
) -> Div {
    let t = page.blocks[i].table.as_ref().unwrap();
    let gallery = kind == "gallery";
    let mut header = bar("Database");
    for name in [
        "Table", "Gallery", "List", "Board", "Calendar", "Timeline", "Chart", "Map",
    ] {
        let selected = name.eq_ignore_ascii_case(kind);
        header = header.child(
            action(name, name)
                .when(selected, |e| e.bg(rgb(HOVER)).text_color(rgb(TEXT)))
                .on_click(cx.listener(move |s, _, _, cx| {
                    cx.stop_propagation();
                    if !s.page().locked && !selected {
                        s.page_mut().blocks[i].presentation = Some(match name {
                            "Table" | "Gallery" => Presentation::LocalDatabase {
                                gallery: name == "Gallery",
                            },
                            _ => Presentation::LocalView(name.to_lowercase()),
                        });
                        s.tables.selected = None;
                        s.save(cx);
                        cx.notify();
                    }
                })),
        );
    }
    if !page.locked {
        header = header.child(add().on_click(cx.listener(move |s, _, w, cx| {
            cx.stop_propagation();
            new_record(s, i, w, cx)
        })));
    }
    let mut result = base().child(header);
    if gallery {
        let (mut grid, h) = gallery_grid(width);
        let cols: Vec<_> = t.widths.iter().copied().enumerate().collect();
        for r in 1..t.rows.len() {
            grid = grid.child(card(t, r, &cols, None, None, h, cx).on_click(cx.listener(
                move |s, _, w, cx| {
                    cx.stop_propagation();
                    if !s.page().locked {
                        s.page_mut().blocks[i].presentation =
                            Some(Presentation::LocalDatabase { gallery: false });
                        s.table_changed(
                            Coord {
                                block: i,
                                row: r,
                                col: 0,
                            },
                            w,
                            cx,
                        );
                    }
                },
            )));
        }
        if !page.locked {
            grid = grid.child(
                button("gallery-new")
                    .h(px(h + 60.))
                    .justify_center()
                    .rounded(px(10.))
                    .border_1()
                    .border_color(border())
                    .text_color(rgb(MUTED))
                    .child("+  New page")
                    .on_click(cx.listener(move |s, _, w, cx| {
                        cx.stop_propagation();
                        new_record(s, i, w, cx)
                    })),
            );
        }
        result = result.child(grid);
    }
    if !gallery && kind != "table" {
        let rows = (1..t.rows.len()).collect::<Vec<_>>();
        let cols = t.widths.iter().copied().enumerate().collect::<Vec<_>>();
        let data = Records {
            t,
            index: None,
            block: i,
            rows: &rows,
            cols: &cols,
            view: None,
        };
        result =
            result.child(data.render(kind, &format!("local-{:?}", page.blocks[i].key), sync, cx));
    }
    result
}
pub(super) fn inline(
    ws: &Workspace,
    sync: &SyncPanel,
    i: usize,
    b: &Block,
    width: f32,
    cx: &mut Context<Nori>,
) -> Option<Div> {
    let Presentation::Card { kind, remote, .. } = b.presentation.as_ref()? else {
        return None;
    };
    if kind != "child_database" {
        return None;
    }
    render(ws, sync, i, remote, None, width, cx)
}

pub(super) fn source(
    ws: &Workspace,
    sync: &SyncPanel,
    i: usize,
    target: usize,
    width: f32,
    cx: &mut Context<Nori>,
) -> (Div, bool) {
    let mut content = column().flex_1().min_w_0();
    let Some(db) = ws.notion.get(&target).and_then(|l| l.database.as_ref()) else {
        return (content, true);
    };
    if db.views.is_empty() {
        return (content, true);
    }
    let key = format!("source-{target}");
    let selected = match sync.view_ids.get(&key) {
        None => db.views.iter().find(|v| v.dashboard.is_none()),
        Some(id) if id.is_empty() => None,
        Some(id) => db
            .views
            .iter()
            .find(|v| v.id == *id && v.dashboard.is_none()),
    };
    let mut selector = row().gap(px(5.)).flex_wrap().py(px(5.));
    for (j, choice) in std::iter::once(None)
        .chain(db.views.iter().filter(|v| v.dashboard.is_none()).map(Some))
        .enumerate()
    {
        let label = choice.map_or_else(
            || "Edit properties".to_owned(),
            |v| {
                if v.name.is_empty() {
                    v.kind.clone()
                } else {
                    v.name.clone()
                }
            },
        );
        let id = choice.map(|v| v.id.clone());
        let active = selected.map(|v| &v.id) == id.as_ref();
        let key = key.clone();
        selector = selector.child(
            button(("source-view", j))
                .text_size(px(13.))
                .text_color(rgb(if active { TEXT } else { LABEL }))
                .when(active, |e| e.bg(rgb(HOVER)))
                .child(label)
                .on_click(cx.listener(move |s, _, _, cx| {
                    cx.stop_propagation();
                    if let Some(id) = &id {
                        s.sync.view_ids.insert(key.clone(), id.clone());
                    } else {
                        s.sync.view_ids.insert(key.clone(), String::new());
                    }
                    s.sync.layouts.remove(&key);
                    s.sync.sort.remove(&key);
                    s.sync.limits.remove(&key);
                    cx.notify();
                })),
        );
    }
    content = content.child(selector);
    if let Some(v) = selected
        && let Some(view) = render(ws, sync, i, &v.database, Some(target), width, cx)
    {
        return (content.child(view), false);
    }
    (content, true)
}

fn render(
    ws: &Workspace,
    sync: &SyncPanel,
    i: usize,
    remote: &str,
    source: Option<usize>,
    width: f32,
    cx: &mut Context<Nori>,
) -> Option<Div> {
    let state = source.map_or_else(|| remote.to_owned(), |target| format!("source-{target}"));
    let choices: Vec<_> = ws
        .notion
        .iter()
        .filter(|(id, _)| ws.live(**id) && source.is_none_or(|t| t == **id))
        .flat_map(|(&target, link)| {
            link.database.iter().flat_map(move |db| {
                db.views
                    .iter()
                    .filter(|v| v.database == *remote && v.dashboard.is_none())
                    .map(move |v| (target, v))
            })
        })
        .collect();
    let mut choices = choices;
    let mut distinct = std::collections::HashSet::new();
    choices.retain(|(_, v)| v.id.is_empty() || distinct.insert(v.id.clone()));
    let selected = sync
        .view_ids
        .get(&state)
        .and_then(|id| choices.iter().find(|(_, view)| view.id == *id))
        .or_else(|| choices.first());
    let target = selected.map(|p| p.0).or_else(|| ws.local_target(remote))?;
    let page = &ws.pages[target];
    let db = ws.notion[&target].database.as_ref()?;
    let t = page.blocks.first()?.table.as_deref()?;
    if !db.aligned(t) {
        return None;
    }
    let view = selected.map(|pair| pair.1);
    let original = view.map_or("table", |v| {
        if v.kind.is_empty() {
            if v.gallery { "gallery" } else { "table" }
        } else {
            v.kind.as_str()
        }
    });
    let layout = match sync.layouts.get(&state) {
        Some(true) => "gallery",
        Some(false) => "table",
        None => original,
    };
    let gallery = layout == "gallery";
    let mut cols: Vec<_> = view
        .into_iter()
        .flat_map(|v| &v.columns)
        .filter(|(c, _)| *c < t.widths.len())
        .map(|&(c, w)| (c, w.map_or(t.widths[c], |n| n as f32)))
        .collect();
    if cols.is_empty() {
        cols = t
            .widths
            .iter()
            .enumerate()
            .map(|(c, &w)| {
                (
                    c,
                    match db.kind(c) {
                        "title" => 355.,
                        "url" => 220.,
                        "multi_select" => 200.,
                        _ => w,
                    },
                )
            })
            .collect();
        cols.sort_by_key(|&(c, _)| match db.kind(c) {
            "title" => 0,
            "url" => 1,
            _ => 2,
        });
    }
    let ids: Vec<_> = db.record_ids().collect();
    let mut rows: Vec<usize> = if let Some(rows) = view.and_then(|v| v.rows.as_ref()) {
        let lookup: std::collections::HashMap<_, _> =
            ids.iter().enumerate().map(|(n, &id)| (id, n + 1)).collect();
        rows.iter()
            .filter_map(|k| lookup.get(k.as_str()).copied())
            .collect()
    } else {
        (1..t.rows.len()).collect()
    };
    let search = sync.db_search.get(&state);
    let can_search = matches!(
        layout,
        "board" | "calendar" | "table" | "list" | "gallery" | "timeline" | "map" | "chart"
    );
    if can_search && let Some(input) = search {
        let needle = input.read(cx).content.trim().to_lowercase();
        if !needle.is_empty() {
            rows.retain(|&r| {
                cols.iter()
                    .any(|&(c, _)| t.rows[r][c].text.to_lowercase().contains(&needle))
            });
        }
    }
    let sort = sync.sort.get(&state).copied();
    if let Some(desc) = sort {
        rows.sort_by_cached_key(|&r| t.rows[r][0].text.to_lowercase());
        if desc {
            rows.reverse();
        }
    }
    let key = state.clone();
    let order = state.clone();
    let mut destination = format!("https://www.notion.so/{remote}");
    if let Some(v) = view.filter(|v| !v.id.is_empty()) {
        destination.push_str(&format!("?v={}", v.id));
    }
    let search_key = state.clone();
    let tools = bar(page.name())
        .when(can_search, |el| {
            el.child(
                button("db-search")
                    .child(icon("search", 16.))
                    .tip("Search this view", None, TipPlacement::Below, TIP_DELAY)
                    .on_click(cx.listener(move |s, _, w, cx| {
                        cx.stop_propagation();
                        if s.sync.db_search.remove(&search_key).is_none() {
                            let input = cx.new(|cx| {
                                TextInput::new(
                                    String::new(),
                                    "Search visible properties…",
                                    true,
                                    cx,
                                )
                            });
                            cx.subscribe(&input, |_, _, _: &Edit, cx| cx.notify())
                                .detach();
                            input.update(cx, |q, cx| q.focus_at(0, w, cx));
                            s.sync.db_search.insert(search_key.clone(), input);
                        } else {
                            s.focus.focus(w, cx);
                        }
                        cx.notify();
                    })),
            )
        })
        .child(
            button("db-sort")
                .child(icon("sec-sort", 16.))
                .text_color(rgb(if sort.is_some() { BLUE } else { LABEL }))
                .tip("Sort by name", None, TipPlacement::Below, TIP_DELAY)
                .on_click(cx.listener(move |s, _, _, cx| {
                    cx.stop_propagation();
                    if sort == Some(true) {
                        s.sync.sort.remove(&order);
                    } else {
                        s.sync.sort.insert(order.clone(), sort.is_some());
                    }
                    cx.notify();
                })),
        )
        .child(
            action(
                "db-layout",
                if sync.layouts.contains_key(&state) {
                    "Saved view"
                } else if gallery {
                    "Table"
                } else {
                    "Gallery"
                },
            )
            .on_click(cx.listener(move |s, _, _, cx| {
                cx.stop_propagation();
                if s.sync.layouts.remove(&key).is_none() {
                    s.sync.layouts.insert(key.clone(), !gallery);
                }
                cx.notify();
            })),
        )
        .when(source.is_none(), |el| {
            el.child(
                button("db-expand")
                    .child(icon("new-tab", 15.))
                    .tip(
                        "Open source and edit properties",
                        None,
                        TipPlacement::Below,
                        TIP_DELAY,
                    )
                    .on_click(cx.listener(move |s, _, w, cx| {
                        cx.stop_propagation();
                        s.open(target, false, w, cx);
                    })),
            )
        })
        .child(
            action("db-original", "Open in Notion").on_click(cx.listener(move |s, _, w, cx| {
                cx.stop_propagation();
                s.follow_link(&destination, w, cx);
            })),
        );
    let mut result = base().child(
        row()
            .gap(px(6.))
            .child(page_icon("icon:link:gray"))
            .child(tools.flex_1()),
    );
    if source.is_none() && choices.len() > 1 {
        let mut selector = row().gap(px(5.)).flex_wrap().py(px(5.));
        for (j, (_, choice)) in choices.iter().enumerate() {
            let key = state.clone();
            let id = choice.id.clone();
            let label = if choice.name.is_empty() {
                choice.kind.clone()
            } else {
                choice.name.clone()
            };
            let active = view.is_some_and(|v| v.id == id);
            selector = selector.child(
                button(("saved-view", j))
                    .text_size(px(13.))
                    .text_color(rgb(if active { TEXT } else { LABEL }))
                    .when(active, |e| e.bg(rgb(HOVER)))
                    .child(label)
                    .on_click(cx.listener(move |s, _, _, cx| {
                        cx.stop_propagation();
                        s.sync.view_ids.insert(key.clone(), id.clone());
                        s.sync.layouts.remove(&key);
                        s.sync.sort.remove(&key);
                        s.sync.limits.remove(&key);
                        cx.notify();
                    })),
            );
        }
        result = result.child(selector);
    }
    if can_search && let Some(input) = search {
        result = result.child(
            row()
                .my(px(5.))
                .px(px(9.))
                .h(px(32.))
                .gap(px(8.))
                .rounded(px(6.))
                .border_1()
                .border_color(border())
                .child(icon("search", 14.))
                .child(div().flex_1().min_w_0().child(input.clone()))
                .child(
                    div()
                        .text_color(rgb(MUTED))
                        .child(format!("{} results", rows.len())),
                ),
        );
    }
    if view.is_some_and(|v| v.unavailable) {
        return Some(
            result.child("This view could not be refreshed. Open it in Notion to check access."),
        );
    }
    if layout == "form" {
        let status = match view.and_then(|v| v.form_closed) {
            Some(true) => "This form is closed.",
            Some(false) => "This form is accepting responses. Open it in Notion to submit.",
            None => "Open this form in Notion to check access and submit.",
        };
        return Some(result.child(div().rounded(px(8.)).p(px(16.)).bg(rgb(SIDE)).child(status)));
    }
    if layout == "dashboard" {
        return Some(result.child(dashboard(ws, view?, sync, width, i, cx)));
    }
    if !matches!(
        layout,
        "table" | "gallery" | "list" | "board" | "timeline" | "calendar" | "chart" | "map"
    ) {
        return Some(result.child(format!(
            "Open this {layout} in Notion to use its interactive controls."
        )));
    }
    if layout == "chart" {
        result = result.child(
            div()
                .text_color(rgb(MUTED))
                .child("Local chart · Open in Notion for all display settings"),
        );
    }
    let count = rows.len();
    let limit = sync.limits.get(&state).copied().unwrap_or(50);
    if layout != "table" && !gallery {
        if layout == "list" || layout == "board" {
            rows.truncate(limit);
        }
        let data = Records {
            t,
            index: Some(db),
            block: i,
            rows: &rows,
            cols: &cols,
            view,
        };
        result = result.child(data.render(
            layout,
            &format!("{remote}-{}", view.map_or("", |v| v.id.as_str())),
            sync,
            cx,
        ));
    } else {
        rows.truncate(limit);
        let (mut content, h) = if gallery {
            gallery_grid(width)
        } else {
            (
                column()
                    .w(px(cols.iter().map(|c| c.1).sum::<f32>().max(width)))
                    .pt(px(6.)),
                0.,
            )
        };
        if !gallery {
            rows.insert(0, 0);
        }
        for &r in &rows {
            let record = r.checked_sub(1).map(|n| ids[n].to_owned());
            let item = record
                .as_deref()
                .and_then(|id| ws.local_target(id))
                .map(|n| &ws.pages[n]);
            let mut entry = if gallery {
                card(t, r, &cols, Some(db), item, h, cx)
            } else {
                let mut line = row()
                    .id(("db-record", r))
                    .items_stretch()
                    .border_b_1()
                    .border_color(border())
                    .when(r != 0, |e| e.hover(|e| e.bg(rgb(HOVER))));
                for (index, &(c, w)) in cols.iter().enumerate() {
                    let value = &t.rows[r][c].text;
                    let mut cell = row()
                        .gap(px(7.))
                        .w(px(w))
                        .min_h(px(if r == 0 { 32. } else { 36. }))
                        .px(px(9.))
                        .py(px(5.))
                        .flex_shrink_0()
                        .when(index > 0 && r > 0, |e| {
                            e.border_l_1().border_color(border())
                        });
                    if r == 0 {
                        cell = cell
                            .text_color(rgb(LABEL))
                            .child(icons::page_symbol(
                                match db.kind(c) {
                                    "url" => "icon:link:gray",
                                    "multi_select" => "icon:list:gray",
                                    "created_time" | "date" => "icon:clock:gray",
                                    _ => "icon:document:gray",
                                },
                                14.,
                            ))
                            .child(div().truncate().child(value.clone()));
                    } else if c == 0 {
                        cell = cell
                            .cursor_pointer()
                            .font_weight(FontWeight::MEDIUM)
                            .child(page_icon(item.map_or("", |p| p.display_icon())))
                            .child(div().truncate().child(value.clone()));
                    } else {
                        cell = cell.child(prop(Some(db), c, value, c, cx));
                    }
                    line = line.child(cell);
                }
                line
            };
            if let Some(id) = record {
                entry = entry.on_click(cx.listener(move |s, _, w, cx| {
                    cx.stop_propagation();
                    s.open_database_row(id.clone(), w, cx);
                }));
            }
            content = content.child(entry);
        }
        if gallery {
            result = result.child(content);
        } else {
            result = result.child(
                div()
                    .id(("db-table", i))
                    .min_w_0()
                    .w_full()
                    .overflow_x_scroll()
                    .restrict_scroll_to_axis()
                    .child(content),
            );
        }
    }
    if count > limit && !matches!(layout, "calendar" | "timeline" | "chart" | "map") {
        let more = state.clone();
        result = result.child(action("db-more", "Load more").on_click(cx.listener(
            move |s, _, _, cx| {
                s.sync.limits.insert(more.clone(), limit + 50);
                cx.notify();
            },
        )));
    }
    Some(
        result.child(
            div()
                .py(px(10.))
                .text_size(px(12.))
                .text_color(rgb(MUTED))
                .child(format!("COUNT  {count}")),
        ),
    )
}

fn dashboard(
    ws: &Workspace,
    view: &crate::notion::database::View,
    sync: &SyncPanel,
    width: f32,
    block: usize,
    cx: &mut Context<Nori>,
) -> Div {
    let mut grid = column().gap(px(10.)).min_w_0();
    if view.widgets.is_empty() {
        return grid.child("No widgets available.");
    }
    for (j, widgets) in view.widgets.iter().enumerate() {
        let mut line = row().items_stretch().flex_wrap().gap(px(10.));
        for (n, key) in widgets.iter().enumerate() {
            let mut panel = column()
                .id(("widget", j * 4 + n))
                .p(px(12.))
                .min_w_0()
                .border_1()
                .border_color(border())
                .rounded(px(10.))
                .overflow_hidden()
                .flex_1();
            if width < 340. * widgets.len() as f32 {
                panel = panel.flex_none().w_full();
            }
            let found = ws
                .notion
                .iter()
                .filter(|(id, _)| ws.live(**id))
                .find_map(|(&id, link)| {
                    let db = link.database.as_ref()?;
                    let v = db
                        .views
                        .iter()
                        .find(|v| &v.id == key && !v.unavailable && v.kind != "dashboard")?;
                    let t = ws.pages[id].blocks.first()?.table.as_deref()?;
                    db.aligned(t).then_some((db, v, t))
                });
            if let Some((db, v, t)) = found {
                let lookup: std::collections::HashMap<_, _> = db
                    .record_ids()
                    .enumerate()
                    .map(|(i, id)| (id, i + 1))
                    .collect();
                let mut rows: Vec<usize> = v.rows.as_ref().map_or_else(
                    || (1..t.rows.len()).collect(),
                    |ids| {
                        ids.iter()
                            .filter_map(|id| lookup.get(id.as_str()).copied())
                            .collect()
                    },
                );
                if matches!(v.kind.as_str(), "list" | "table" | "gallery" | "board") {
                    rows.truncate(12);
                }
                let cols: Vec<_> = v
                    .columns
                    .iter()
                    .filter(|(c, _)| *c < t.widths.len())
                    .map(|&(c, _)| (c, t.widths[c]))
                    .collect();
                let data = Records {
                    t,
                    index: Some(db),
                    block,
                    rows: &rows,
                    cols: &cols,
                    view: Some(v),
                };
                panel = panel
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(v.name.clone()),
                    )
                    .child(data.render(&v.kind, key, sync, cx));
            } else {
                panel = panel.child("Widget unavailable. Check access in Notion.")
            }
            line = line.child(panel);
        }
        grid = grid.child(line);
    }
    grid
}
