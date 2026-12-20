use super::*;

#[derive(Clone, Copy)]
pub struct EdgeDrag {
    pub block: usize,
    pub axis: Option<Axis>,
    pub origin: Point<Pixels>,
    pub position: Point<Pixels>,
    pub size: (usize, usize),
    pub moved: bool,
}

fn delta(amount: f32, threshold: f32, step: f32) -> isize {
    let magnitude = ((amount.abs() - threshold).max(0.) / step).ceil() as isize;
    if amount < 0. { -magnitude } else { magnitude }
}

impl Table {
    fn resized(&self, dx: isize, dy: isize) -> (usize, usize) {
        let mut cols = self.widths.len().saturating_add_signed(dx).max(1);
        let mut rows = self.rows.len().saturating_add_signed(dy).max(1);
        if cols < self.widths.len()
            && (self
                .rows
                .iter()
                .any(|r| r[cols..].iter().any(|c| !c.text.is_empty()))
                || self.spans.iter().any(|s| s.right >= cols))
        {
            cols = self.widths.len()
        }
        if rows < self.rows.len()
            && (self.rows[rows..]
                .iter()
                .flatten()
                .any(|c| !c.text.is_empty())
                || self.spans.iter().any(|s| s.bottom >= rows))
        {
            rows = self.rows.len()
        }
        (cols, rows)
    }
}

impl Nori {
    pub fn start_grid_drag(
        &mut self,
        block: usize,
        axis: Option<Axis>,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        let size = self.table(block).resized(0, 0);
        self.tables.edge = Some(EdgeDrag {
            block,
            axis,
            origin: position,
            position,
            size,
            moved: false,
        });
        self.tables.anchor = None;
        cx.notify()
    }
    pub fn move_grid_drag(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(mut drag) = self.tables.edge else {
            return;
        };
        let dx = f32::from(position.x - drag.origin.x);
        let dy = f32::from(position.y - drag.origin.y);
        drag.position = position;
        drag.moved |= dx.abs().max(dy.abs()) >= 3.;
        let x = if drag.axis == Some(Axis::Row) {
            0
        } else {
            delta(dx, TABLE_DRAG_X, TABLE_STEP_X)
        };
        let y = if drag.axis == Some(Axis::Column) {
            0
        } else {
            delta(dy, TABLE_DRAG_Y, TABLE_STEP_Y)
        };
        drag.size = self.table(drag.block).resized(x, y);
        self.tables.edge = Some(drag);
        cx.notify()
    }
    pub fn commit_grid_drag(
        &mut self,
        position: Point<Pixels>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.move_grid_drag(position, cx);
        let Some(drag) = self.tables.edge.take() else {
            return;
        };
        let t = self.table_mut(drag.block);
        let (cols, rows) = if drag.moved {
            drag.size
        } else {
            t.resized(
                isize::from(drag.axis != Some(Axis::Row)),
                isize::from(drag.axis != Some(Axis::Column)),
            )
        };
        if (cols, rows) == (t.widths.len(), t.rows.len()) {
            return;
        }
        if !t.row_keys.is_empty() {
            t.row_keys.resize_with(rows, Default::default);
        }
        if !t.column_keys.is_empty() {
            t.column_keys.resize_with(cols, Default::default);
        }
        t.widths.resize(cols, CELL_WIDTH);
        t.rows.resize_with(rows, Vec::new);
        for row in &mut t.rows {
            row.resize_with(cols, Cell::default)
        }
        let at = Coord {
            block: drag.block,
            row: if drag.axis == Some(Axis::Column) {
                0
            } else {
                rows - 1
            },
            col: if drag.axis == Some(Axis::Row) {
                0
            } else {
                cols - 1
            },
        };
        self.table_changed(at, w, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::{TABLE_DRAG_X, TABLE_DRAG_Y, TABLE_STEP_X, TABLE_STEP_Y, Table, delta};
    #[test]
    fn drag_stops_at_filled_tracks() {
        let mut t = Table::default();
        t.rows[1][1].text = "keep".into();
        assert_eq!(t.resized(-1, -1), (2, 2));
        assert_eq!(t.resized(-3, -3), (3, 3));
        assert_eq!(t.resized(1, 3), (4, 6));
        for (dx, expected) in [(0., 0), (30., 0), (-31., -1), (150., 1), (151., 2)] {
            assert_eq!(delta(dx, TABLE_DRAG_X, TABLE_STEP_X), expected);
        }
        assert_eq!(delta(41., TABLE_DRAG_Y, TABLE_STEP_Y), 2);
    }
}
