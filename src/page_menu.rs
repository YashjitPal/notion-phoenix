//! Command filtering for desktop pages. The extractor reads the source registry,
//! section order, labels, score weights and the two levels of nested actions.
use crate::reference::*;
use icu_normalizer::DecomposingNormalizer;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Command {
    Link,
    Contents,
    Duplicate,
    Move,
    History,
    Updates,
    Layout,
    Notify,
    Offline,
    Lock,
    Trash,
    More,
    Present,
    Undo,
    Import,
    Export,
    DefaultFont,
    Serif,
    Mono,
    Small,
    Wide,
    ContentsList,
    Discussions,
    Inline,
    Default,
    Minimal,
}
use Command::*;

pub type Spec = (
    Command,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
);

impl Command {
    pub fn spec(self) -> &'static Spec {
        PAGE_ACTIONS
            .iter()
            .find(|c| c.0 == self)
            .expect("registered command")
    }
    pub fn font(self) -> Option<usize> {
        [DefaultFont, Serif, Mono].iter().position(|k| *k == self)
    }
    pub fn nested(self) -> bool {
        matches!(self, Layout | More | Inline)
    }
    pub fn allowed(self, locked: bool) -> bool {
        !(locked
            && matches!(
                self,
                Layout
                    | Small
                    | Wide
                    | ContentsList
                    | Discussions
                    | Inline
                    | Minimal
                    | Default
                    | DefaultFont
                    | Serif
                    | Mono
                    | Undo
            ))
    }
    pub fn disabled(self, locked: bool) -> Option<&'static str> {
        if !self.allowed(locked) {
            Some(ACTION_LOCKED)
        } else if matches!(self, Notify | Updates) {
            Some(ACTION_UNAVAILABLE)
        } else {
            None
        }
    }
    fn category(self) -> (&'static str, String) {
        let path = |a: Command| a.spec().2;
        match self.spec().1 {
            "fonts" => (ACTION_FONTS, format!("{} {}", path(Layout), ACTION_FONTS)),
            "toggles" => (
                ACTION_APPEARANCE,
                format!("{} {}", path(Layout), ACTION_APPEARANCE),
            ),
            "inline" => (path(Inline), format!("{} {}", path(Layout), path(Inline))),
            "more" => (path(More), path(More).into()),
            _ => ("", String::new()),
        }
    }
}

// The underlying matcher rewards consecutive characters with the recurrence
// 1, 3, 7, 15... The outer scorer retries each possible start position.
fn subsequence(needle: &str, text: &str) -> Option<i64> {
    let mut chars = needle.chars().peekable();
    let mut score = 0i64;
    let mut run = 0i64;
    for c in text.chars() {
        if Some(&c) == chars.peek() {
            chars.next();
            run = run.saturating_mul(2).saturating_add(1);
            score = score.saturating_add(run);
            if chars.peek().is_none() {
                return Some(score);
            }
        } else {
            run = 0
        }
    }
    None
}
pub(crate) fn score(query: &str, text: &str) -> Option<i64> {
    let normalizer = DecomposingNormalizer::new_nfkd();
    let q = normalizer.normalize(query);
    let name = normalizer.normalize(text);
    let (query, text) = (q.as_ref(), name.as_ref());
    let first = query.chars().next()?;
    let matched = subsequence(query, text)?;
    if text == query {
        return Some(MATCH_EXACT);
    }
    if let Some(pos) = text.find(query) {
        return Some(if pos == 0 {
            MATCH_PREFIX
        } else if text[..pos].ends_with(' ') {
            MATCH_WORD
        } else {
            MATCH_PART
        });
    }
    if !text.is_ascii() {
        let fold = |s: &str| {
            s.chars()
                .filter(|c| !('\u{0300}'..='\u{036f}').contains(c))
                .collect::<String>()
        };
        if fold(text).contains(&fold(query)) {
            return Some(MATCH_SIMPLE);
        }
    }
    if let Some((prefix, last)) = query.split_once(' ') {
        let pos = text.find(prefix)? + prefix.len();
        let gap = text[pos..].find(&format!(" {last}"))?;
        return Some(MATCH_SEQUENCE - gap as i64);
    }
    Some(
        text.match_indices(first)
            .skip(1)
            .filter_map(|(i, _)| subsequence(query, &text[i..]))
            .fold(matched, i64::max),
    )
}

