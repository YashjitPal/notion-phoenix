use super::*;
use crate::table::{Area, Axis, Coord, Grid};
mod database;
pub(super) use database::render_database;

#[derive(Clone, Copy)]
struct StripDrag(Coord, Axis);

// Each transparent grid track highlights its own handle. The painted pill is
// inset from the hit target so the thin line remains easy to grab.
const TRACK_GROUP: &str = "table-track";
const GRIP_GROUP: &str = "table-grip";
const PILL_LENGTH: f32 = 15.;
const PILL_WEIGHT: f32 = 2.4;

fn grip(at: Coord, axis: Axis, cx: &mut Context<Nori>) -> Stateful<Div> {
    let col = axis == Axis::Column;
    let index = if col { at.col } else { at.row };
    div()
        .id((if col { "column-grip" } else { "row-grip" }, index))
        .group(GRIP_GROUP)
        .absolute()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .when(col, |e| {
            e.top(px(-TABLE_OVERHANG - 0.5))
                .left(relative(0.5))
                .ml(px(-TABLE_GRIP / 2.))
                .w(px(TABLE_GRIP))
                .h(px(TABLE_THICKNESS))
        })
        .when(!col, |e| {
            e.left(px(-TABLE_OVERHANG - 0.5))
                .top(relative(0.5))
                .mt(px(-TABLE_GRIP / 2.))
                .w(px(TABLE_THICKNESS))
                .h(px(TABLE_GRIP))
        })
        .opacity(0.)
        .group_hover(TRACK_GROUP, |e| e.opacity(1.))
        .hover(|e| e.opacity(1.))
        .child(
            div()
                .when(col, |e| e.w(px(PILL_LENGTH)).h(px(PILL_WEIGHT)))
                .when(!col, |e| e.w(px(PILL_WEIGHT)).h(px(PILL_LENGTH)))
                .rounded_full()
                .bg(rgb(MUTED))
                .group_hover(GRIP_GROUP, |e| e.bg(rgb(TEXT))),
        )
        .on_click(cx.listener(move |s, e: &ClickEvent, w, cx| {
            let area = s.table(at.block).area(at, axis);
            s.open_table_menu(area, e.position(), w, cx);
            cx.stop_propagation()
        }))
        .on_drag(StripDrag(at, axis), move |_, _, _, cx| {
            cx.new(|_| DragPreview(if col { TABLE_MOVE_COL } else { TABLE_MOVE_ROW }.into()))
        })
}

fn add_control(at: Coord, column: bool, alpha: f32, cx: &mut Context<Nori>) -> Stateful<Div> {
    let axis = if column { Axis::Column } else { Axis::Row };
    row()
        .id(if column { "add-column" } else { "add-row" })
        .on_hover(cx.listener(move |s, over: &bool, _, cx| {
            if let Some(grid) = s.tables.grids.get_mut(&at.block) {
                if *over {
                    grid.add_hover = Some(axis);
                } else if grid.add_hover == Some(axis) {
                    grid.add_hover = None;
                }
                cx.notify();
            }
        }))
        .opacity(alpha)
        .cursor_pointer()
        .justify_center()
        .when(column, |e| e.w(px(TABLE_ADD)).ml(px(TABLE_GAP)))
        .when(!column, |e| e.h(px(TABLE_ADD)).mt(px(TABLE_GAP)))
        .flex_shrink_0()
        .border_1()
        .border_color(crate::theme::border())
        .rounded(px(4.))
        .hover(|e| e.bg(rgb(HOVER)))
        .child(icon("plus", 12.))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |s, e: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                s.start_grid_drag(at.block, Some(axis), e.position, cx);
            }),
        )
}

