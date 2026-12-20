//! An inline reference occupies one object character. Local identifiers
//! survive title changes. A stored label also travels with clipboard data.
use crate::{Workspace, block::BlockId, reference::*};
use jiff::{
    ToSpan, Zoned,
    civil::{Date, Time},
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mention {
    pub target: Target,
    pub label: String,
}
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Target {
    Page(usize),
    Heading(BlockId),
    Person,
    Date(When),
}
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct When {
    pub date: Date,
    pub time: Option<Time>,
    pub remind: bool,
    #[serde(default)]
    pub options: DateOptions,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DateOptions {
    pub end: Option<Date>,
    pub end_time: Option<Time>,
    pub date_format: usize,
    pub time_format: usize,
    pub alarm: usize,
    #[serde(deserialize_with = "read_zone", serialize_with = "write_zone")]
    pub zone: Option<usize>,
}
fn read_zone<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<usize>, D::Error> {
    let name = Option::<String>::deserialize(d)?;
    Ok(name.and_then(|name| WHEN_ZONES.iter().position(|&s| s == name)))
}
fn write_zone<S: serde::Serializer>(zone: &Option<usize>, s: S) -> Result<S::Ok, S::Error> {
    zone.and_then(|i| WHEN_ZONES.get(i)).serialize(s)
}
impl Default for DateOptions {
    fn default() -> Self {
        Self {
            end: None,
            end_time: None,
            date_format: WHEN_DATES.len() - 1,
            time_format: 1,
            alarm: 1,
            zone: None,
        }
    }
}

impl Mention {
    pub fn display(&self, space: &Workspace) -> String {
        match self.target {
            Target::Page(id) if space.live(id) => space.pages[id].name().to_string(),
            Target::Heading(key) => space
                .locate(key)
                .map(|(id, index)| {
                    let row = &space.pages[id].blocks[index];
                    row.marks.plain_text(&row.text).into_owned()
                })
                .unwrap_or_else(|| self.label.clone()),
            Target::Date(when) => when.label(Zoned::now().date()),
            _ => self.label.clone(),
        }
    }
    pub fn markdown(&self) -> String {
        let label = self.label.replace(']', "\\]");
        match self.target {
            Target::Page(id) => format!("[{label}](nori://local/page/{id})"),
            Target::Heading(key) => format!("[{label}]({})", key.link()),
            _ => self.label.clone(),
        }
    }
}

impl Workspace {
    /// Evaluate a half-open interval so a delayed wakeup also covers missed minutes.
    pub(crate) fn reminders_due(&self, previous: i64, now: i64) -> Vec<String> {
        let mut due = Vec::new();
        for page in self.pages.iter().filter(|page| !page.trashed) {
            let mut collect = |marks: &crate::rich_text::Marks, text: &str| {
                for (_, mention) in marks.mentions() {
                    if let Target::Date(when) = mention.target
                        && when.remind
                        && when
                            .timestamp()
                            .is_some_and(|at| previous < at && at <= now)
                    {
                        due.push(format!(
                            "{} · {}",
                            page.name(),
                            marks.render_text(text, Some(self))
                        ));
                    }
                }
            };
            for block in &page.blocks {
                collect(&block.marks, &block.text);
                if let Some(table) = &block.table {
                    for cell in table.rows.iter().flatten() {
                        collect(&cell.marks, &cell.text);
                    }
                }
            }
        }
        due
    }
}

impl When {
    pub fn date_mode(self) -> usize {
        self.options.date_format.min(WHEN_DATES.len() - 1)
    }
    pub fn time_mode(self) -> usize {
        self.options.time_format.min(WHEN_CLOCKS.len() - 1)
    }
    pub fn display_date(self, date: Date, today: Date) -> String {
        match WHEN_DATES[self.date_mode()].0 {
            "MMM d" => date.strftime("%b %-d").to_string(),
            "MM/DD/YYYY" => date.strftime("%m/%d/%Y").to_string(),
            "DD/MM/YYYY" => date.strftime("%d/%m/%Y").to_string(),
            "YYYY/MM/DD" => date.strftime("%Y/%m/%d").to_string(),
            "relative" if date == today => MENTION_TODAY.into(),
            "relative" if today.tomorrow().ok() == Some(date) => MENTION_TOMORROW.into(),
            "relative" if today.yesterday().ok() == Some(date) => MENTION_YESTERDAY.into(),
            _ => date.strftime("%B %-d, %Y").to_string(),
        }
    }
    pub fn display_time(self, time: Time) -> String {
        time.strftime(if WHEN_CLOCKS[self.time_mode()].0 == "24h" {
            "%H:%M"
        } else {
            "%-I:%M %p"
        })
        .to_string()
    }
    pub fn label(self, today: Date) -> String {
        let format = |date: Date, time: Option<Time>| {
            let mut label = self.display_date(date, today);
            if let Some(time) = time
                && self.time_mode() != 0
            {
                label.push(' ');
                label.push_str(&self.display_time(time));
            }
            label
        };
        let mut title = format!("@{}", format(self.date, self.time));
        if let Some(end) = self.options.end {
            title.push_str(" → ");
            title.push_str(&format(end, self.options.end_time));
        }
        title
    }
    pub fn presets(self) -> &'static [(&'static str, i64, &'static str)] {
        if self.time.is_some() {
            WHEN_TIMED
        } else {
            WHEN_DAYS
        }
    }
    pub fn alarm_index(self) -> usize {
        if self.remind {
            self.options.alarm.min(self.presets().len() - 1)
        } else {
            0
        }
    }
    pub fn alarm_label(self, index: usize) -> String {
        let (unit, _, label) = self.presets()[index];
        if matches!(unit, "day" | "week") {
            let at = self.display_time(clock(WHEN_ALARM).unwrap());
            if label == WHEN_ON {
                return label.replace("{formattedTimeText}", &format!("({at})"));
            }
            return format!("{label} ({at})");
        }
        label.into()
    }
    pub fn zone(self) -> jiff::tz::TimeZone {
        self.options
            .zone
            .and_then(|s| jiff::tz::TimeZone::get(WHEN_ZONES.get(s)?).ok())
            .unwrap_or_else(jiff::tz::TimeZone::system)
    }
    pub fn timestamp(self) -> Option<i64> {
        let (unit, n, _) = self.presets()[self.alarm_index()];
        let (day, time, offset) = match unit {
            "day" | "week" => (
                self.date
                    .checked_sub((if unit == "week" { n * 7 } else { n }).days())
                    .ok()?,
                clock(WHEN_ALARM)?,
                0,
            ),
            "hour" => (self.date, self.time?, n * 3600),
            "minute" => (self.date, self.time?, n * 60),
            _ => return None,
        };
        Some(
            day.to_datetime(time)
                .to_zoned(self.zone())
                .ok()?
                .timestamp()
                .as_second()
                - offset,
        )
    }
}

pub fn clock(value: &str) -> Option<Time> {
    let (time, pm) = if let Some(time) = value.strip_suffix("pm") {
        (time, Some(true))
    } else if let Some(time) = value.strip_suffix("am") {
        (time, Some(false))
    } else {
        (value, None)
    };
    let (hour, minute) = time.split_once(':').unwrap_or((time, "00"));
    let mut hour = hour.parse::<i8>().ok()?;
    if let Some(pm) = pm {
        if !(1..=12).contains(&hour) {
            return None;
        }
        hour = hour % 12 + if pm { 12 } else { 0 };
    }
    Time::new(hour, minute.parse().ok()?, 0, 0).ok()
}

/// Luxon's input formats in desktop order. Prefer month-first for ambiguous
/// numeric dates. A short year must not be consumed by a four-digit parser.
pub(crate) fn parse_date(text: &str) -> Option<Date> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    let text = text.replace(", ", " ");
    let has_year = text
        .split(|c: char| !c.is_ascii_digit())
        .any(|part| part.len() == 4);
    WHEN_INPUT_PATTERNS.iter().find_map(|fmt| {
        if fmt.contains("%Y") != has_year {
            return None;
        }
        Date::strptime(fmt, &text).ok()
    })
}