#[derive(Debug, Clone, Copy)]
pub struct Entry {
    pub command: Command,
    pub header: Option<&'static str>,
    pub item: usize,
}

pub fn commands(query: &str, locked: bool) -> Vec<Entry> {
    let input = query.trim();
    let q = input.strip_prefix('/').unwrap_or(input).to_lowercase();
    let mut rows = Vec::new();
    if q.is_empty() {
        for &(cmd, section, ..) in PAGE_ACTIONS {
            if !matches!(section, "fonts" | "toggles" | "more" | "inline") {
                rows.push((section, cmd))
            }
        }
    } else {
        let mut found = Vec::new();
        for &(cmd, _, _, _, _, keyword) in PAGE_ACTIONS {
            if cmd.nested() || !cmd.allowed(locked) {
                continue;
            }
            let (section, path) = cmd.category();
            let text = format!("{keyword} {path} {keyword}").to_lowercase();
            if let Some(rank) = score(&q, &text).filter(|&v| v >= MATCH_MIN) {
                found.push((section, cmd, rank));
            }
        }
        found.sort_by_key(|v| std::cmp::Reverse(v.2));
        for &(group, _, _) in &found {
            if !rows.iter().any(|row| row.0 == group) {
                rows.extend(found.iter().filter(|r| r.0 == group).map(|r| (group, r.1)));
            }
        }
    }
    let mut prev = None;
    let mut item = 0;
    rows.into_iter()
        .map(|(section, command)| {
            let header = if prev == Some(section)
                || prev.is_none() && (q.is_empty() || section.is_empty())
            {
                None
            } else if q.is_empty() {
                Some("")
            } else {
                Some(section)
            };
            prev = Some(section);
            item += 1 + usize::from(header.is_some());
            Entry {
                command,
                header,
                item,
            }
        })
        .collect()
}

pub fn children(cmd: Command, locked: bool) -> Vec<Command> {
    PAGE_ACTIONS
        .iter()
        .filter(|c| match cmd {
            Layout => matches!(c.1, "fonts" | "toggles"),
            Inline => c.1 == "inline",
            More => c.1 == "more",
            _ => false,
        })
        .map(|c| c.0)
        .filter(|c| c.allowed(locked))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn desktop_registry_and_nested_filter() {
        let list = |s, lock| {
            commands(s, lock)
                .into_iter()
                .map(|e| e.command)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            list("", false),
            [
                Link, Contents, Duplicate, Move, History, Updates, Layout, Notify, Offline, Lock,
                Trash, More
            ]
        );
        assert_eq!(list("/full w", false)[0], Wide);
        assert_eq!(list("serif", false), [Serif]);
        assert_eq!(list("inline comments", false), [Default, Minimal]);
        assert!(list("full width", true).is_empty());
        assert_eq!(list("undo", false), [Undo]);
        assert!(list("zzzz", false).is_empty());
        assert!(Layout.disabled(true).is_some());
        assert_eq!(children(More, true), [Present, Import, Export]);
        assert_eq!(commands("", false).last().unwrap().item, 16);
    }
    #[test]
    fn ranking_and_repeatable_group_order() {
        assert_eq!(subsequence("abc", "abc"), Some(11));
        assert_eq!(score("ｆｏｒｍ", "format"), Some(MATCH_PREFIX));
        assert_eq!(score("cafe menu", "café menu"), Some(MATCH_SIMPLE));
        assert_eq!(score("form", "text format"), Some(MATCH_WORD));
        assert_eq!(score("format", "format text"), Some(MATCH_PREFIX));
        assert_eq!(score("fo ma", "font manager"), Some(MATCH_SEQUENCE - 2));
        let results = commands("appearance", false);
        assert_eq!(results[0].header, Some(ACTION_FONTS));
        assert_eq!(results[3].header, Some(ACTION_APPEARANCE));
    }
}
