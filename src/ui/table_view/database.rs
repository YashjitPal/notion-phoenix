//! Native data-source rows reuse the editor's text inputs and undo history.
//! The schema selects the control. No local row/column operations are exposed.
use super::*;
use crate::notion::database::Index;

fn property_label(kind: &str) -> &'static str {
    match kind {
        "title" => "Title",
        "rich_text" => "Text",
        "number" => "Number",
        "checkbox" => "Checkbox",
        "status" => "Status",
        "select" => "Select",
        "url" => "URL",
        "email" => "Email",
        "phone_number" => "Phone",
        "date" => "YYYY-MM-DD",
        "formula" => "Formula",
        "rollup" => "Rollup",
        "created_time" => "Created",
        "last_edited_time" => "Edited",
        "people" => "People",
        "multi_select" => "Existing tags, comma separated",
        "files" => "Files",
        "relation" => "Relation",
        _ => "Read only",
    }
}

pub(in crate::ui) fn render_database(
    page: &Page,
    block: usize,
    grid: &mut Grid,
    db: &Index,
    dirty: bool,
    automatic: bool,
    failed: bool,
    connected: bool,
    busy: bool,
    w: &mut Window,
    cx: &mut Context<Nori>,
) -> Div {
    let table = page.blocks[block].table.as_ref().unwrap();
    let aligned = db.aligned(table);
    let locked = page.locked || !aligned;
    let bar = row()
        .flex_wrap()
        .gap(px(8.))
        .text_size(px(13.))
        .py(px(6.))
        .child(icon("viewTable", 16.))
        .child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .child("Notion database"),
        )
        .child(
            div()
                .text_color(rgb(MUTED))
                .child(format!("{} rows", db.count())),
        )
        .child(div().flex_1())
        .child(div().text_color(rgb(MUTED)).child(if !aligned {
            "Layout changed"
        } else if failed {
            "Check sync settings"
        } else if dirty {
            if automatic && connected {
                "Sync pending"
            } else {
                "Sync off · edits saved locally"
            }
        } else if !connected {
            "Offline"
        } else if !automatic {
            "Sync off"
        } else if busy {
            "Syncing…"
        } else {
            "Synced"
        }));
    let width = table.widths.iter().sum::<f32>() + 1.;
    let mut body = div()
        .grid()
        .grid_cols_min_content(table.widths.len() as u16)
        .w(px(width))
        .flex_shrink_0()
        .border_l_1()
        .border_t_1()
        .border_color(crate::theme::border());
    for (y, cells) in table.rows.iter().enumerate() {
        for (x, cell) in cells.iter().enumerate() {
            let at = Coord {
                block,
                row: y,
                col: x,
            };
            let field = &grid.fields[y][x];
            let focused = field.focus_handle(cx).is_focused(w);
            let kind = db.kind(x);
            let edit = !locked && db.can_edit(y, x);
            let mut item = row()
                .id(("db-cell", y * table.widths.len() + x))
                .row_start((y + 1) as i16)
                .col_start((x + 1) as i16)
                .w(px(table.widths[x]))
                .min_h(px(38.))
                .px(px(9.))
                .py(px(6.))
                .gap(px(6.))
                .border_r_1()
                .border_b_1()
                .border_color(crate::theme::border())
                .when(focused, |e| e.bg(rgba(0x2383e215)))
                .when(edit, |e| e.hover(|b| b.bg(rgba(SIDE_INTERACTIVE))));
            if y == 0 {
                let hint = property_label(kind);
                item = item.bg(rgba(SIDE_INTERACTIVE)).child(
                    column()
                        .min_w_0()
                        .flex_1()
                        .child(
                            div()
                                .truncate()
                                .font_weight(FontWeight::MEDIUM)
                                .child(cell.text.clone()),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .line_height(px(15.))
                                .text_color(rgb(MUTED))
                                .child(hint),
                        ),
                );
            } else if kind == "checkbox" {
                let checked = cell.text == "true";
                item = item
                    .justify_center()
                    .child(
                        row()
                            .justify_center()
                            .size(px(17.))
                            .rounded(px(4.))
                            .border_1()
                            .border_color(rgb(if checked { BLUE } else { MUTED }))
                            .when(checked, |r| {
                                r.bg(rgb(BLUE))
                                    .child(icon("check", 13.).text_color(rgb(0xffffff)))
                            }),
                    )
                    .when(edit, |e| {
                        e.cursor_pointer().on_click(cx.listener(move |s, _, w, cx| {
                            s.database_value(at, (!checked).to_string(), w, cx);
                        }))
                    });
            } else if edit && matches!(kind, "status" | "select") {
                item = item
                    .cursor_pointer()
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .rounded(px(5.))
                            .px(px(7.))
                            .bg(rgba(0x2383e222))
                            .child(if cell.text.is_empty() {
                                "Choose…".to_string()
                            } else {
                                cell.text.clone()
                            }),
                    )
                    .child(div().flex_1())
                    .child(icon("access-down", 14.))
                    .on_click(cx.listener(move |s, e: &ClickEvent, w, cx| {
                        s.menu_anchor = e.position();
                        s.show(Popup::Table(Area::single(at), false), w, cx);
                    }));
            } else if edit {
                item = item
                    .cursor(CursorStyle::IBeam)
                    .child(div().min_w_0().flex_1().child(field.clone()))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |s, _, w, cx| {
                            if !s
                                .tables
                                .field(at)
                                .is_some_and(|q| q.focus_handle(cx).is_focused(w))
                            {
                                s.focus_cell(at, true, w, cx);
                            }
                        }),
                    );
            } else {
                item = item
                    .text_color(rgb(MUTED))
                    .tip(
                        "Read only · edit in Notion",
                        None,
                        TipPlacement::Above,
                        GRIP_TIP_MS,
                    )
                    .child(div().flex_1().min_w_0().child(crate::input::ReadOnly::new(
                        &cell.text,
                        &cell.marks,
                        &field.read(cx).highlights,
                    )));
            }
            if y > 0
                && x == 0
                && let Some(&key) = table.row_keys.get(y)
                && let Some(remote) = db.row_page(key).map(str::to_owned)
            {
                item = item.child(
                    button(("db-open", y))
                        .p_0()
                        .size(px(20.))
                        .justify_center()
                        .tip(
                            "Open row as a linked page",
                            None,
                            TipPlacement::Above,
                            GRIP_TIP_MS,
                        )
                        .child(icon("right", 14.))
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(cx.listener(move |s, _, w, cx| {
                            cx.stop_propagation();
                            s.open_database_row(remote.clone(), w, cx);
                        })),
                );
            }
            body = body.child(item);
        }
    }
    column()
        .min_w_0()
        .flex_1()
        .gap(px(4.))
        .child(bar)
        .child(
            div()
                .id(("database", block))
                .min_w_0()
                .w_full()
                .overflow_x_scroll()
                .restrict_scroll_to_axis()
                .track_scroll(&grid.scroll)
                .text_size(px(14.))
                .line_height(px(20.))
                .child(body),
        )
        .child(
            div()
                .pt(px(5.))
                .text_size(px(12.))
                .text_color(rgb(MUTED))
                .child(if db.count() == 0 {
                    "This data source has no active rows. Add a row in Notion to see it here."
                } else if dirty && (!automatic || failed) {
                    "Local edits saved. Review this database in Settings → Notion sync."
                } else {
                    "Open a row with the arrow beside its title. Dimmed values are read only."
                }),
        )
}