fn day(input: &str, today: Date) -> Option<Date> {
    match input {
        "today" | WHEN_WORD_TD => Some(today),
        "tomorrow" | WHEN_WORD_TM => today.tomorrow().ok(),
        "yesterday" | WHEN_WORD_YD => today.yesterday().ok(),
        WHEN_WORD_NEXT => today.checked_add(7.days()).ok(),
        WHEN_WORD_LAST => today.checked_sub(7.days()).ok(),
        _ => {
            if input.chars().any(|c| c.is_ascii_digit()) {
                return parse_date(input);
            }
            let (word, weeks) = match input.split_once(' ') {
                Some((WHEN_WORD_NEXT, word) | (word, WHEN_WORD_NEXT)) => (word, 1),
                Some((WHEN_WORD_LAST, word) | (word, WHEN_WORD_LAST)) => (word, -1),
                _ => (input, 0),
            };
            let offset = WHEN_WEEKDAYS
                .iter()
                .position(|label| word.len() >= 3 && label.starts_with(word))?
                as i64
                + 1;
            let days = offset - i64::from(today.weekday().to_monday_one_offset()) + weeks * 7;
            today
                .checked_add((if days == 0 { 7 } else { days }).days())
                .ok()
        }
    }
}

fn endpoint(input: &str, today: Date) -> Option<(Date, Option<Time>)> {
    let input = input.trim();
    if let Some(date) = day(input, today) {
        return Some((date, None));
    }
    if let Some(time) = clock(input) {
        return Some((today, Some(time)));
    }
    let (day_text, time) = input.rsplit_once([' ', ','])?;
    let prefix = day_text
        .trim_end()
        .strip_suffix(WHEN_WORD_AT)
        .filter(|s| s.ends_with(' '))
        .unwrap_or(day_text);
    Some((
        day(prefix.trim_end_matches([' ', ',']), today)?,
        Some(clock(time)?),
    ))
}