pub(super) fn render_grid(
    page: &Page,
    block: usize,
    grid: &mut Grid,
    selection: Option<Area>,
    w: &mut Window,
    cx: &mut Context<Nori>,
) -> Stateful<Div> {
    let table = page.blocks[block].table.as_ref().unwrap();
    let locked = page.locked;
    let show = grid.hover && !locked;
    let add_alpha = |axis| {
        if grid.add_hover == Some(axis) && !locked {
            1.
        } else {
            0.
        }
    };
    let col_alpha = grid
        .col_fade
        .animate(add_alpha(Axis::Column), TABLE_FADE_MS, w, cx);
    let row_alpha = grid
        .row_fade
        .animate(add_alpha(Axis::Row), TABLE_FADE_MS, w, cx);
    let font = match (page.font, page.small) {
        (1, true) => CELL_SERIF_SMALL,
        (1, false) => CELL_SERIF,
        (2, true) => CELL_MONO_SMALL,
        (2, false) => CELL_MONO,
        (_, true) => CELL_SMALL,
        _ => CELL_FONT,
    };
    let mut active = selection.filter(|a| a.start.block == block && a.axis == Axis::Cell);
    let width = table.widths.iter().sum::<f32>() + 1.;
    // Invisible sizing cells preserve each track when a span covers every cell
    // in a row or column. The grid still grows with wrapped text.
    let mut body = div()
        .grid()
        .grid_cols_min_content(table.widths.len() as u16)
        .w(px(width))
        .flex_shrink_0()
        .relative()
        .pl(px(1.))
        .pt(px(1.))
        // A parent's border paints over its children in GPUI. Place the rule
        // behind the handles so it cannot cut the slim pills in half.
        .child(
            div()
                .absolute()
                .inset_0()
                .border_l_1()
                .border_t_1()
                .border_color(crate::theme::border()),
        );
    for (x, &width) in table.widths.iter().enumerate() {
        body = body.child(
            div()
                .col_start((x + 1) as i16)
                .row_start(1)
                .min_w(px(width)),
        );
    }
    for (y, cells) in table.rows.iter().enumerate() {
        body = body.child(
            div()
                .row_start((y + 1) as i16)
                .col_start(1)
                .min_h(px(CELL_LINE + 2. * CELL_PAD_Y + 1.)),
        );
        for (x, cell) in cells.iter().enumerate() {
            let at = Coord {
                block,
                row: y,
                col: x,
            };
            let span = table.span(at);
            if span.top != y || span.left != x {
                continue;
            }
            let field = &grid.fields[y][x];
            let focused = !locked && field.read(cx).focus_handle(cx).is_focused(w);
            if focused && active.is_none() {
                active = Some(Area::single(at));
            }
            let selected = selection.is_some_and(|a| a.contains(at));
            let header = table.header_row && y == 0 || table.header_column && x == 0;
            let col_width = table.widths[x..=span.right].iter().sum::<f32>();
            let resize_at = Coord {
                col: span.right,
                ..at
            };
            let resize_width = table.widths[span.right];
            let mut item = div()
                .id(("table-cell", y * table.widths.len() + x))
                .col_span((span.right + 1 - x) as u16)
                .col_start((x + 1) as i16)
                .row_span((span.bottom + 1 - y) as u16)
                .row_start((y + 1) as i16)
                .relative()
                .flex_shrink_0()
                .w(px(col_width))
                .min_h(px(CELL_MIN_H))
                .px(px(CELL_PAD_X))
                .py(px(CELL_PAD_Y))
                .border_r_1()
                .border_b_1()
                .border_color(crate::theme::border())
                .when(header, |e| {
                    e.font_weight(FontWeight::MEDIUM).bg(rgba(
                        0xffffff00 | (CELL_HEADER_OPACITY * 255.).round() as u32,
                    ))
                })
                .when_some(cell.background, |e, c| e.bg(rgb(TINTS[c].2)))
                .when_some(cell.foreground, |e, c| e.text_color(rgb(TINTS[c].1)))
                .when(locked, |e| {
                    e.child(crate::input::ReadOnly::new(
                        &cell.text,
                        &cell.marks,
                        &field.read(cx).highlights,
                    ))
                })
                .when(!locked, |e| e.child(field.clone()))
                .when(focused || selected, |e| {
                    e.child(
                        div()
                            .absolute()
                            .inset_0()
                            .border_2()
                            .border_color(rgb(BLUE))
                            .when(selected, |e| e.bg(rgba(0x2383e232))),
                    )
                });
            if !locked {
                item = item
                    .cursor(CursorStyle::IBeam)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |s, e: &MouseDownEvent, w, cx| {
                            if e.modifiers.shift
                                && let Some(a) = s.tables.selected
                                && a.start.block == block
                            {
                                s.select_area(
                                    Area {
                                        start: a.start,
                                        end: at,
                                        axis: Axis::Cell,
                                    },
                                    w,
                                    cx,
                                );
                            } else {
                                s.tables.selected = None;
                                s.tables.anchor = Some(at);
                                if !s
                                    .tables
                                    .field(at)
                                    .unwrap()
                                    .read(cx)
                                    .focus_handle(cx)
                                    .is_focused(w)
                                {
                                    s.focus_cell(at, true, w, cx)
                                }
                            }
                            cx.notify()
                        }),
                    )
                    .on_mouse_move(cx.listener(move |s, e: &MouseMoveEvent, w, cx| {
                        if let Some(start) = s.tables.anchor
                            && start.block == block
                            && start != at
                            && e.pressed_button == Some(MouseButton::Left)
                            && s.tables.resizing.is_none()
                        {
                            s.select_area(
                                Area {
                                    start,
                                    end: at,
                                    axis: Axis::Cell,
                                },
                                w,
                                cx,
                            );
                        }
                    }))
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |s, e: &MouseDownEvent, w, cx| {
                            cx.stop_propagation();
                            let area = s
                                .tables
                                .selected
                                .filter(|a| a.contains(at))
                                .unwrap_or(Area::single(at));
                            s.open_table_menu(area, e.position, w, cx);
                        }),
                    )
                    .drag_over::<StripDrag>(move |el, d, _, _| {
                        if d.0.block == block {
                            el.bg(rgba(0x2383e230))
                        } else {
                            el
                        }
                    })
                    .on_drop(cx.listener(move |s, d: &StripDrag, w, cx| {
                        if d.0.block == block {
                            if !s.table(block).allow_move(d.0, at, d.1) {
                                s.toasts.post(TABLE_UNMERGE_MOVE);
                                cx.notify();
                                return;
                            }
                            s.table_mut(block).reorder(d.0, at, d.1);
                            s.table_changed(at, w, cx);
                        }
                    }))
                    .child(
                        div()
                            .id("resize-column")
                            .absolute()
                            .right(px(-1.))
                            .top_0()
                            .bottom_0()
                            .w(px(TABLE_RESIZE))
                            .cursor(CursorStyle::ResizeLeftRight)
                            .occlude()
                            .hover(|e| e.bg(rgb(BLUE)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |s, e: &MouseDownEvent, w, cx| {
                                    s.tables.anchor = None;
                                    if e.click_count == 2 {
                                        s.fit_column(resize_at, font, w, cx)
                                    } else {
                                        s.tables.resizing =
                                            Some((resize_at, e.position.x, resize_width));
                                    }
                                    cx.stop_propagation()
                                }),
                            ),
                    );
            }
            body = body.child(item)
        }
    }
    if !locked {
        // Span the actual tracks, including merged cells and wrapped rows.
        // These groups have no event handlers and leave cell input untouched.
        for col in 0..table.widths.len() {
            let at = Coord { block, row: 0, col };
            body = body.child(
                div()
                    .relative()
                    .group(TRACK_GROUP)
                    .col_start((col + 1) as i16)
                    .row_span(table.rows.len() as u16)
                    .row_start(1)
                    .child(grip(at, Axis::Column, cx)),
            );
        }
        for row in 0..table.rows.len() {
            let at = Coord { block, row, col: 0 };
            body = body.child(
                div()
                    .relative()
                    .group(TRACK_GROUP)
                    .row_start((row + 1) as i16)
                    .col_span(table.widths.len() as u16)
                    .col_start(1)
                    .child(grip(at, Axis::Row, cx)),
            );
        }
    }
    let target = active.filter(|_| !locked && (show || grid.selector_hover));
    let amount = grid.selector_fade.animate(
        if target.is_some() && grid.selector_hover {
            1.
        } else {
            0.
        },
        CELL_MENU_MS,
        w,
        cx,
    );
    if target.is_none() {
        grid.selector_hover = false;
    }
    if let Some(area) = target {
        let area = table.expanded(area);
        let (r, s, _, d) = area.bounds();
        let scale = CELL_MENU_SCALE + (1. - CELL_MENU_SCALE) * amount;
        let tick = row()
            .id("cell-options")
            .relative()
            .justify_center()
            .flex_shrink_0()
            .cursor_pointer()
            .mr(px(-CELL_TICK_X))
            .rounded(px(CELL_TICK_RADIUS))
            .w(px(CELL_TICK_W))
            .h(px(CELL_TICK_H))
            .bg(rgb(BLUE))
            .on_hover(cx.listener(move |s, b: &bool, _, cx| {
                if let Some(view) = s.tables.grids.get_mut(&block) {
                    view.selector_hover = *b;
                    cx.notify()
                }
            }))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |s, e: &ClickEvent, w, cx| {
                let mut p = e.position();
                p.x += px(CELL_MENU_OFFSET + CELL_MENU_W / 2.);
                p.y -= px(CELL_MENU_H / 2.);
                s.open_table_menu(area, p, w, cx);
                cx.stop_propagation()
            }))
            .child(
                row()
                    .absolute()
                    .opacity(amount)
                    .w(px(CELL_MENU_W * scale))
                    .h(px(CELL_MENU_H * scale))
                    .rounded(px(4.))
                    .justify_center()
                    .bg(rgb(BLUE))
                    .child(icon("cell-options", 12. * scale).text_color(rgb(0xffffff))),
            );
        body = body.child(
            row()
                .row_span((s + 1 - r) as u16)
                .row_start((r + 1) as i16)
                .col_start((d + 1) as i16)
                .justify_end()
                .child(tick),
        );
    }
    let right = Coord {
        block,
        col: table.widths.len() - 1,
        row: 0,
    };
    let bottom = Coord {
        block,
        col: 0,
        row: table.rows.len() - 1,
    };
    let strip = div()
        .flex()
        .items_stretch()
        .child(body)
        .relative()
        .when(!locked, |e| {
            e.child(add_control(right, true, col_alpha, cx)).child(
                div()
                    .id("add-both")
                    .absolute()
                    .right(px(TABLE_EDGE - TABLE_GAP))
                    .bottom(px(-TABLE_GAP))
                    .size(px(TABLE_ADD))
                    .cursor(CursorStyle::ResizeUpLeftDownRight)
                    .rounded_full()
                    .hover(|el| el.bg(rgb(HOVER)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |s, e: &MouseDownEvent, _, cx| {
                            cx.stop_propagation();
                            s.start_grid_drag(block, None, e.position, cx);
                        }),
                    ),
            )
        });
    div()
        .id(("simple-table", block))
        .min_w_0()
        .flex_1()
        .text_size(px(font))
        .line_height(px(CELL_LINE))
        .overflow_x_scroll()
        .restrict_scroll_to_axis()
        .track_scroll(&grid.scroll)
        .on_hover(cx.listener(move |s, hover: &bool, _, cx| {
            if let Some(grid) = s.tables.grids.get_mut(&block) {
                grid.hover = *hover;
                cx.notify()
            }
        }))
        .on_mouse_down_out(cx.listener(move |s, _, _, cx| {
            if s.popup.is_none() && s.tables.selected.is_some_and(|a| a.start.block == block) {
                s.tables.selected = None;
                cx.notify();
            }
        }))
        .child(
            column()
                .w(px(width + TABLE_EDGE + TABLE_GAP))
                .pl(px(TABLE_GAP))
                .pt(px(TABLE_GAP))
                .child(strip)
                .when(!locked, |e| {
                    e.child(
                        div()
                            .w(px(width))
                            .child(add_control(bottom, false, row_alpha, cx)),
                    )
                }),
        )
}

