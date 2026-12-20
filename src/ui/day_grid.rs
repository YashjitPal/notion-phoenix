//! Shared six-week calendar used by search and date mentions.
use super::*;
use jiff::{ToSpan, Zoned, civil::Date};
pub(super) struct Month<'a> {
    pub month: Date,
    pub start: Option<Date>,
    pub end: Option<Date>,
    pub calendar: &'a ScrollHandle,
    pub editing: bool,
    pub timed: bool,
    pub choosing: bool,
}
impl Month<'_> {
    pub fn render(self, cx: &mut Context<Nori>) -> Stateful<Div> {
        let Self {
            month,
            start,
            end,
            calendar,
            editing,
            timed,
            choosing,
        } = self;
        let today = Zoned::now().date();
        let mut nav = row().h(px(DAY_SIZE)).child(
            div()
                .flex_1()
                .font_weight(FontWeight::MEDIUM)
                .child(month.strftime("%B %Y").to_string()),
        );
        if editing {
            let label = if timed { WHEN_NOW } else { WHEN_TODAY };
            nav = nav.child(
                button("today")
                    .min_w(px(WHEN_TODAY_MIN))
                    .max_w(px(WHEN_TODAY_MAX))
                    .h(px(WHEN_TODAY_H))
                    .px(px(WHEN_TODAY_X))
                    .text_size(px(CAPTION_FONT))
                    .child(label)
                    .on_click(cx.listener(|s, _, w, cx| s.date_now(w, cx))),
            );
        }
        for (name, dir) in [("left", -1), ("right", 1)] {
            nav = nav.child(
                button(name)
                    .size(px(DAY_NAV))
                    .px(px(DAY_NAV_PAD))
                    .justify_center()
                    .child(icon(name, DAY_NAV - 2. * DAY_NAV_PAD))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        cx.stop_propagation();
                        if editing {
                            s.date_month(dir, cx);
                            return;
                        }
                        if let Ok(month) = s.search.month().checked_add(dir.months()) {
                            s.search.month = Some(month);
                            s.search.hover = None;
                            cx.notify()
                        }
                    })),
            );
        }
        let mut grid = column()
            .id("calendar")
            .track_scroll(calendar)
            .flex_shrink_0()
            .px(px(DAY_PAD))
            .pt(px(if editing { 0. } else { DAY_TOP }))
            .pb(px(if editing { 0. } else { DAY_PAD }))
            .child(nav);
        let mut week = row()
            .h(px(DAY_SIZE))
            .text_size(px(CAPTION_FONT))
            .text_color(rgb(0x8b9898));
        for day in ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"] {
            week = week.child(row().w(px(DAY_SIZE)).justify_center().child(day));
        }
        grid = grid.child(week);
        let first = month
            .checked_sub(i64::from(month.weekday().to_sunday_zero_offset()).days())
            .unwrap_or(month);
        for r in 0..6 {
            let mut week = row().h(px(DAY_SIZE));
            for c in 0..7 {
                let index = r * 7 + c;
                let Ok(date) = first.checked_add((index as i64).days()) else {
                    continue;
                };
                let invalid = !editing && choosing && start.is_some_and(|t| date < t);
                let active = start == Some(date) || end == Some(date);
                let between = start.is_some_and(|d| date > d) && end.is_some_and(|d| date < d);
                week = week.child(
                    row()
                        .id(("date", index as usize))
                        .size(px(DAY_SIZE))
                        .justify_center()
                        .rounded(px(DAY_RADIUS))
                        .text_size(px(PILL_FONT))
                        .text_color(rgb(if date.month() == month.month() && !invalid {
                            TEXT
                        } else {
                            MUTED
                        }))
                        .when(active, |e| e.bg(rgb(BLUE)).text_color(rgb(0xffffff)))
                        .when(between, |e| e.bg(rgba(0x2383e236)))
                        .when(!invalid, |e| {
                            e.cursor_pointer()
                                .hover(|h| {
                                    h.bg(rgba(0x2383e226)).border_2().border_color(rgb(BLUE))
                                })
                                .on_hover(cx.listener(move |s, over: &bool, _, cx| {
                                    if !editing && s.search.start.is_some() {
                                        s.search.hover = over.then_some(date);
                                        cx.notify()
                                    }
                                }))
                                .on_click(cx.listener(move |s, _, w, cx| {
                                    cx.stop_propagation();
                                    if editing {
                                        s.date_day(date, w, cx);
                                        return;
                                    }
                                    s.search.date(date);
                                    if s.search.start.is_none() {
                                        s.filter_changed(cx)
                                    } else {
                                        cx.notify()
                                    }
                                }))
                        })
                        .child(
                            row()
                                .justify_center()
                                .size(px(TODAY_SIZE))
                                .rounded_full()
                                .when(today == date && !active, |e| {
                                    e.bg(rgb(0xd85450)).text_color(rgb(0xffffff))
                                })
                                .child(date.day().to_string()),
                        ),
                );
            }
            grid = grid.child(week);
        }
        grid
    }
}