fn parse_range(input: &str, today: Date, remind: bool) -> Option<When> {
    for (pos, sep) in input.match_indices(['-', '→', '~']) {
        let left = input[..pos].trim();
        let right = input[pos + sep.len()..].trim();
        let Some((date, mut time)) = endpoint(left, today) else {
            continue;
        };
        let Some((end, mut end_time)) = endpoint(right, date) else {
            continue;
        };
        if let (Some(start), Some(stop)) = (time, end_time) {
            let meridian = |s: &str| s.ends_with("am") || s.ends_with("pm");
            if meridian(left) && !meridian(right) && start > stop && stop.hour() < 12 {
                end_time = stop.checked_add(12.hours()).ok();
            } else if !meridian(left) && meridian(right) && start.hour() + 12 < stop.hour() {
                time = start.checked_add(12.hours()).ok();
            }
        }
        if time.is_some() && end_time.is_none() {
            end_time = Some(Time::midnight());
        }
        if end < date || (date == end && end_time < time) || time.is_some() != end_time.is_some() {
            continue;
        }
        return Some(When {
            date,
            time,
            remind,
            options: DateOptions {
                end: Some(end),
                end_time,
                ..Default::default()
            },
        });
    }
    None
}

pub fn dates(filter: &str, now: &Zoned) -> Vec<(String, When)> {
    let today = now.date();
    let input = filter
        .trim()
        .to_lowercase()
        .replace(" am", "am")
        .replace(" pm", "pm");
    let prefix = input
        .strip_prefix(WHEN_WORD_REMIND)
        .filter(|s| s.is_empty() || s.starts_with([' ', ',']));
    let reminder = prefix.is_some();
    let rest = prefix
        .map(|s| {
            let s = s.trim_start_matches([' ', ',']);
            s.strip_prefix(WHEN_WORD_ME)
                .filter(|tail| tail.is_empty() || tail.starts_with([' ', ',']))
                .unwrap_or(s)
                .trim_start_matches([' ', ','])
        })
        .unwrap_or(&input);
    let mut matches = Vec::new();
    if rest.is_empty() {
        if input.is_empty() {
            matches.push((
                MENTION_TODAY.to_owned(),
                When {
                    date: today,
                    time: None,
                    remind: false,
                    options: Default::default(),
                },
            ));
        }
        if let Ok(date) = today.tomorrow() {
            matches.push((
                MENTION_REMINDER.to_owned(),
                When {
                    date,
                    time: clock(WHEN_ALARM),
                    remind: true,
                    options: Default::default(),
                },
            ));
        }
        return matches;
    }
    if rest == "now" {
        let time = now.time();
        matches.push((
            MENTION_NOW.to_owned(),
            When {
                date: today,
                time: Time::new(time.hour(), time.minute(), 0, 0).ok(),
                remind: reminder,
                options: Default::default(),
            },
        ));
        return matches;
    }
    let parsed = endpoint(rest, today)
        .map(|(date, time)| When {
            date,
            time,
            remind: reminder,
            options: Default::default(),
        })
        .or_else(|| parse_range(rest, today, reminder));
    if let Some(when) = parsed {
        matches.push((when.label(today)[1..].to_string(), when));
    } else {
        for name in [MENTION_TODAY, MENTION_TOMORROW, MENTION_YESTERDAY] {
            let word = name.to_lowercase();
            if word.starts_with(rest)
                && let Some(date) = day(&word, today)
            {
                matches.push((
                    name.to_string(),
                    When {
                        date,
                        time: None,
                        remind: reminder,
                        options: Default::default(),
                    },
                ));
            }
        }
    }
    matches
}

