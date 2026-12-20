//! Shared projections over the local grid and filtered Notion row IDs.
use super::*;
use crate::notion::database::View;
use jiff::{ToSpan, Zoned, civil::Date};

pub(super) struct Records<'a> {
    pub t: &'a Table,
    pub index: Option<&'a Index>,
    pub block: usize,
    pub rows: &'a [usize],
    pub cols: &'a [(usize, f32)],
    pub view: Option<&'a View>,
}
fn date(value: &str) -> Option<Date> {
    value.get(..10)?.parse().ok()
}
fn interval(value: &str) -> Option<(Date, Date)> {
    let start = date(value)?;
    let end = value
        .split_once(" → ")
        .and_then(|(_, v)| date(v))
        .unwrap_or(start);
    Some((start, end.max(start)))
}
impl Records<'_> {
    fn entry(&self, r: usize, cx: &mut Context<Nori>) -> Stateful<Div> {
        let i = self.block;
        let title = &self.t.rows[r][0].text;
        let remote = self
            .index
            .and_then(|d| d.row_page(self.t.row_keys[r]))
            .map(str::to_owned);
        row()
            .id(("record", r))
            .min_w_0()
            .gap(px(8.))
            .cursor_pointer()
            .rounded(px(5.))
            .px(px(7.))
            .py(px(5.))
            .hover(|e| e.bg(rgb(HOVER)))
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .truncate()
                    .font_weight(FontWeight::MEDIUM)
                    .child(if title.is_empty() {
                        "Untitled".to_owned()
                    } else {
                        title.clone()
                    }),
            )
            .on_click(cx.listener(move |s, _, w, cx| {
                cx.stop_propagation();
                if let Some(id) = &remote {
                    s.open_database_row(id.clone(), w, cx);
                } else if !s.page().locked {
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
            }))
    }
    fn axis(&self, dates: bool) -> Option<usize> {
        let count = self.t.widths.len();
        if let Some(col) = self
            .view
            .and_then(|v| if dates { v.date } else { v.group })
            .filter(|&c| c < count)
        {
            return Some(col);
        }
        if let Some(db) = self.index {
            let kinds: &[&str] = if dates {
                &["date", "created_time", "last_edited_time"]
            } else {
                &["status", "select", "multi_select", "checkbox", "people"]
            };
            return kinds
                .iter()
                .find_map(|k| (1..count).find(|&c| db.kind(c) == *k));
        }
        let key = if dates { "date" } else { "status" };
        (1..count)
            .find(|&c| self.t.rows[0][c].text.eq_ignore_ascii_case(key))
            .or_else(|| (!dates && count > 2).then_some(2))
    }
    fn list(&self, cx: &mut Context<Nori>) -> Div {
        let mut result = column();
        for &r in self.rows {
            let mut entry = self
                .entry(r, cx)
                .min_h(px(36.))
                .border_b_1()
                .border_color(border());
            for &(c, _) in self.cols.iter().filter(|p| p.0 != 0).take(3) {
                let text = &self.t.rows[r][c].text;
                if !text.is_empty() {
                    entry = entry.child(
                        div()
                            .max_w(relative(0.22))
                            .truncate()
                            .text_color(rgb(LABEL))
                            .child(text.clone()),
                    );
                }
            }
            result = result.child(entry);
        }
        result
    }
    fn metric(&self, rows: &[usize]) -> Option<f64> {
        let Some(v) = self.view else {
            return Some(rows.len() as f64);
        };
        if v.operation == "count" {
            return Some(rows.len() as f64);
        }
        let c = v.measure.filter(|c| *c < self.t.widths.len())?;
        aggregate(
            &v.operation,
            rows.iter().map(|&r| self.t.rows[r][c].text.as_str()),
        )
    }
    fn places(&self, cx: &mut Context<Nori>) -> Div {
        let Some(c) = self
            .view
            .and_then(|v| v.map_by)
            .filter(|&c| c < self.t.widths.len())
            .or_else(|| {
                (0..self.t.widths.len()).find(|&c| {
                    self.index.map_or_else(
                        || self.t.rows[0][c].text.eq_ignore_ascii_case("place"),
                        |db| db.kind(c) == "place",
                    )
                })
            })
        else {
            return column().child("No place property available.");
        };
        let mut plot = div()
            .relative()
            .h(px(260.))
            .w_full()
            .overflow_hidden()
            .rounded(px(10.))
            .bg(rgb(SIDE));
        let mut points = vec![];
        for &r in self.rows {
            let value = &self.t.rows[r][c].text;
            let (label, coord) = value
                .rsplit_once(" · ")
                .unwrap_or((&self.t.rows[r][0].text, value));
            if let Some((lat, lon)) = coord.split_once(',')
                && let (Ok(lat), Ok(lon)) = (lat.trim().parse::<f32>(), lon.trim().parse::<f32>())
                && lat.abs() <= 90.
                && lon.abs() <= 180.
            {
                points.push((r, label, lat, lon));
            }
        }
        if points.is_empty() {
            return column()
                .child("Enter latitude, longitude in the Place column, for example 48.86, 2.35.");
        }
        let bounds = |values: Vec<f32>| {
            let min = values.iter().copied().fold(f32::INFINITY, f32::min);
            let max = values.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            move |v: f32| {
                if max == min {
                    0.5
                } else {
                    0.08 + 0.84 * (v - min) / (max - min)
                }
            }
        };
        let x = bounds(points.iter().map(|p| p.3).collect());
        let y = bounds(points.iter().map(|p| p.2).collect());
        for n in 1..10 {
            plot = plot
                .child(
                    div()
                        .absolute()
                        .left(relative(n as f32 / 10.))
                        .top_0()
                        .h_full()
                        .w(px(1.))
                        .bg(border()),
                )
                .child(
                    div()
                        .absolute()
                        .top(relative(n as f32 / 10.))
                        .left_0()
                        .w_full()
                        .h(px(1.))
                        .bg(border()),
                );
        }
        let mut list = column();
        for (n, (r, label, lat, lon)) in points.iter().enumerate() {
            plot = plot.child(
                div()
                    .absolute()
                    .left(relative(x(*lon)))
                    .top(relative(1. - y(*lat)))
                    .ml(px(-10.))
                    .mt(px(-10.))
                    .child(
                        self.entry(*r, cx)
                            .flex_none()
                            .size(px(21.))
                            .overflow_hidden()
                            .rounded(px(11.))
                            .bg(rgb(BLUE))
                            .px_0()
                            .py_0()
                            .gap_0()
                            .child(
                                div()
                                    .absolute()
                                    .inset_0()
                                    .flex()
                                    .justify_center()
                                    .items_center()
                                    .bg(rgb(BLUE))
                                    .text_size(px(11.))
                                    .text_color(gpui::rgb(0xffffff))
                                    .child((n + 1).to_string()),
                            ),
                    ),
            );
            list = list.child(
                row()
                    .child(div().w(px(32.)).child((n + 1).to_string()))
                    .child(div().flex_1().truncate().child((*label).to_owned()))
                    .child(
                        div()
                            .text_color(rgb(MUTED))
                            .child(format!("{lat:.4}, {lon:.4}")),
                    ),
            );
        }
        column()
            .gap(px(8.))
            .child(if self.index.is_some() {
                "Location overview · North up · Open in Notion for a street map"
            } else {
                "Location overview · North up"
            })
            .child(plot)
            .child(list)
    }
    fn grouped(&self, chart: bool, cx: &mut Context<Nori>) -> Div {
        if chart && self.view.is_some_and(|v| v.chart_type == "number") {
            return column()
                .p(px(14.))
                .text_size(px(32.))
                .line_height(px(40.))
                .child(
                    self.metric(self.rows)
                        .map_or_else(|| "Open in Notion".to_string(), metric_label),
                );
        }
        if chart
            && self
                .view
                .is_some_and(|v| v.group.is_none() || v.operation.is_empty())
        {
            return column().child("Open this chart in Notion to see its configured values.");
        }
        let Some(c) = self.axis(false) else {
            return column()
                .child("No grouping property available")
                .child(self.list(cx));
        };
        let mut groups: Vec<(String, Vec<usize>)> = vec![];
        for &r in self.rows {
            let value = &self.t.rows[r][c].text;
            let values = if self.index.is_some_and(|d| d.kind(c) == "multi_select") {
                value.split(", ").collect()
            } else {
                vec![value.as_str()]
            };
            for label in values {
                let name = if label.is_empty() {
                    "Unassigned"
                } else {
                    label
                };
                if let Some((_, ids)) = groups.iter_mut().find(|(key, _)| key == name) {
                    ids.push(r)
                } else {
                    groups.push((name.to_owned(), vec![r]));
                }
            }
        }
        let mut plot = if chart { column() } else { row().items_start() }
            .gap(px(12.))
            .pt(px(10.));
        let values: Vec<_> = if chart {
            let Some(values) = groups
                .iter()
                .map(|(_, rows)| self.metric(rows))
                .collect::<Option<Vec<_>>>()
            else {
                return column().child("This calculation requires Notion.");
            };
            values
        } else {
            vec![]
        };
        let high = values
            .iter()
            .map(|v| v.abs())
            .fold(0., f64::max)
            .max(f64::EPSILON);
        if chart && let Some(v) = self.view {
            plot = plot.child(
                div()
                    .text_color(rgb(MUTED))
                    .child(v.operation.replace('_', " ")),
            );
        }

        for (j, (label, records)) in groups.into_iter().enumerate() {
            let token = pill(&label, self.index.map_or("default", |d| d.color(c, &label)));
            let count = records.len();
            if chart {
                plot = plot.child(
                    row()
                        .gap(px(10.))
                        .child(div().w(px(132.)).truncate().child(token))
                        .child(
                            div().flex_1().child(
                                div()
                                    .h(px(18.))
                                    .rounded(px(4.))
                                    .w(relative((values[j].abs() / high) as f32))
                                    .bg(rgb(if values[j] < 0. { 0xd75050 } else { BLUE })),
                            ),
                        )
                        .child(div().min_w(px(48.)).child(metric_label(values[j]))),
                );
            } else {
                let mut lane = column()
                    .id(("db-group", j))
                    .w(px(236.))
                    .flex_shrink_0()
                    .gap(px(7.))
                    .child(
                        row()
                            .gap(px(7.))
                            .child(token)
                            .child(div().text_color(rgb(MUTED)).child(count.to_string())),
                    );
                for r in records {
                    lane = lane.child(
                        self.entry(r, cx)
                            .p(px(10.))
                            .border_1()
                            .border_color(border())
                            .bg(rgb(SIDE)),
                    );
                }
                plot = plot.child(lane);
            }
        }
        if chart {
            column()
                .child(format!("Count by {}", self.t.rows[0][c].text))
                .child(plot)
        } else {
            div().child(
                div()
                    .id(("board", self.block))
                    .w_full()
                    .overflow_x_scroll()
                    .restrict_scroll_to_axis()
                    .child(plot),
            )
        }
    }
    fn dated(&self, key: &str, sync: &SyncPanel, timeline: bool, cx: &mut Context<Nori>) -> Div {
        let Some(c) = self.axis(true) else {
            return column()
                .child("No date property available")
                .child(self.list(cx));
        };
        let today = Zoned::now().date();
        let mut dated = vec![];
        let mut pending = vec![];
        for &r in self.rows {
            if let Some((a, b)) = interval(&self.t.rows[r][c].text) {
                let end = if timeline {
                    self.view
                        .and_then(|v| v.end_date)
                        .and_then(|i| self.t.rows[r].get(i))
                        .and_then(|cell| date(&cell.text))
                        .unwrap_or(b)
                        .max(a)
                } else {
                    b
                };
                dated.push((r, a, end));
            } else {
                pending.push(r);
            }
        }
        let anchor = sync
            .months
            .get(key)
            .copied()
            .unwrap_or_else(|| dated.first().map_or(today, |item| item.1));
        let month = anchor.first_of_month();
        let end = month.last_of_month();
        let mut header = row().gap(px(6.)).py(px(7.)).child(
            div()
                .flex_1()
                .font_weight(FontWeight::SEMIBOLD)
                .child(month.strftime("%B %Y").to_string()),
        );
        for (label, at) in [
            ("‹", month.checked_sub(1.month()).ok()),
            ("Today", Some(today)),
            ("›", month.checked_add(1.month()).ok()),
        ] {
            let key = key.to_owned();
            if let Some(at) = at {
                header = header.child(action(label, label).on_click(cx.listener(
                    move |s, _, _, cx| {
                        cx.stop_propagation();
                        s.sync.months.insert(key.clone(), at);
                        cx.notify();
                    },
                )));
            }
        }
        let mut result = column().child(header);
        if timeline {
            let n = end.day() as f32;
            let mut scale = row().ml(px(180.));
            for day in 1..=end.day() {
                scale = scale.child(
                    div()
                        .w(relative(1. / n))
                        .text_size(px(10.))
                        .text_color(rgb(MUTED))
                        .child(day.to_string()),
                );
            }
            result = result.child(scale);
            for (r, a, b) in dated {
                if a > end || b < month {
                    continue;
                }
                let lo = a.max(month).day();
                let hi = b.min(end).day();
                result = result.child(
                    row()
                        .border_b_1()
                        .border_color(border())
                        .child(self.entry(r, cx).w(px(180.)))
                        .child(
                            div().flex_1().child(
                                div()
                                    .ml(relative((lo - 1) as f32 / n))
                                    .w(relative((hi - lo + 1) as f32 / n))
                                    .h(px(17.))
                                    .rounded(px(4.))
                                    .bg(rgb(BLUE)),
                            ),
                        ),
                );
            }
        } else {
            let mut grid = div().grid().grid_cols(7).gap(px(1.)).bg(border());
            for label in ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"] {
                grid = grid.child(
                    div()
                        .bg(rgb(CANVAS))
                        .text_center()
                        .text_color(rgb(LABEL))
                        .child(label),
                );
            }
            let offset = i64::from(month.weekday().to_sunday_zero_offset());
            for j in 0..42i64 {
                let mut cell = column()
                    .id(("month-day", j as usize))
                    .min_h(px(76.))
                    .min_w_0()
                    .bg(rgb(CANVAS))
                    .p(px(3.))
                    .text_size(px(12.));
                if let Ok(day) = month.checked_add((j - offset).days()) {
                    cell = cell.child(
                        div()
                            .text_right()
                            .pr(px(4.))
                            .text_color(rgb(if day == today {
                                BLUE
                            } else if day.month() == month.month() {
                                TEXT
                            } else {
                                MUTED
                            }))
                            .child(day.day().to_string()),
                    );
                    for &(r, a, b) in &dated {
                        if a <= day && day <= b {
                            cell = cell.child(self.entry(r, cx).bg(rgb(SIDE)).py(px(1.)));
                        }
                    }
                }
                grid = grid.child(cell);
            }
            result = result.child(grid);
        }
        if !pending.is_empty() {
            result = result.child(div().mt(px(12.)).text_color(rgb(MUTED)).child("No date"));
            for r in pending {
                result = result.child(self.entry(r, cx));
            }
        }
        result
    }
    pub fn render(&self, kind: &str, key: &str, sync: &SyncPanel, cx: &mut Context<Nori>) -> Div {
        match kind {
            "map" => self.places(cx),
            "form" | "custom" => column().child("Open this widget in Notion."),
            "board" | "chart" => self.grouped(kind == "chart", cx),
            "calendar" | "timeline" => self.dated(key, sync, kind == "timeline", cx),
            _ => self.list(cx),
        }
    }
}
fn metric_label(value: f64) -> String {
    if value != 0. && value.abs() < 0.005 {
        return format!("{value:.2e}");
    }
    format!("{value:.2}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_owned()
}
fn aggregate<'a>(op: &str, values: impl Iterator<Item = &'a str>) -> Option<f64> {
    let values: Vec<_> = values.collect();
    let total = values.len();
    let filled: Vec<_> = values
        .into_iter()
        .filter(|s| !s.trim().is_empty())
        .collect();
    match op {
        "empty" => return Some((total - filled.len()) as f64),
        "count_values" | "not_empty" => return Some(filled.len() as f64),
        "unique" => {
            return Some(
                filled
                    .iter()
                    .collect::<std::collections::HashSet<_>>()
                    .len() as f64,
            );
        }
        "checked" | "unchecked" => {
            return Some(
                filled
                    .iter()
                    .filter(|s| **s == if op == "checked" { "true" } else { "false" })
                    .count() as f64,
            );
        }
        _ => {}
    }
    let mut values = filled
        .iter()
        .map(|v| v.parse::<f64>().ok().filter(|v| v.is_finite()))
        .collect::<Option<Vec<_>>>()?;
    let n = values.len();
    values.sort_by(f64::total_cmp);
    let result = match op {
        "sum" => values.iter().sum(),
        "average" if n > 0 => values.iter().sum::<f64>() / n as f64,
        "min" => *values.first()?,
        "max" => *values.last()?,
        "range" => values.last()? - values.first()?,
        "median" if n > 0 => (values[(n - 1) / 2] + values[n / 2]) / 2.,
        _ => return None,
    };
    result.is_finite().then_some(result)
}
#[cfg(test)]
mod tests {
    use super::interval;
    #[test]
    fn numeric_metrics_filter_blanks_and_reject_invalid_cells() {
        for (op, expected) in [
            ("median", 4.),
            ("average", 4.),
            ("sum", 8.),
            ("min", -1.),
            ("range", 10.),
        ] {
            assert_eq!(
                super::aggregate(op, ["9", "", "-1"].into_iter()),
                Some(expected)
            );
        }
        assert_eq!(super::aggregate("sum", ["1", "2a"].into_iter()), None);
        assert_eq!(super::aggregate("average", [""].into_iter()), None);
        assert_eq!(
            super::aggregate("checked", ["true", "false"].into_iter()),
            Some(1.)
        );
    }
    #[test]
    fn date_ranges_are_bounded() {
        assert!(interval("2025-02-29").is_none());
        let (a, b) = interval("2024-02-29T09:00:00Z → 2024-03-02").unwrap();
        assert_eq!((a.day(), b.day()), (29, 2));
        let (a, b) = interval("2025-12-01 → 2024-12-01").unwrap();
        assert_eq!(a, b);
    }
}