pub(super) fn choices(
    s: &Nori,
    db: &Index,
    at: Coord,
    frame: MenuFrame,
    w: &Window,
    cx: &mut Context<Nori>,
) -> Stateful<Div> {
    let mut panel = frame
        .panel()
        .absolute()
        .id("db-options")
        .occlude()
        .overflow_y_scroll()
        .track_scroll(&s.results_scroll)
        .on_mouse_down_out(cx.listener(|s, _, _, cx| {
            s.popup = None;
            cx.notify();
        }));
    let current = &s.table(at.block).rows[at.row][at.col].text;
    let mut count = 0usize;
    for (i, value) in db
        .options(at.col)
        .chain((db.kind(at.col) == "select").then_some(""))
        .enumerate()
    {
        count += 1;
        let name = value.to_owned();
        panel = panel.child(
            frame
                .item(("db-choice", i))
                .when(s.selected == i, |e| e.bg(rgb(HOVER)))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .child(if name.is_empty() {
                            "Clear selection".to_owned()
                        } else {
                            name.clone()
                        }),
                )
                .when(current == value, |e| e.child(icon("check", 15.)))
                .on_hover(cx.listener(move |s, over: &bool, _, cx| {
                    if *over {
                        s.selected = i;
                        cx.notify();
                    }
                }))
                .on_click(
                    cx.listener(move |s, _, w, cx| s.database_value(at, name.clone(), w, cx)),
                ),
        );
    }
    let size = w.viewport_size();
    let height =
        (count as f32 * (MENU_ROW + MENU_GAP) + MENU_PAD * 2.).min(f32::from(size.height) * 0.6);
    panel
        .w(px(BLOCK_WIDTH))
        .max_h(px(height))
        .left(px(f32::from(s.menu_anchor.x)
            .min(f32::from(size.width) - BLOCK_WIDTH - 8.)
            .max(8.)))
        .top(px(f32::from(s.menu_anchor.y)
            .min(f32::from(size.height) - height - 8.)
            .max(8.)))
}