#[derive(Default, Debug, Clone, Copy, PartialEq)]
pub enum Mode {
    #[default]
    All,
    Person,
    Pages,
    Dates,
    Plus,
    Brackets,
}
impl Mode {
    pub fn hint(self) -> &'static str {
        match self {
            Self::All => MENTION_ALL,
            Self::Pages | Self::Brackets => MENTION_PAGE,
            Self::Plus => MENTION_ADD,
            Self::Person => MENTION_PERSON,
            Self::Dates => MENTION_DATE,
        }
    }
    pub fn from_command(name: &str) -> Option<Self> {
        match name {
            INSERT_PERSON => Some(Self::Person),
            INSERT_PAGE => Some(Self::Pages),
            INSERT_DATE => Some(Self::Dates),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn date_filters_resolve_against_local_day() {
        let now = "2026-12-31T23:59:00-08:00[America/Los_Angeles]"
            .parse()
            .unwrap();
        let next = dates("remind tomorrow 12am", &now)[0].1;
        assert_eq!(next.date.to_string(), "2027-01-01");
        assert_eq!(next.time.unwrap().hour(), 0);
        assert!(next.remind);
        assert_eq!(next.label(now.date()), "@Tomorrow 12:00 AM");
        assert_eq!(dates("today 12pm", &now)[0].1.time.unwrap().hour(), 12);
        assert!(dates("2026-02-29", &now).is_empty());
        assert!(dates("today 25:00", &now).is_empty());
        assert_eq!(dates("", &now).len(), 2);
        assert_eq!(
            dates("next tuesday 3pm", &now)[0].1.time.unwrap().hour(),
            15
        );
    }

    #[test]
    fn date_patterns_and_mention_ranges_follow_desktop_order() {
        let now: Zoned = "2026-12-31T13:30:00-08:00[America/Los_Angeles]"
            .parse()
            .unwrap();
        for date in [
            "1/3/2027",
            "Jan 3, 2027",
            "January 3 2027",
            "2027 01 03",
            "03 Jan 27",
            "2027年1月3日",
            "01-03-27",
        ] {
            assert_eq!(
                parse_date(date).map(|d| d.to_string()).as_deref(),
                Some("2027-01-03"),
                "{date}"
            );
        }
        assert_eq!(parse_date("31/12/2026"), Some(now.date()));
        let parse = |q: &str| {
            dates(q, &now)
                .into_iter()
                .next()
                .unwrap_or_else(|| panic!("no result for {q}"))
                .1
        };
        assert_eq!(parse("last Wednesday").date.to_string(), "2026-12-23");
        assert_eq!(parse("next tue").date.to_string(), "2027-01-05");
        assert_eq!(parse("yd").date.to_string(), "2026-12-30");
        let when = parse("remind me, tm at 1 - 4 pm");
        assert!(when.remind);
        assert_eq!(when.date.to_string(), "2027-01-01");
        assert_eq!(when.time.unwrap().hour(), 13);
        assert_eq!(when.options.end_time.unwrap().hour(), 16);
        let range = parse("2027-01-31 → 2027-02-02");
        assert_eq!(range.options.end.unwrap().to_string(), "2027-02-02");
        assert_eq!(parse("td 2pm~3").options.end_time.unwrap().hour(), 15);
        assert_eq!(parse("remind tomorrow").time, None);
        assert!(dates("2027-02-29", &now).is_empty());
    }

    #[test]
    fn reminders_cross_time_zones_once_and_ignore_trash() {
        let now = "2026-12-31T23:59:00-08:00[America/Los_Angeles]"
            .parse()
            .unwrap();
        let mut when = dates("remind tomorrow 9am", &now)[0].1;
        when.options.zone = Some(WHEN_ZONES.iter().position(|&v| v == "Asia/Tokyo").unwrap());
        when.options.alarm = 2;
        let at = "2026-12-31T23:55:00Z"
            .parse::<jiff::Timestamp>()
            .unwrap()
            .as_second();
        assert_eq!(when.timestamp(), Some(at));
        let mut space = Workspace::sample();
        let mut block = crate::Block {
            text: "\u{fffc}".into(),
            ..Default::default()
        };
        block.marks.apply(0..3, |s| {
            s.mention = Some(Box::new(Mention {
                target: Target::Date(when),
                label: "Tomorrow".into(),
            }))
        });
        let mut table = crate::table::Table::default();
        table.rows[0][0].marks = block.marks.clone();
        table.rows[0][0].text = block.text.clone();
        space.pages[0].blocks = vec![
            block,
            crate::Block {
                table: Some(Box::new(table)),
                ..Default::default()
            },
        ]
        .into();
        assert!(space.reminders_due(at - 120, at - 1).is_empty());
        assert_eq!(space.reminders_due(at - 1, at).len(), 2);
        assert!(space.reminders_due(at, at + 60).is_empty());
        space.pages[0].trashed = true;
        assert!(space.reminders_due(at - 1, at + 60).is_empty());
    }
}