impl Nori {
    fn fit_column(&mut self, at: Coord, font_size: f32, w: &mut Window, cx: &mut Context<Self>) {
        let page = self.page();
        let table = self.table(at.block);
        let mut width = CELL_MIN_W;
        for (row, cells) in table.rows.iter().enumerate() {
            let span = table.span(Coord { row, ..at });
            if row != span.top || span.left != span.right {
                continue;
            }
            let cell = &cells[at.col];
            for line in cell.text.lines() {
                let mut run = w.text_style().to_run(line.len());
                run.font = gpui::font(page.font_family());
                if table.header_row && row == 0 || table.header_column && at.col == 0 {
                    run.font.weight = FontWeight::MEDIUM
                }
                let shape =
                    w.text_system()
                        .shape_line(line.to_owned().into(), px(font_size), &[run], None);
                width = width.max(f32::from(shape.width()).ceil() + 2. * CELL_PAD_X + 1.);
            }
        }
        self.table_mut(at.block).widths[at.col] = width;
        self.page_mut().mark_edited();
        self.save(cx)
    }
    pub(super) fn grid_menu(
        &self,
        area: Area,
        palette: bool,
        frame: MenuFrame,
        w: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let mut panel = frame
            .panel()
            .absolute()
            .id("table-menu")
            .occlude()
            .overflow_y_scroll()
            .on_mouse_down_out(cx.listener(|s, _, _, cx| {
                s.popup = None;
                s.tables.selected = None;
                cx.notify()
            }));
        if let Some(db) = self.linked_database(area.start.block) {
            return database::choices(self, db, area.start, frame, w, cx);
        }
        let table = self.table(area.start.block);
        let items = table.commands(area);
        let (width, height) = if palette {
            for bg in [false, true] {
                panel = panel.child(
                    div()
                        .text_size(px(CAPTION_FONT))
                        .text_color(rgb(LABEL))
                        .p(px(MENU_PAD))
                        .child(if bg { "Background color" } else { "Text color" }),
                );
                for i in (0..=TINTS.len()).step_by(SWATCH_COLUMNS as usize) {
                    let mut line = row().gap(px(SWATCH_GAP)).px(px(SWATCH_INSET));
                    for j in i..(i + SWATCH_COLUMNS as usize).min(TINTS.len() + 1) {
                        let idx = j.checked_sub(1);
                        let (_, fg, back) = idx.map_or(("Default", TEXT, POPOVER), |i| TINTS[i]);
                        line = line.child(
                            frame
                                .item((if bg { "grid-bg" } else { "grid-fg" }, j))
                                .w(px(MENU_ROW))
                                .justify_center()
                                .border_1()
                                .border_color(crate::theme::border())
                                .bg(rgb(if bg { back } else { POPOVER }))
                                .text_color(rgb(if bg { TEXT } else { fg }))
                                .child("A")
                                .on_click(cx.listener(move |s, _, w, cx| {
                                    let format = if bg {
                                        crate::rich_text::Format::Background(idx)
                                    } else {
                                        crate::rich_text::Format::Foreground(idx)
                                    };
                                    if let Some(color) = crate::block::Color::from_format(format) {
                                        s.workspace.remember_color(color);
                                    }
                                    s.table_mut(area.start.block).update_cells(area, |cell| {
                                        if bg {
                                            cell.background = idx
                                        } else {
                                            cell.foreground = idx
                                        }
                                    });
                                    s.table_changed(area.end, w, cx);
                                    s.select_area(area, w, cx);
                                })),
                        );
                    }
                    panel = panel.child(line)
                }
            }
            (SWATCH_WIDTH, 220.)
        } else {
            for (idx, &name) in items.iter().enumerate() {
                let glyph = match name {
                    TABLE_DELETE => "trash",
                    TABLE_DUP => "duplicate",
                    TABLE_LEFT => "table-left",
                    TABLE_RIGHT => "table-right",
                    TABLE_ABOVE => "sec-up",
                    TABLE_BELOW => "sec-down",
                    TABLE_COLOR => "block-color",
                    TABLE_CLEAR if area.axis == Axis::Cell => "table-clear",
                    TABLE_CLEAR => "table-clear-axis",
                    TABLE_MERGE => "table-merge",
                    TABLE_UNMERGE => "table-unmerge",
                    TABLE_HEADER_ROW => "table-row",
                    TABLE_HEADER_COL => "table-column",
                    TABLE_FIT => "page-wide",
                    _ => "viewTable",
                };
                let checked = (name == TABLE_HEADER_COL && table.header_column)
                    || (name == TABLE_HEADER_ROW && table.header_row);
                panel = panel.child(
                    frame
                        .item(("table-cmd", idx))
                        .when(self.selected == idx, |e| e.bg(rgb(HOVER)))
                        .child(icon(glyph, 17.))
                        .when(name == TABLE_DELETE, |e| e.text_color(rgb(0xff7369)))
                        .child(name)
                        .when(checked || name == TABLE_COLOR, |e| {
                            e.child(div().flex_1())
                                .child(icon(if checked { "check" } else { "right" }, 16.))
                        })
                        .on_hover(cx.listener(move |s, b: &bool, _, cx| {
                            if *b {
                                s.selected = idx;
                                cx.notify()
                            }
                        }))
                        .on_click(cx.listener(move |s, _, w, cx| {
                            cx.stop_propagation();
                            s.table_action(area, name, w, cx)
                        })),
                )
            }
            (
                BLOCK_WIDTH,
                (MENU_ROW + MENU_GAP) * items.len() as f32 + 2. * MENU_PAD,
            )
        };
        let size = w.viewport_size();
        let x = f32::from(self.menu_anchor.x)
            .min(f32::from(size.width) - width - TABLE_GAP)
            .max(TABLE_GAP);
        let y = f32::from(self.menu_anchor.y)
            .min(f32::from(size.height) - height - TABLE_GAP)
            .max(TABLE_GAP);
        panel
            .left(px(x))
            .top(px(y))
            .w(px(width))
            .max_h(relative(POPUP_VH / 100.))
    }
}
