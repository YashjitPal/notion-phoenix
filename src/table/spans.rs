use super::*;

// Spans are inclusive. Only the upper-left cell holds content.
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Debug)]
pub struct Span {
    pub top: usize,
    pub bottom: usize,
    pub left: usize,
    pub right: usize,
}
impl From<Area> for Span {
    fn from(area: Area) -> Self {
        let (top, bottom, left, right) = area.bounds();
        Self {
            top,
            bottom,
            left,
            right,
        }
    }
}
impl Span {
    fn intersects(self, b: Span) -> bool {
        self.top <= b.bottom && self.bottom >= b.top && self.left <= b.right && self.right >= b.left
    }
    fn multiple(self) -> bool {
        self.top < self.bottom || self.left < self.right
    }
    fn anchor(self, block: usize) -> Coord {
        Coord {
            block,
            row: self.top,
            col: self.left,
        }
    }
    pub fn area(self, block: usize) -> Area {
        Area {
            start: self.anchor(block),
            end: Coord {
                block,
                row: self.bottom,
                col: self.right,
            },
            axis: Axis::Cell,
        }
    }
    fn crosses_row(self) -> bool {
        self.top == 0 && self.bottom > 0
    }
    fn crosses_column(self) -> bool {
        self.left == 0 && self.right > 0
    }
}
impl Table {
    pub fn fix_headers(&mut self) {
        self.spans.retain(|span| {
            !(span.crosses_row() && self.header_row || span.crosses_column() && self.header_column)
        });
    }
    pub fn valid_spans(&self) -> bool {
        self.spans.iter().enumerate().all(|(idx, &span)| {
            span.top <= span.bottom
                && span.left <= span.right
                && span.bottom < self.rows.len()
                && span.right < self.widths.len()
                && span.multiple()
                && !(span.crosses_row() && self.header_row
                    || span.crosses_column() && self.header_column)
                && !self.spans[..idx].iter().any(|s| s.intersects(span))
                && (span.top..=span.bottom).all(|r| {
                    (span.left..=span.right).all(|c| {
                        (r == span.top && c == span.left) || self.rows[r][c].text.is_empty()
                    })
                })
        })
    }
    pub fn span(&self, at: Coord) -> Span {
        let point = Span::from(Area::single(at));
        self.spans
            .iter()
            .find(|s| s.intersects(point))
            .copied()
            .unwrap_or(point)
    }
    pub fn anchor(&self, at: Coord) -> Coord {
        self.span(at).anchor(at.block)
    }
    pub fn expanded(&self, area: Area) -> Area {
        if area.axis != Axis::Cell {
            return area;
        }
        let mut span = Span::from(area);
        loop {
            let old = span;
            for &other in &self.spans {
                if span.intersects(other) {
                    span = Span {
                        top: span.top.min(other.top),
                        bottom: span.bottom.max(other.bottom),
                        left: span.left.min(other.left),
                        right: span.right.max(other.right),
                    }
                }
            }
            if span == old {
                return span.area(area.start.block);
            }
        }
    }
    pub fn overlaps(&self, area: Area) -> bool {
        self.spans.iter().any(|s| s.intersects(area.into()))
    }
    pub fn warning(&self, area: Area, command: &str) -> Option<&'static str> {
        let span = Span::from(self.expanded(area));
        match command {
            TABLE_MERGE if self.header_row && span.crosses_row() => Some(TABLE_CROSS_ROW),
            TABLE_MERGE if self.header_column && span.crosses_column() => Some(TABLE_CROSS_COL),
            TABLE_HEADER_ROW if self.spans.iter().any(|s| s.crosses_row()) => {
                Some(TABLE_UNMERGE_ROW)
            }
            TABLE_HEADER_COL if self.spans.iter().any(|s| s.crosses_column()) => {
                Some(TABLE_UNMERGE_COL)
            }
            TABLE_DUP if self.overlaps(area) => Some(TABLE_UNMERGE_DUP),
            _ => None,
        }
    }
    pub fn merge(&mut self, area: Area) -> Coord {
        let span = Span::from(self.expanded(area));
        if !span.multiple() || self.warning(area, TABLE_MERGE).is_some() {
            return area.start;
        }
        self.spans.retain(|s| !s.intersects(span));
        let anchor = std::mem::take(&mut self.rows[span.top][span.left]);
        self.update_cells(span.area(area.start.block), |cell| *cell = Cell::default());
        self.rows[span.top][span.left] = anchor;
        self.spans.push(span);
        span.anchor(area.start.block)
    }
    pub fn unmerge(&mut self, area: Area) {
        self.spans.retain(|s| !s.intersects(area.into()))
    }
    // When the original anchor is deleted, carry its text to the next survivor.
    pub fn shift_spans(&mut self, rows: bool, index: usize, amount: isize) {
        self.spans.retain_mut(|span| {
            let (mut start, mut end) = if rows {
                (span.top, span.bottom)
            } else {
                (span.left, span.right)
            };
            if amount > 0 {
                if start >= index {
                    start += amount as usize
                }
                if end >= index {
                    end += amount as usize
                }
            } else {
                let after = index + amount.unsigned_abs();
                if start >= index && end < after {
                    return false;
                }
                if start >= index && start < after && end >= after {
                    let (from, to) = if rows {
                        ((start, span.left), (after, span.left))
                    } else {
                        ((span.top, start), (span.top, after))
                    };
                    self.rows[to.0][to.1] = std::mem::take(&mut self.rows[from.0][from.1]);
                }
                if start >= index {
                    start = start.max(after) - amount.unsigned_abs()
                }
                if end >= index {
                    end = (end + 1).max(after) - amount.unsigned_abs() - 1
                }
            }
            if rows {
                span.top = start;
                span.bottom = end
            } else {
                span.left = start;
                span.right = end
            }
            span.multiple()
        });
    }
    pub fn allow_move(&self, from: Coord, to: Coord, axis: Axis) -> bool {
        !self.overlaps(self.area(from, axis)) && !self.overlaps(self.area(to, axis))
    }
}
