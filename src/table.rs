//! Simple tables are page blocks. Their cells hold rich text, not database records.
mod resize;
mod spans;
use super::*;
use crate::{
    reference::*,
    rich_text::{Format, Marks},
};
use serde::{Deserialize, Serialize};
pub(crate) use spans::Span;
use std::collections::HashMap;

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Cell {
    pub text: String,
    #[serde(default, skip_serializing_if = "Marks::is_empty")]
    pub marks: Marks,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foreground: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<usize>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Table {
    // Stable row and column identities for linked tables. Empty for ordinary
    // local tables. A duplicate gets a fresh identity even if its text matches.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) row_keys: Vec<crate::block::BlockId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) column_keys: Vec<crate::block::BlockId>,
    pub widths: Vec<f32>,
    pub rows: Vec<Vec<Cell>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub spans: Vec<Span>,
    pub header_row: bool,
    pub header_column: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Coord {
    pub block: usize,
    pub row: usize,
    pub col: usize,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Axis {
    Row,
    Column,
    Cell,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Area {
    pub start: Coord,
    pub end: Coord,
    pub axis: Axis,
}

impl Area {
    pub fn single(at: Coord) -> Self {
        Self {
            start: at,
            end: at,
            axis: Axis::Cell,
        }
    }
    pub fn bounds(self) -> (usize, usize, usize, usize) {
        (
            self.start.row.min(self.end.row),
            self.start.row.max(self.end.row),
            self.start.col.min(self.end.col),
            self.start.col.max(self.end.col),
        )
    }
    pub fn contains(self, at: Coord) -> bool {
        let (r, s, c, d) = self.bounds();
        at.block == self.start.block && (r..=s).contains(&at.row) && (c..=d).contains(&at.col)
    }
}

impl Default for Table {
    fn default() -> Self {
        Self::empty(TABLE_SIZE.0, TABLE_SIZE.1)
    }
}

impl Table {
    fn empty(rows: usize, cols: usize) -> Self {
        Self {
            row_keys: Vec::new(),
            column_keys: Vec::new(),
            widths: vec![CELL_WIDTH; cols],
            rows: vec![vec![Cell::default(); cols]; rows],
            spans: vec![],
            header_row: false,
            header_column: false,
        }
    }
    pub fn valid(&self) -> bool {
        !self.rows.is_empty()
            && !self.widths.is_empty()
            && (self.row_keys.is_empty() || self.row_keys.len() == self.rows.len())
            && (self.column_keys.is_empty() || self.column_keys.len() == self.widths.len())
            && self
                .widths
                .iter()
                .all(|&v| v.is_finite() && v >= CELL_MIN_W)
            && self.rows.iter().all(|row| {
                row.len() == self.widths.len()
                    && row.iter().all(|c| {
                        c.marks.valid_for(&c.text)
                            && [c.foreground, c.background]
                                .into_iter()
                                .flatten()
                                .all(|i| i < TINTS.len())
                    })
            })
            && self.valid_spans()
    }
    pub fn area(&self, at: Coord, axis: Axis) -> Area {
        let mut a = Area {
            axis,
            ..Area::single(at)
        };
        match axis {
            Axis::Column => {
                a.start.row = 0;
                a.end.row = self.rows.len() - 1;
            }
            Axis::Row => {
                a.start.col = 0;
                a.end.col = self.widths.len() - 1;
            }
            Axis::Cell => {}
        }
        a
    }
    pub fn all(&self, block: usize) -> Area {
        Area {
            start: Coord {
                block,
                ..Default::default()
            },
            end: Coord {
                block,
                row: self.rows.len() - 1,
                col: self.widths.len() - 1,
            },
            axis: Axis::Cell,
        }
    }
    pub fn clamp(&self, mut at: Coord) -> Coord {
        at.row = at.row.min(self.rows.len() - 1);
        at.col = at.col.min(self.widths.len() - 1);
        at
    }
    // Navigation wraps horizontally between rows. Both ends of the table clamp.
    pub fn step(&self, mut at: Coord, dx: isize, dy: isize, wrap: bool) -> Coord {
        let span = self.span(at);
        let cols = self.widths.len();
        if dx > 0 {
            at.col = span.right;
        }
        if dy > 0 {
            at.row = span.bottom;
        }
        if wrap && dx != 0 {
            let original = self.anchor(at);
            let mut n = at.row * cols + at.col;
            loop {
                let next = n.saturating_add_signed(dx);
                if n == next || next >= self.rows.len() * cols {
                    return original;
                }
                n = next;
                let dest = Coord {
                    row: n / cols,
                    col: n % cols,
                    ..at
                };
                let anchor = self.anchor(dest);
                if anchor != original && (anchor.row == dest.row || dest.row == at.row) {
                    return anchor;
                }
            }
        }
        at.row = at.row.saturating_add_signed(dy);
        at.col = at.col.saturating_add_signed(dx);
        self.anchor(self.clamp(at))
    }
    pub fn commands(&self, area: Area) -> Vec<&'static str> {
        let mut v = vec![];
        let (r, s, c, d) = area.bounds();
        match area.axis {
            Axis::Cell => {
                let a = self.expanded(area);
                v.push(TABLE_COLOR);
                if a.start != a.end && !self.spans.contains(&Span::from(a)) {
                    v.push(TABLE_MERGE)
                }
                if self.overlaps(a) {
                    v.push(TABLE_UNMERGE)
                }
                v.push(TABLE_CLEAR);
            }
            Axis::Row => {
                if s == 0 {
                    v.push(TABLE_HEADER_ROW)
                }
                v.extend([
                    TABLE_COLOR,
                    TABLE_ABOVE,
                    TABLE_BELOW,
                    TABLE_DUP,
                    TABLE_CLEAR,
                ]);
                if s - r + 1 < self.rows.len() {
                    v.push(TABLE_DELETE)
                }
            }
            Axis::Column => {
                if d == 0 {
                    v.push(TABLE_HEADER_COL)
                }
                v.extend([TABLE_COLOR, TABLE_LEFT, TABLE_RIGHT, TABLE_DUP, TABLE_CLEAR]);
                if d - c + 1 < self.widths.len() {
                    v.push(TABLE_DELETE)
                }
            }
        }
        v
    }
    pub fn update_cells(&mut self, area: Area, mut update: impl FnMut(&mut Cell)) {
        let (r, s, c, d) = area.bounds();
        for row in &mut self.rows[r..=s] {
            for cell in &mut row[c..=d] {
                update(cell);
            }
        }
    }
    pub fn apply(&mut self, area: Area, command: &str) -> Coord {
        let (r, s, c, d) = area.bounds();
        let mut at = area.start;
        if self.warning(area, command).is_some() {
            return at;
        }
        match command {
            TABLE_MERGE => return self.merge(area),
            TABLE_UNMERGE => self.unmerge(area),
            TABLE_HEADER_ROW => self.header_row = !self.header_row,
            TABLE_HEADER_COL => self.header_column = !self.header_column,
            TABLE_CLEAR => self.update_cells(area, |cell| {
                cell.text.clear();
                cell.marks = Marks::default()
            }),
            TABLE_ABOVE | TABLE_BELOW => {
                at.row = if command == TABLE_ABOVE { r } else { s + 1 };
                self.shift_spans(true, at.row, 1);
                if !self.row_keys.is_empty() {
                    self.row_keys.insert(at.row, Default::default());
                }
                self.rows
                    .insert(at.row, vec![Cell::default(); self.widths.len()]);
            }
            TABLE_LEFT | TABLE_RIGHT => {
                at.col = if command == TABLE_LEFT { c } else { d + 1 };
                self.shift_spans(false, at.col, 1);
                if !self.column_keys.is_empty() {
                    self.column_keys.insert(at.col, Default::default());
                }
                self.widths.insert(at.col, CELL_WIDTH);
                for row in &mut self.rows {
                    row.insert(at.col, Cell::default())
                }
            }
            TABLE_DUP if area.axis == Axis::Row => {
                at.row = s + 1;
                self.shift_spans(true, at.row, (s + 1 - r) as isize);
                if !self.row_keys.is_empty() {
                    self.row_keys
                        .splice(at.row..at.row, (r..=s).map(|_| Default::default()));
                }
                self.rows.splice(
                    at.row..at.row,
                    self.rows[r..=s]
                        .iter()
                        .map(|row| row.iter().map(Cell::duplicate).collect())
                        .collect::<Vec<_>>(),
                );
            }
            TABLE_DUP if area.axis == Axis::Column => {
                at.col = d + 1;
                self.shift_spans(false, at.col, (d + 1 - c) as isize);
                if !self.column_keys.is_empty() {
                    self.column_keys
                        .splice(at.col..at.col, (c..=d).map(|_| Default::default()));
                }
                self.widths
                    .splice(at.col..at.col, self.widths[c..=d].to_vec());
                for row in &mut self.rows {
                    row.splice(
                        at.col..at.col,
                        row[c..=d].iter().map(Cell::duplicate).collect::<Vec<_>>(),
                    );
                }
            }
            TABLE_DELETE if area.axis == Axis::Row && s - r + 1 < self.rows.len() => {
                self.shift_spans(true, r, -((s + 1 - r) as isize));
                if !self.row_keys.is_empty() {
                    self.row_keys.drain(r..=s);
                }
                self.rows.drain(r..=s);
            }
            TABLE_DELETE if area.axis == Axis::Column && d - c + 1 < self.widths.len() => {
                self.shift_spans(false, c, -((d + 1 - c) as isize));
                if !self.column_keys.is_empty() {
                    self.column_keys.drain(c..=d);
                }
                self.widths.drain(c..=d);
                for row in &mut self.rows {
                    row.drain(c..=d);
                }
            }
            _ => {}
        }
        self.fix_headers();
        self.anchor(self.clamp(at))
    }
    pub fn reorder(&mut self, from: Coord, to: Coord, axis: Axis) {
        fn shift<T>(list: &mut Vec<T>, from: usize, to: usize) {
            let a = list.remove(from);
            list.insert(to, a);
        }
        if !self.allow_move(from, to, axis) {
            return;
        }
        let rows = axis == Axis::Row;
        let (a, b) = if rows {
            (from.row, to.row)
        } else {
            (from.col, to.col)
        };
        self.shift_spans(rows, a, -1);
        self.shift_spans(rows, b, 1);
        self.fix_headers();
        match axis {
            Axis::Row => {
                if !self.row_keys.is_empty() {
                    shift(&mut self.row_keys, from.row, to.row);
                }
                shift(&mut self.rows, from.row, to.row)
            }
            Axis::Column => {
                if !self.column_keys.is_empty() {
                    shift(&mut self.column_keys, from.col, to.col);
                }
                shift(&mut self.widths, from.col, to.col);
                for row in &mut self.rows {
                    shift(row, from.col, to.col)
                }
            }
            Axis::Cell => {}
        }
    }
    pub fn tsv(&self, area: Area) -> String {
        let (r, s, c, d) = area.bounds();
        self.rows[r..=s]
            .iter()
            .map(|row| {
                row[c..=d]
                    .iter()
                    .map(|cell| cell.marks.plain_text(&cell.text).replace(['\n', '\t'], " "))
                    .collect::<Vec<_>>()
                    .join("\t")
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
    pub fn paste(&mut self, area: Area, value: &str) -> Area {
        let (r, s, c, d) = area.bounds();
        let lines: Vec<_> = value
            .strip_suffix('\n')
            .unwrap_or(value)
            .split('\n')
            .map(|l| l.split('\t').collect::<Vec<_>>())
            .collect();
        let width = lines.iter().map(Vec::len).max().unwrap_or(1);
        let nr = lines.len() * ((s + 1 - r) / lines.len()).max(1);
        let nc = width * ((d + 1 - c) / width).max(1);
        let cols = (c + nc).max(self.widths.len());
        let rows = (r + nr).max(self.rows.len());
        self.unmerge(Area {
            start: Coord {
                row: r,
                col: c,
                ..area.start
            },
            end: Coord {
                row: r + nr - 1,
                col: c + nc - 1,
                ..area.end
            },
            axis: Axis::Cell,
        });
        if !self.row_keys.is_empty() {
            self.row_keys.resize_with(rows, Default::default);
        }
        if !self.column_keys.is_empty() {
            self.column_keys.resize_with(cols, Default::default);
        }
        self.widths.resize(cols, CELL_WIDTH);
        self.rows.resize_with(rows, Vec::new);
        for row in &mut self.rows {
            row.resize_with(cols, Cell::default)
        }
        for y in 0..nr {
            for x in 0..nc {
                let cell = &mut self.rows[r + y][c + x];
                cell.text = lines[y % lines.len()]
                    .get(x % width)
                    .copied()
                    .unwrap_or("")
                    .to_string();
                cell.marks = Marks::default();
            }
        }
        Area {
            start: Coord {
                row: r,
                col: c,
                ..area.start
            },
            end: Coord {
                row: r + nr - 1,
                col: c + nc - 1,
                ..area.start
            },
            axis: Axis::Cell,
        }
    }
}

pub struct Grid {
    pub fields: Vec<Vec<Entity<TextInput>>>,
    pub scroll: ScrollHandle,
    pub hover: bool,
    pub selector_hover: bool,
    pub selector_fade: Tween,
    pub add_hover: Option<Axis>,
    pub col_fade: Tween,
    pub row_fade: Tween,
}

#[derive(Default)]
pub struct Tables {
    pub grids: HashMap<usize, Grid>,
    pub edge: Option<resize::EdgeDrag>,
    pub selected: Option<Area>,
    pub rich: Option<Coord>,
    pub anchor: Option<Coord>,
    pub resizing: Option<(Coord, Pixels, f32)>,
}

impl Tables {
    pub fn field(&self, at: Coord) -> Option<&Entity<TextInput>> {
        self.grids.get(&at.block)?.fields.get(at.row)?.get(at.col)
    }
    pub fn new(page: &Page, w: &mut Window, cx: &mut Context<Nori>) -> Self {
        let mut result = Self::default();
        for (block, b) in page.blocks.iter().enumerate() {
            let Some(t) = &b.table else { continue };
            let fields = t
                .rows
                .iter()
                .enumerate()
                .map(|(row, cells)| {
                    cells
                        .iter()
                        .enumerate()
                        .map(|(col, cell)| {
                            let at = Coord { block, row, col };
                            let input = cx.new(|cx| {
                                let mut f = TextInput::new(cell.text.clone(), " ", false, cx);
                                f.table_cell = true;
                                f.marks = cell.marks.clone();
                                f
                            });
                            cx.subscribe_in(&input, w, move |s, input, event, w, cx| {
                                if s.tables.field(at) == Some(input) && !s.page().locked {
                                    s.cell_event(at, event, w, cx)
                                }
                            })
                            .detach();
                            input
                        })
                        .collect()
                })
                .collect();
            result.grids.insert(
                block,
                Grid {
                    fields,
                    scroll: ScrollHandle::new(),
                    hover: false,
                    selector_hover: false,
                    selector_fade: Tween::ease_in_out(),
                    add_hover: None,
                    col_fade: Tween::delayed(TABLE_DELAY_MS),
                    row_fade: Tween::delayed(TABLE_DELAY_MS),
                },
            );
        }
        result
    }
}

impl Nori {
    pub(crate) fn linked_database(&self, block: usize) -> Option<&crate::notion::database::Index> {
        let b = self.page().blocks.get(block)?;
        self.workspace
            .notion
            .get(&self.id())?
            .database
            .as_ref()
            .filter(|db| db.matches(b))
    }
    pub(crate) fn database_value(
        &mut self,
        at: Coord,
        value: String,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.page().locked
            || !self
                .linked_database(at.block)
                .is_some_and(|db| db.can_edit(at.row, at.col) && db.aligned(self.table(at.block)))
        {
            return;
        }
        let cell = &mut self.table_mut(at.block).rows[at.row][at.col];
        cell.text = value;
        cell.marks = Marks::default();
        self.popup = None;
        self.focus.focus(w, cx);
        self.tables.selected = None;
        self.page_mut().mark_edited();
        self.save(cx);
    }
    pub fn end_resize(&mut self, cx: &mut Context<Self>) {
        if let Some((at, _, width)) = self.tables.resizing.take()
            && self.table(at.block).widths[at.col] != width
        {
            self.page_mut().mark_edited();
            self.save(cx)
        }
    }
    pub fn table(&self, block: usize) -> &Table {
        self.page().blocks[block].table.as_deref().unwrap()
    }
    pub fn table_mut(&mut self, block: usize) -> &mut Table {
        self.page_mut().blocks[block].table.as_deref_mut().unwrap()
    }

    pub fn focused_cell(&self, w: &Window, cx: &App) -> Option<Coord> {
        self.tables.grids.iter().find_map(|(&block, grid)| {
            grid.fields.iter().enumerate().find_map(|(row, fields)| {
                fields
                    .iter()
                    .position(|f| f.read(cx).focus_handle(cx).is_focused(w))
                    .map(|col| Coord { block, row, col })
            })
        })
    }
    pub fn focus_cell(&mut self, at: Coord, end: bool, w: &mut Window, cx: &mut Context<Self>) {
        let at = self.table(at.block).anchor(at);
        if let Some(db) = self.linked_database(at.block)
            && !db.text_input(at.row, at.col)
        {
            return;
        }
        let Some(field) = self.tables.field(at) else {
            return;
        };
        if self.page().locked {
            return;
        }
        self.reveal_cell(at, cx);
        field.update(cx, |f, cx| {
            f.focus_at(if end { usize::MAX } else { 0 }, w, cx)
        });
        self.tables.selected = None;
        cx.notify();
    }

    pub fn reveal_cell(&self, at: Coord, cx: &App) {
        let Some(field) = self.tables.field(at) else {
            return;
        };
        let grid = &self.tables.grids[&at.block];
        let table = self.table(at.block);
        let left = table.widths[..at.col].iter().sum::<f32>();
        let width = f32::from(grid.scroll.bounds().size.width);
        if width > 0. {
            let right = left + table.widths[at.col] + TABLE_GAP;
            let x = f32::from(grid.scroll.offset().x);
            grid.scroll
                .set_offset(point(px(x.min(-left).max(width - right).min(0.)), px(0.)));
        }
        if let Some(bounds) = field.read(cx).text_bounds() {
            let view = self.scroll.bounds();
            let delta = if bounds.top() < view.top() {
                view.top() - bounds.top() + px(CELL_PAD_Y)
            } else if bounds.bottom() > view.bottom() {
                view.bottom() - bounds.bottom() - px(CELL_PAD_Y)
            } else {
                px(0.)
            };
            if delta != px(0.) {
                let mut p = self.scroll.offset();
                p.y += delta;
                self.scroll.set_offset(p)
            }
        }
    }
    pub(crate) fn sync_cell(&mut self, at: Coord, typing: bool, cx: &mut Context<Self>) {
        let field = self.tables.field(at).unwrap().read(cx);
        let cell = &mut self.table_mut(at.block).rows[at.row][at.col];
        if cell.text == field.content.as_ref() && cell.marks == field.marks {
            return;
        }
        cell.text = field.content.to_string();
        cell.marks = field.marks.clone();
        self.editor_state.previous = Some((
            at.block + 1,
            if typing {
                field.previous_selection.clone()
            } else {
                field.selected_range.clone()
            },
        ));
        self.editor_state.typed = typing && !field.converted;
        let id = self.id();
        self.editor_state.history.entry(id).or_default().next_cell = Some(at);
        self.page_mut().mark_edited();
        self.save(cx)
    }
    fn cell_event(&mut self, at: Coord, event: &Edit, w: &mut Window, cx: &mut Context<Self>) {
        match event {
            Edit::OpenThread(id) => self.open_thread(*id, Some(at.block), w, cx),
            Edit::Change => {
                self.editor_state.bar.hide();
                if self.editor_state.suggesting {
                    self.propose(at.block + 1, Some(at), w, cx);
                }
                self.sync_cell(at, true, cx)
            }
            Edit::SelectBlocks => self.select_area(self.table(at.block).all(at.block), w, cx),
            Edit::Selection | Edit::PointerStart(_) => {
                self.editor_state.bar.hide();
                self.clear_selection(cx);
                if matches!(event, Edit::PointerStart(_)) {
                    self.tables.anchor = Some(at);
                }
                if self
                    .tables
                    .field(at)
                    .unwrap()
                    .read(cx)
                    .focus_handle(cx)
                    .is_focused(w)
                {
                    self.tables.rich = Some(at);
                    self.selection_changed(at.block + 1, w, cx);
                }
                cx.notify()
            }
            Edit::Split(_) | Edit::Step(_) | Edit::Collapse(_) => {
                let (dx, dy) = match event {
                    Edit::Step(dir) => (0, *dir),
                    Edit::Collapse(right) => (if *right { 1 } else { -1 }, 0),
                    _ => (0, 1),
                };
                let next = self.table(at.block).step(at, dx, dy, true);
                if next != at {
                    self.focus_cell(next, dx < 0 || dy != 0, w, cx);
                }
            }
            Edit::Submit => self.extend_table(at, w, cx),
            Edit::PasteLines(text, ..) => self.grid_paste(Area::single(at), text, w, cx),
            Edit::Mention(target, other, start) => {
                self.tables.rich = Some(at);
                self.follow_mention(*target, *other, at.block + 1, *start, w, cx);
            }
            Edit::Equation(start) => {
                self.tables.rich = Some(at);
                self.open_equation(at.block + 1, Some(*start), w, cx);
            }
            Edit::FollowLink(link) => self.follow_link(link, w, cx),
            _ => {}
        }
    }
    fn extend_table(&mut self, at: Coord, w: &mut Window, cx: &mut Context<Self>) {
        if at.row + 1 == self.table(at.block).rows.len() {
            self.table_action(Area::single(at), TABLE_BELOW, w, cx)
        }
    }
    pub fn select_area(&mut self, area: Area, w: &mut Window, cx: &mut Context<Self>) {
        self.editor_state.bar.hide();
        self.tables.selected = Some(area);
        self.reveal_cell(area.end, cx);
        self.focus.focus(w, cx);
        cx.notify()
    }
    fn grid_paste(&mut self, area: Area, text: &str, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(db) = self.linked_database(area.start.block) {
            let (r, s, c, d) = area.bounds();
            let lines: Vec<_> = text
                .strip_suffix('\n')
                .unwrap_or(text)
                .split('\n')
                .collect();
            let cols = lines
                .iter()
                .map(|l| l.split('\t').count())
                .max()
                .unwrap_or(1);
            let height = lines.len() * ((s + 1 - r) / lines.len()).max(1);
            let width = cols * ((d + 1 - c) / cols).max(1);
            if !(r..r + height).all(|y| (c..c + width).all(|x| db.text_input(y, x))) {
                self.toasts.post("Paste into editable database cells only.");
                cx.notify();
                return;
            }
        }
        let pasted = self.table_mut(area.start.block).paste(area, text);
        self.table_changed(pasted.end, w, cx);
        self.select_area(pasted, w, cx);
    }
    pub fn table_changed(&mut self, at: Coord, w: &mut Window, cx: &mut Context<Self>) {
        self.popup = None;
        self.page_mut().mark_edited();
        let old = self.tables.grids.get(&at.block).map(|g| g.scroll.clone());
        self.rebuild(w, cx);
        if let Some(scroll) = old {
            self.tables.grids.get_mut(&at.block).unwrap().scroll = scroll;
        }
        self.focus_cell(at, true, w, cx);
        self.save(cx)
    }
    pub fn table_action(&mut self, area: Area, cmd: &str, w: &mut Window, cx: &mut Context<Self>) {
        let i = area.start.block;
        if self.page().locked || !self.tables.grids.contains_key(&i) {
            return;
        }
        if self.linked_database(i).is_some() && cmd != TABLE_FIT {
            self.popup = None;
            self.toasts.post("Change database structure in Notion.");
            cx.notify();
            return;
        }
        if let Some(warning) = self.table(i).warning(area, cmd) {
            self.popup = None;
            self.toasts.post(warning);
            cx.notify();
            return;
        }
        if cmd == TABLE_COLOR {
            self.show(Popup::Table(area, true), w, cx);
            return;
        }
        let at = if cmd == TABLE_FIT {
            let available =
                f32::from(self.tables.grids[&i].scroll.bounds().size.width) - TABLE_GAP - 1.;
            let t = self.table_mut(i);
            let width = (available / t.widths.len() as f32).max(CELL_MIN_W);
            t.widths.fill(width);
            area.start
        } else {
            self.table_mut(i).apply(area, cmd)
        };
        self.table_changed(at, w, cx)
    }
    pub fn open_table_menu(
        &mut self,
        area: Area,
        p: Point<Pixels>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let area = self.table(area.start.block).expanded(area);
        self.menu_anchor = p;
        self.tables.selected = Some(area);
        self.show(Popup::Table(area, false), w, cx)
    }
    fn cell_format(&mut self, area: Area, format: Format, w: &mut Window, cx: &mut Context<Self>) {
        let table = self.table_mut(area.start.block);
        let first = &table.rows[area.start.row][area.start.col];
        let enable = !first.marks.active(0..first.text.len(), format);
        table.update_cells(area, |cell| {
            cell.marks
                .apply(0..cell.text.len(), |s| s.set(format, enable))
        });
        self.table_changed(area.end, w, cx);
        self.select_area(area, w, cx)
    }
    pub fn table_keys(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.tables.grids.is_empty() || self.page().locked || self.presentation.is_some() {
            return false;
        }
        let mods = e.keystroke.modifiers;
        let key = e.keystroke.key.as_str();
        if key == "escape" {
            if self.tables.edge.take().is_some() {
                return true;
            }
            if let Some((at, _, width)) = self.tables.resizing.take() {
                self.table_mut(at.block).widths[at.col] = width;
                return true;
            }
        }
        if let Some(Popup::Table(area, _)) = self.popup
            && let Some(db) = self.linked_database(area.start.block)
        {
            let options: Vec<_> = db
                .options(area.start.col)
                .map(str::to_owned)
                .chain((db.kind(area.start.col) == "select").then(String::new))
                .collect();
            match key {
                "escape" => self.popup = None,
                "enter" => {
                    if let Some(v) = options.get(self.selected) {
                        self.database_value(area.start, v.clone(), w, cx);
                    }
                }
                "up" | "down" if !options.is_empty() => {
                    let n = options.len();
                    self.selected = (self.selected + if key == "up" { n - 1 } else { 1 }) % n;
                    self.results_scroll.scroll_to_item(self.selected);
                }
                _ => return false,
            }
            cx.notify();
            return true;
        }
        if let Some(Popup::Table(area, palette)) = self.popup {
            let items = self.table(area.start.block).commands(area);
            match key {
                "escape" | "left" if palette => self.show(Popup::Table(area, false), w, cx),
                "escape" => {
                    self.popup = None;
                    self.select_area(area, w, cx)
                }
                "up" | "down" if !palette => {
                    self.selected = (self.selected + if key == "up" { items.len() - 1 } else { 1 })
                        % items.len();
                }
                "enter" | "right" if !palette => {
                    if let Some(&item) = items.get(self.selected)
                        && (key == "enter" || item == TABLE_COLOR)
                    {
                        self.table_action(area, item, w, cx)
                    }
                }
                _ => return false,
            }
            return true;
        }
        if self.popup.is_some()
            || self.editor_state.find.open
            || self.editor_state.link_field.is_some()
        {
            return false;
        }
        let selected = self.tables.selected.filter(|_| self.focus.is_focused(w));
        let Some(at) = selected.map(|a| a.end).or_else(|| self.focused_cell(w, cx)) else {
            return false;
        };
        if let Some(db) = self.linked_database(at.block) {
            if selected.is_some() && !(mods.control && key == "c") {
                if key == "escape" {
                    self.tables.selected = None;
                    cx.notify();
                } else if key == "enter" {
                    self.focus_cell(at, true, w, cx);
                } else if mods.control
                    && key == "v"
                    && let Some(text) = crate::clipboard::read(cx).and_then(|v| v.text())
                {
                    self.grid_paste(selected.unwrap(), &text.replace("\r\n", "\n"), w, cx);
                }
                return true;
            }
            if key == "tab" && !mods.control && !mods.alt {
                let t = self.table(at.block);
                let width = t.widths.len();
                let count = width * t.rows.len();
                let current = at.row * width + at.col;
                for delta in 1..count {
                    let index = (current + if mods.shift { count - delta } else { delta }) % count;
                    if db.text_input(index / width, index % width) {
                        self.focus_cell(
                            Coord {
                                row: index / width,
                                col: index % width,
                                ..at
                            },
                            true,
                            w,
                            cx,
                        );
                        break;
                    }
                }
                return true;
            }
        }
        let command = crate::editor::editor_command(key, mods);
        if selected.is_none() && command == Some("openEquationMenu") {
            self.tables.rich = Some(at);
            self.open_equation(at.block + 1, None, w, cx);
            return true;
        }
        if selected.is_none() && command == Some("openLinkMenuOrOpenSearch") {
            let field = self.tables.field(at).unwrap().read(cx);
            if !field.selected_range.is_empty()
                || field.marks.link_at(field.cursor_offset()).is_some()
            {
                self.tables.rich = Some(at);
                self.edit_link(at.block + 1, w, cx);
                return true;
            }
        }
        let style = match command {
            Some("toggleBold") => Some(Format::Bold),
            Some("toggleItalics") => Some(Format::Italic),
            Some("toggleStrike") => Some(Format::Strike),
            Some("toggleUnderline") => Some(Format::Underline),
            Some("toggleCode") => Some(Format::Code),
            Some("clearTextFormat") => Some(Format::Clear),
            Some("toggleHighlight") => Some(self.workspace.last_color().format()),
            _ => None,
        };
        if let Some(format) = style {
            if let Some(area) = selected {
                self.cell_format(area, format, w, cx)
            } else {
                self.tables
                    .field(at)
                    .unwrap()
                    .update(cx, |f, cx| f.format(format, cx));
                self.sync_cell(at, false, cx);
            }
            return true;
        }
        if key == "tab" && !mods.control && !mods.alt {
            let next = self
                .table(at.block)
                .step(at, if mods.shift { -1 } else { 1 }, 0, true);
            if selected.is_some() {
                self.select_area(Area::single(next), w, cx)
            } else if next != at {
                self.focus_cell(next, true, w, cx)
            }
            return true;
        }
        if key == "escape" {
            if selected.is_some() {
                self.tables.selected = None
            } else {
                self.select_area(Area::single(at), w, cx)
            }
            return true;
        }
        let Some(area) = selected else {
            return mods.control && key == "d";
        };
        let (r, s, c, d) = area.bounds();
        if mods.control {
            match key {
                "a" => self.select_area(self.table(at.block).all(at.block), w, cx),
                "c" | "x" => {
                    crate::clipboard::write(
                        cx,
                        ClipboardItem::new_string(self.table(at.block).tsv(area)),
                    );
                    if key == "x" {
                        self.table_action(area, TABLE_CLEAR, w, cx)
                    }
                }
                "v" => {
                    if let Some(text) = crate::clipboard::read(cx).and_then(|item| item.text()) {
                        self.grid_paste(
                            area,
                            &text.replace("\r\n", "\n").replace('\r', "\n"),
                            w,
                            cx,
                        )
                    }
                }
                "d" if area.axis != Axis::Cell => self.table_action(area, TABLE_DUP, w, cx),
                "d" | "r" => {
                    let t = self.table_mut(at.block);
                    t.unmerge(area);
                    for y in r..=s {
                        for x in c..=d {
                            t.rows[y][x] = if key == "d" {
                                t.rows[r][x].clone()
                            } else {
                                t.rows[y][c].clone()
                            };
                        }
                    }
                    self.table_changed(at, w, cx);
                    self.select_area(area, w, cx)
                }
                _ => return false,
            }
        } else {
            match key {
                "up" | "down" | "right" | "left" => {
                    let dx = isize::from(key == "right") - isize::from(key == "left");
                    let dy = isize::from(key == "down") - isize::from(key == "up");
                    let end = self.table(at.block).step(at, dx, dy, !mods.shift);
                    self.select_area(
                        if mods.shift {
                            Area {
                                start: area.start,
                                end,
                                axis: Axis::Cell,
                            }
                        } else {
                            Area::single(end)
                        },
                        w,
                        cx,
                    )
                }
                "enter" if mods.shift => self.extend_table(at, w, cx),
                "enter" => self.focus_cell(at, true, w, cx),
                "delete" | "backspace" => {
                    let cmd = if self.table(at.block).commands(area).contains(&TABLE_DELETE) {
                        TABLE_DELETE
                    } else {
                        TABLE_CLEAR
                    };
                    self.table_action(area, cmd, w, cx);
                }
                _ if !mods.alt && e.keystroke.key_char.is_some() => {
                    let at = self.table(at.block).anchor(at);
                    let cell = &mut self.table_mut(at.block).rows[at.row][at.col];
                    cell.text = e.keystroke.key_char.clone().unwrap();
                    cell.marks = Marks::default();
                    self.table_changed(at, w, cx)
                }
                _ => return false,
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::{Area, Axis, Coord, Table};
    use crate::reference::*;
    fn at(row: usize, col: usize) -> Coord {
        Coord { block: 0, row, col }
    }
    fn region(r: usize, c: usize, y: usize, x: usize) -> Area {
        Area {
            start: at(r, c),
            end: at(y, x),
            axis: Axis::Cell,
        }
    }
    #[test]
    fn paste_tiles_and_grows() {
        let mut t = Table::default();
        let a = t.paste(region(1, 1, 0, 0), "λ\n月\n");
        assert_eq!(t.tsv(a), "λ\tλ\n月\t月");
        let b = t.paste(Area::single(at(2, 2)), "a\tb\tc\nd\te");
        assert_eq!(t.tsv(b), "a\tb\tc\nd\te\t");
        assert_eq!(t.widths.len(), 5);
        assert_eq!(t.rows.len(), 4);
        assert!(t.valid());
        let mut bad = t.clone();
        bad.rows[0].pop();
        assert!(!bad.valid());
    }
    #[test]
    fn table_headers_and_merge_boundaries() {
        let mut t = Table::default();
        t.paste(Area::single(at(0, 0)), "a\tb\nc\td");
        let a = region(0, 0, 1, 1);
        t.apply(a, TABLE_HEADER_ROW);
        assert_eq!(t.warning(a, TABLE_MERGE), Some(TABLE_CROSS_ROW));
        t.apply(a, TABLE_MERGE);
        assert_eq!(t.tsv(a), "a\tb\nc\td");
        t.apply(a, TABLE_HEADER_ROW);
        t.apply(a, TABLE_MERGE);
        assert_eq!(t.warning(a, TABLE_HEADER_COL), Some(TABLE_UNMERGE_COL));
        assert_eq!(
            t.commands(Area::single(at(0, 0))),
            [TABLE_COLOR, TABLE_UNMERGE, TABLE_CLEAR]
        );
        assert_eq!(t.tsv(a), "a\t\n\t");
        assert_eq!(t.step(at(0, 0), 1, 0, true), at(0, 2));
        assert_eq!(t.step(at(0, 2), 1, 0, true), at(1, 2));
        assert_eq!(t.step(at(0, 0), 0, 1, true), at(2, 0));
        assert_eq!(t.step(at(2, 2), 1, 0, true), at(2, 2));
        assert_eq!(t.step(at(0, 0), -1, 0, true), at(0, 0));
        let b = region(1, 1, 2, 2);
        assert_eq!(t.expanded(b), t.all(0));
        t.apply(b, TABLE_MERGE);
        assert_eq!(t.spans.len(), 1);
        assert_eq!(t.span(at(2, 2)).area(0), t.all(0));
        t.apply(Area::single(at(0, 0)), TABLE_UNMERGE);
        assert!(t.spans.is_empty());
        assert!(t.valid());
    }
    #[test]
    fn change_tracks_and_preserve_anchor() {
        let mut t = Table::default();
        t.rows[0][0].text = "value".into();
        t.apply(region(0, 0, 1, 1), TABLE_MERGE);
        let top = t.area(at(0, 0), Axis::Row);
        assert_eq!(t.warning(top, TABLE_DUP), Some(TABLE_UNMERGE_DUP));
        assert!(!t.allow_move(at(0, 0), at(2, 0), Axis::Row));
        t.apply(top, TABLE_BELOW);
        assert_eq!(t.anchor(at(2, 1)), at(0, 0));
        t.apply(top, TABLE_DELETE);
        assert_eq!(t.rows[0][0].text, "value");
        assert!(t.valid());
        let left = t.area(at(0, 0), Axis::Column);
        t.apply(left, TABLE_RIGHT);
        assert_eq!(t.anchor(at(1, 2)), at(0, 0));
        t.apply(left, TABLE_DELETE);
        assert_eq!(t.rows[0][0].text, "value");
        assert!(t.valid());
        let value = serde_json::to_vec(&t).unwrap();
        let saved = serde_json::from_slice::<Table>(&value).unwrap();
        assert!(saved == t);
        t.apply(top, TABLE_DELETE);
        t.apply(left, TABLE_DELETE);
        assert!(t.spans.is_empty() && t.valid());
        assert_eq!(t.rows[0][0].text, "value");
    }
    #[test]
    fn move_duplicate_delete_tracks() {
        let mut t = Table::default();
        t.paste(Area::single(at(0, 0)), "a\tb\tc\nd\te\tf");
        t.widths[0] = 150.;
        t.reorder(at(0, 0), at(0, 2), Axis::Column);
        assert_eq!(t.widths, [120., 120., 150.]);
        t.reorder(at(0, 0), at(1, 0), Axis::Row);
        let row = t.area(at(0, 0), Axis::Row);
        t.apply(row, TABLE_DUP);
        assert_eq!(t.tsv(region(0, 0, 2, 2)), "e\tf\td\ne\tf\td\nb\tc\ta");
        let columns = t.area(at(0, 2), Axis::Column);
        t.apply(columns, TABLE_DUP);
        assert_eq!(t.widths, [120., 120., 150., 150.]);
        let all = Area {
            axis: Axis::Column,
            ..t.all(0)
        };
        assert!(!t.commands(all).contains(&TABLE_DELETE));
        t.apply(all, TABLE_DELETE);
        assert_eq!(t.widths.len(), 4);
        assert!(t.valid());
    }
}
