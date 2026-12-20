//! DatePropertyMenu for an existing date annotation. Editing writes back to
//! its rich-text run, so reformatting never inserts another inline object.
use super::*;
use crate::mention::{self, Target, When};
use jiff::{
    ToSpan, Zoned,
    civil::{Date, Time as ClockTime},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Action {
    End,
    Format,
    Time,
    Clock,
    Zone,
    Alarm,
    Clear,
}
use self::Action::*;

pub(crate) struct DateMenu {
    pub value: When,
    field: usize,
    at: usize,
    anchor: Bounds<Pixels>,
    month: Date,
    end: bool,
    inputs: [Entity<TextInput>; 4],
    filter: Entity<TextInput>,
    invalid: Option<usize>,
    pub(crate) panel: ScrollHandle,
    pub(crate) grid: ScrollHandle,
    pub(crate) controls: [ScrollHandle; 7],
    pub(crate) choices: ScrollHandle,
    pub(crate) sub: Option<Action>,
    hovered: usize,
    triggers: [(Tween, Tween); 2],
    layer: PopupLayer<Action>,
}
impl DateMenu {
    pub(crate) fn new(w: &mut Window, cx: &mut Context<Nori>) -> Self {
        let date = Zoned::now().date();
        let inputs = std::array::from_fn(|i| {
            let input = cx.new(|cx| TextInput::menu_input("", cx));
            cx.subscribe_in(&input, w, move |s, _, edit, w, cx| {
                if s.popup != Some(Popup::DateMention) {
                    return;
                }
                match edit {
                    Edit::Change => s.validate_date(i, false, w, cx),
                    Edit::Submit => s.validate_date(i, true, w, cx),
                    _ => {}
                }
            })
            .detach();
            input
        });
        let filter = cx.new(|cx| TextInput::menu_input(WHEN_FIND_ZONE, cx));
        cx.subscribe_in(&filter, w, |s, _, edit, w, cx| {
            if s.popup == Some(Popup::DateMention) && s.date_menu.sub == Some(Zone) {
                match edit {
                    Edit::Change => {
                        s.date_menu.hovered = 0;
                        s.date_menu.choices.scroll_to_item(0);
                        cx.notify();
                    }
                    Edit::Submit => {
                        s.date_menu_key("enter", w, cx);
                    }
                    Edit::Step(dir) => {
                        s.date_menu_key(if *dir < 0 { "up" } else { "down" }, w, cx);
                    }
                    _ => {}
                }
            }
        })
        .detach();
        Self {
            field: 0,
            at: 0,
            anchor: Default::default(),
            month: date.first_of_month(),
            end: false,
            value: When {
                date,
                time: None,
                remind: false,
                options: Default::default(),
            },
            inputs,
            filter,
            invalid: None,
            panel: Default::default(),
            grid: Default::default(),
            choices: Default::default(),
            controls: Default::default(),
            sub: None,
            hovered: 0,
            triggers: Default::default(),
            layer: Default::default(),
        }
    }
    fn reset_inputs(&mut self, w: &mut Window, cx: &mut Context<Nori>) {
        let v = self.value;
        let format = |d: Date| d.strftime("%b %-d, %Y").to_string();
        for (input, value) in self.inputs.iter().zip([
            format(v.date),
            v.time.map(|t| v.display_time(t)).unwrap_or_default(),
            v.options.end.map(format).unwrap_or_default(),
            v.options
                .end_time
                .map(|t| v.display_time(t))
                .unwrap_or_default(),
        ]) {
            input.update(cx, |q, cx| q.set(value, w, cx));
        }
        self.invalid = None;
    }
    fn zone_label(&self) -> String {
        let zone = self.value.zone();
        zone.iana_name().unwrap_or("UTC").replace('_', " ")
    }
    fn options(&self, action: Action, cx: &App) -> Vec<(usize, String)> {
        let v = self.value;
        match action {
            Alarm => (0..v.presets().len())
                .map(|i| (i, v.alarm_label(i)))
                .collect(),
            Format | Clock => {
                let labels = if action == Format {
                    WHEN_DATES
                } else {
                    WHEN_CLOCKS
                };
                labels
                    .iter()
                    .enumerate()
                    .map(|(i, item)| (i, item.1.to_owned()))
                    .collect()
            }
            Zone => {
                let query = self
                    .filter
                    .read(cx)
                    .content
                    .trim()
                    .to_lowercase()
                    .replace(' ', "_");
                WHEN_ZONES
                    .iter()
                    .enumerate()
                    .filter(|(_, zone)| zone.to_lowercase().contains(&query))
                    .map(|(i, zone)| (i, zone.replace('_', " ")))
                    .collect()
            }
            _ => Vec::new(),
        }
    }
    fn selected(&self, action: Action) -> Option<usize> {
        let v = self.value;
        match action {
            Format => Some(v.date_mode()),
            Clock => Some(v.time_mode()),
            Alarm => Some(v.alarm_index()),
            Zone => WHEN_ZONES
                .iter()
                .position(|&s| Some(s) == v.zone().iana_name()),
            _ => None,
        }
    }
    fn normalize(&mut self) {
        let v = &mut self.value;
        if let Some(end) = v.options.end {
            v.options.end = Some(end.max(v.date));
            if v.options.end == Some(v.date) && v.options.end_time < v.time {
                v.options.end_time = v.time;
            }
        }
    }
}

impl Nori {
    pub(crate) fn open_date(
        &mut self,
        value: When,
        field: usize,
        at: usize,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.page().locked {
            return;
        }
        let q = self.format_field(field).read(cx);
        let Some(mut anchor) = q.command_bounds(at) else {
            return;
        };
        if let Some(right) = q.command_bounds(at + 3)
            && right.top() == anchor.top()
        {
            anchor.size.width = right.left() - anchor.left();
        }
        self.editor_state.bar.hide();
        let menu = &mut self.date_menu;
        menu.field = field;
        menu.at = at;
        menu.anchor = anchor;
        menu.value = value;
        menu.month = value.date.first_of_month();
        menu.end = false;
        menu.sub = None;
        menu.panel.set_offset(Point::default());
        menu.triggers = Default::default();
        menu.reset_inputs(w, cx);
        self.popup = Some(Popup::DateMention);
        self.focus.focus(w, cx);
        cx.notify();
    }

    fn save_date(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.date_menu.normalize();
        let menu = &mut self.date_menu;
        menu.reset_inputs(w, cx);
        let (field, at, value) = (menu.field, menu.at, menu.value);
        if self.page().locked || field >= self.fields.len() {
            self.popup = None;
            return;
        }
        let input = self.format_field(field).clone();
        if !matches!(
            input.read(cx).marks.style_at(at).mention.map(|m| m.target),
            Some(Target::Date(_))
        ) {
            self.popup = None;
            return;
        }
        input.update(cx, |q, cx| {
            q.marks.apply(at..at + 3, |style| {
                if let Some(m) = &mut style.mention {
                    m.target = Target::Date(value);
                    m.label = value.label(Zoned::now().date());
                }
            });
            cx.notify();
        });
        self.commit_marks(field, cx);
        self.focus.focus(w, cx);
        cx.notify();
    }

    fn clear_date(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let field = self.date_menu.field;
        let at = self.date_menu.at;
        if self.page().locked || field >= self.fields.len() {
            return;
        }
        let input = self.format_field(field).clone();
        self.popup = None;
        if !matches!(
            input.read(cx).marks.style_at(at).mention.map(|m| m.target),
            Some(Target::Date(_))
        ) {
            return;
        }
        input.update(cx, |q, cx| {
            q.select(at..at + 3, w, cx);
            q.replace_object("", None, w, cx);
            q.select(at..at, w, cx);
        });
        if let Some(cell) = self.tables.rich.filter(|c| c.block + 1 == field) {
            self.sync_cell(cell, false, cx);
        } else {
            let q = input.read(cx);
            let block = &mut self.page_mut().blocks[field - 1];
            block.text = q.content.to_string();
            block.marks = q.marks.clone();
            self.page_mut().mark_edited();
            self.save(cx);
        }
    }

    fn validate_date(&mut self, i: usize, commit: bool, w: &mut Window, cx: &mut Context<Self>) {
        let menu = &mut self.date_menu;
        let text = &menu.inputs[i].read(cx).content;
        let mut value = menu.value;
        let valid = match i {
            0 | 2 => mention::parse_date(text).map(|date| {
                if i == 0 {
                    value.date = date
                } else {
                    value.options.end = Some(date)
                }
            }),
            _ => mention::clock(&text.trim().to_lowercase().replace(' ', "")).map(|time| {
                if i == 1 {
                    value.time = Some(time)
                } else {
                    value.options.end_time = Some(time)
                }
            }),
        }
        .is_some()
            && !value.options.end.is_some_and(|end| {
                end < value.date || (end == value.date && value.options.end_time < value.time)
            });
        menu.invalid = (!valid).then_some(i);
        if commit && valid {
            menu.value = value;
            menu.month = value.date.first_of_month();
            self.save_date(w, cx);
        }
        cx.notify();
    }

    pub(super) fn date_month(&mut self, dir: i64, cx: &mut Context<Self>) {
        if let Ok(month) = self.date_menu.month.checked_add(dir.months()) {
            self.date_menu.month = month;
            cx.notify();
        }
    }
    pub(super) fn date_day(&mut self, date: Date, w: &mut Window, cx: &mut Context<Self>) {
        let menu = &mut self.date_menu;
        menu.sub = None;
        if menu.end && menu.value.options.end.is_some() {
            menu.value.options.end = Some(date);
            if date < menu.value.date {
                menu.value.date = date;
            }
        } else {
            menu.value.date = date;
        }
        menu.month = date.first_of_month();
        self.save_date(w, cx);
    }
    pub(super) fn date_now(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let menu = &mut self.date_menu;
        let now = Zoned::now().with_time_zone(menu.value.zone());
        if menu.value.time.is_some() {
            let time = ClockTime::new(now.hour(), now.minute(), 0, 0).ok();
            if menu.end {
                menu.value.options.end_time = time;
            } else {
                menu.value.time = time;
            }
        }
        self.date_day(now.date(), w, cx);
    }

    fn date_action(&mut self, action: Action, w: &mut Window, cx: &mut Context<Self>) {
        let menu = &mut self.date_menu;
        let v = &mut menu.value;
        match action {
            Clear => return self.clear_date(w, cx),
            End => {
                menu.end = v.options.end.is_none();
                v.options.end = menu.end.then_some(v.date);
                v.options.end_time = if menu.end { v.time } else { None };
            }
            Time => {
                if v.time.is_none() {
                    let now = Zoned::now().with_time_zone(v.zone());
                    v.time = ClockTime::new(now.hour(), now.minute(), 0, 0).ok();
                    if v.options.end.is_some() {
                        v.options.end_time = v.time;
                    }
                } else {
                    v.time = None;
                    v.options.end_time = None;
                    v.options.zone = None;
                }
                v.options.alarm = 1;
            }
            _ => {
                let opening = menu.sub != Some(action);
                menu.sub = opening.then_some(action);
                menu.hovered = menu.selected(action).unwrap_or(0);
                menu.choices = ScrollHandle::new();
                menu.choices.scroll_to_item(menu.hovered);
                if action == Zone && opening {
                    menu.filter.update(cx, |q, cx| {
                        q.set(String::new(), w, cx);
                        q.focus_at(0, w, cx);
                    });
                }
                cx.notify();
                return;
            }
        }
        menu.sub = None;
        self.save_date(w, cx);
    }

    fn choose_date_option(&mut self, i: usize, w: &mut Window, cx: &mut Context<Self>) {
        let v = &mut self.date_menu.value;
        match self.date_menu.sub.take() {
            Some(Format) => v.options.date_format = i,
            Some(Clock) => v.options.time_format = i,
            Some(Zone) => v.options.zone = Some(i),
            Some(Alarm) => {
                v.remind = i != 0;
                v.options.alarm = i;
            }
            _ => return,
        }
        self.save_date(w, cx);
    }
    pub(crate) fn date_menu_key(
        &mut self,
        key: &str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.popup != Some(Popup::DateMention) {
            return false;
        }
        let menu = &mut self.date_menu;
        if key == "escape" {
            if menu.sub.take().is_some() {
                self.focus.focus(w, cx);
            } else {
                self.popup = None;
            }
        } else if let Some(action) = menu.sub {
            let options = menu.options(action, cx);
            let n = options.len();
            if n == 0 {
                return false;
            }
            match key {
                "up" | "down" => {
                    menu.hovered = (menu.hovered + if key == "up" { n - 1 } else { 1 }) % n;
                    menu.choices.scroll_to_item(menu.hovered);
                }
                "enter" => {
                    if let Some(&(i, _)) = options.get(menu.hovered) {
                        self.choose_date_option(i, w, cx)
                    }
                }
                _ => return false,
            }
        } else {
            return false;
        }
        cx.notify();
        true
    }

    pub(super) fn date_popup(
        &mut self,
        frame: MenuFrame,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let menu = &mut self.date_menu;
        let when = menu.value;
        let opts = when.options;
        let origin = menu.anchor;
        let field = |i: usize, cx: &Context<Self>| {
            let active = menu.inputs[i].focus_handle(cx).is_focused(w);
            row()
                .id(("when-value", i))
                .flex_1()
                .min_w_0()
                .rounded(px(WHEN_RADIUS))
                .h(px(WHEN_HEIGHT))
                .px(px(WHEN_X))
                .text_size(px(WHEN_FONT))
                .line_height(px(WHEN_FONT * WHEN_LINE))
                .bg(rgb(HOVER))
                .border_1()
                .border_color(crate::theme::border())
                .when(active, |el| el.border_color(rgb(BLUE)).bg(rgba(0x2383e226)))
                .when(menu.invalid == Some(i), |el| {
                    el.border_color(rgb(0xeb5757)).bg(rgba(0xeb575726))
                })
                .child(menu.inputs[i].clone())
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |s, _, _, cx| {
                        s.date_menu.end = i >= 2;
                        s.date_menu.sub = None;
                        cx.notify();
                    }),
                )
        };
        let form = column()
            .flex_shrink_0()
            .p(px(WHEN_PAD))
            .gap(px(WHEN_PAD))
            .children((0..=usize::from(opts.end.is_some())).map(|i| {
                row()
                    .gap(px(WHEN_PAD))
                    .child(field(2 * i, cx))
                    .when(when.time.is_some(), |el| el.child(field(2 * i + 1, cx)))
            }));
        let grid = day_grid::Month {
            month: menu.month,
            start: Some(when.date),
            end: opts.end,
            calendar: &menu.grid,
            editing: true,
            timed: when.time.is_some(),
            choosing: false,
        }
        .render(cx);
        let rule = || {
            div()
                .flex_shrink_0()
                .my(px(MENU_PAD))
                .h(px(1.))
                .bg(crate::theme::border())
        };
        let mut panel = frame
            .panel()
            .id("date-mention")
            .track_scroll(&menu.panel)
            .w(px(7. * DAY_SIZE + 2. * (DAY_PAD + MENU_PAD)))
            .max_h(w.viewport_size().height - px(2. * MENU_PAD))
            .overflow_y_scroll()
            .occlude()
            .child(form)
            .child(grid)
            .child(rule());
        for (action, label) in [
            (End, WHEN_END),
            (Format, WHEN_DATE),
            (Time, WHEN_TIME),
            (Clock, WHEN_CLOCK),
            (Zone, WHEN_ZONE),
            (Alarm, WHEN_REMIND),
            (Clear, WHEN_CLEAR),
        ] {
            if when.time.is_none() && matches!(action, Clock | Zone) {
                continue;
            }
            if action == Clear {
                panel = panel.child(rule());
            }
            let option = match action {
                Format => Some(WHEN_DATES[when.date_mode()].1.to_string()),
                Clock => Some(WHEN_CLOCKS[when.time_mode()].1.to_string()),
                Zone => Some(menu.zone_label()),
                Alarm => Some(when.alarm_label(when.alarm_index())),
                _ => None,
            };
            let button = frame
                .item(("date-control", action as usize))
                .track_scroll(&menu.controls[action as usize])
                .when(menu.sub == Some(action), |el| el.bg(rgb(HOVER)))
                .child(label)
                .child(div().flex_1())
                .when(action == End, |el| {
                    el.child(actions::toggle(
                        opts.end.is_some(),
                        &mut menu.triggers[0],
                        w,
                        cx,
                    ))
                })
                .when(action == Time, |el| {
                    el.child(actions::toggle(
                        when.time.is_some(),
                        &mut menu.triggers[1],
                        w,
                        cx,
                    ))
                })
                .when_some(option, |el, label| {
                    el.child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_color(rgb(LABEL))
                            .child(label),
                    )
                })
                .on_click(cx.listener(move |s, _, w, cx| s.date_action(action, w, cx)));
            panel = panel.child(button);
        }
        panel = panel.child(rule()).child(
            frame
                .item("learn-reminders")
                .text_color(rgb(LABEL))
                .child(WHEN_HELP)
                .on_click(|_, _, cx| cx.open_url(WHEN_GUIDE)),
        );
        let mut overlay = div()
            .id("date-layer")
            .absolute()
            .inset_0()
            .child(
                div()
                    .id("dismiss-when")
                    .absolute()
                    .inset_0()
                    .occlude()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|s, _, _, cx| {
                            if s.date_menu.sub.take().is_none() {
                                s.popup = None;
                            }
                            cx.notify();
                        }),
                    ),
            )
            .child(
                anchored()
                    .attach(origin, Anchor::BottomCenter)
                    .anchor(Anchor::TopCenter)
                    .snap_to_window_with_margin(px(MENU_PAD))
                    .child(self.popup_layers[0].wrap(
                        panel,
                        Origin::Vertical(origin.center().y),
                        frame,
                    )),
            );
        if let Some(action) = menu.sub {
            let bounds = menu.controls[action as usize].bounds();
            let sub = menu.layer.frame(action, w, cx);
            let mut list = column()
                .id("date-choices")
                .track_scroll(&menu.choices)
                .min_h_0()
                .overflow_y_scroll();
            for (index, (i, label)) in menu.options(action, cx).into_iter().enumerate() {
                list = list.child(
                    sub.item(("preset", i))
                        .when(menu.hovered == index, |el| el.bg(rgb(HOVER)))
                        .child(div().flex_1().truncate().child(label))
                        .when(menu.selected(action) == Some(i), |el| {
                            el.child(icon("check", ICON_SM))
                        })
                        .on_mouse_move(cx.listener(move |s, _, _, cx| {
                            if s.date_menu.hovered != index {
                                s.date_menu.hovered = index;
                                cx.notify()
                            }
                        }))
                        .on_click(cx.listener(move |s, _, w, cx| s.choose_date_option(i, w, cx))),
                );
            }
            let max_height = w.viewport_size().height - px(2. * MENU_PAD);
            let choices = sub
                .panel()
                .id("date-options")
                .occlude()
                .w(px(if action == Zone {
                    WHEN_ZONE_W
                } else {
                    WHEN_PRESET_W
                }))
                .max_h(if action == Zone {
                    max_height.min(px(WHEN_ZONE_MAX))
                } else {
                    max_height
                })
                .when(action == Zone, |el| {
                    el.child(div().p(px(MENU_INSET)).child(menu.filter.clone()))
                })
                .child(list);
            overlay = overlay.child(
                anchored()
                    .attach(bounds, Anchor::TopRight)
                    .anchor(Anchor::TopLeft)
                    .snap_to_window_with_margin(px(MENU_PAD))
                    .child(
                        menu.layer
                            .wrap(choices, Origin::Beside(bounds.center()), sub),
                    ),
            );
        } else if let Some(exit) = menu.layer.finish(w, cx) {
            overlay = overlay.child(exit);
        }
        overlay
    }
}
