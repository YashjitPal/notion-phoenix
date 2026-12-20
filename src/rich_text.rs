//! Inline styles use UTF-8 byte boundaries, like GPUI. Runs are sorted,
//! disjoint and coalesced. Gaps have the inherited block style.
use crate::reference::*;
use crate::theme::rgb;
use gpui::{
    FontStyle, FontWeight, HighlightStyle, Hsla, SharedString, StrikethroughStyle, StyledText,
    UnderlineStyle, px, rgba,
};
use serde::{Deserialize, Serialize};
use std::ops::Range;

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct Inline {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub threads: Vec<u64>,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub code: bool,
    pub color: Option<usize>,
    pub background: Option<usize>,
    pub link: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub equation: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mention: Option<Box<crate::mention::Mention>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggestion: Option<(u64, bool)>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Format {
    Bold,
    Italic,
    Underline,
    Strike,
    Code,
    Foreground(Option<usize>),
    Background(Option<usize>),
    Clear,
}

impl Inline {
    pub fn for_typing(mut self) -> Self {
        self.equation = None;
        self.mention = None;
        if let Some((id, _)) = self.suggestion.take() {
            self.threads.retain(|x| *x != id);
        }
        self
    }
    pub fn enabled(&self, f: Format) -> bool {
        match f {
            Format::Bold => self.bold,
            Format::Italic => self.italic,
            Format::Underline => self.underline,
            Format::Strike => self.strike,
            Format::Code => self.code,
            Format::Foreground(t) => self.color == t,
            Format::Background(t) => self.background == t,
            Format::Clear => false,
        }
    }
    pub fn set(&mut self, f: Format, on: bool) {
        match f {
            Format::Bold => self.bold = on,
            Format::Italic => self.italic = on,
            Format::Underline => self.underline = on,
            Format::Strike => self.strike = on,
            Format::Code => self.code = on,
            Format::Foreground(t) => self.color = t,
            Format::Background(t) => self.background = t,
            Format::Clear => {
                *self = Self {
                    threads: std::mem::take(&mut self.threads),
                    equation: self.equation.take(),
                    mention: self.mention.take(),
                    suggestion: self.suggestion,
                    ..Self::default()
                }
            }
        }
    }
    fn highlight(&self) -> HighlightStyle {
        let mut h = HighlightStyle::default();
        if self.bold {
            h.font_weight = Some(FontWeight(BOLD_WEIGHT))
        }
        if self.italic {
            h.font_style = Some(FontStyle::Italic)
        }
        if self.underline || self.link.is_some() {
            h.underline = Some(UnderlineStyle {
                thickness: px(1.),
                ..Default::default()
            })
        }
        if self.strike {
            h.strikethrough = Some(StrikethroughStyle {
                thickness: px(1.),
                ..Default::default()
            })
        }
        if self.link.is_some() {
            h.color = Some(rgb(LABEL).into())
        }
        if self.code {
            h.color = Some(rgb(0xeb5757).into());
            h.background_color = Some(rgb(0x302f2e).into())
        }
        if let Some(&(_, color, _)) = self.color.and_then(|i| TINTS.get(i)) {
            h.color = Some(rgb(color).into())
        }
        if let Some(&(_, _, bg)) = self.background.and_then(|i| TINTS.get(i)) {
            h.background_color = Some(rgb(bg).into())
        }
        if self.equation.is_some() || self.mention.is_some() {
            // GPUI blends highlight colors over the inherited text color. A
            // transparent overlay leaves the U+FFFC fallback glyph visible.
            // Fade only the glyph, retaining its advance and selection fill.
            h.fade_out = Some(1.);
        }
        h
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Run {
    range: Range<usize>,
    style: Inline,
}

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Marks(Vec<Run>);

pub struct Decorations<'a> {
    pub tokens: &'a [(Range<usize>, u32)],
    pub link: Option<(&'a str, Hsla)>,
    pub threads: &'a crate::discussion::Highlights,
}

impl Marks {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn valid_for(&self, text: &str) -> bool {
        let mut previous = 0;
        self.0.iter().all(|r| {
            let valid = previous <= r.range.start
                && !r.range.is_empty()
                && text.is_char_boundary(r.range.start)
                && text.is_char_boundary(r.range.end)
                && (r.style.equation.is_none() || r.style.mention.is_none())
                && ((r.style.equation.is_none() && r.style.mention.is_none())
                    || &text[r.range.clone()] == "\u{fffc}");
            previous = r.range.end;
            valid
        })
    }
    fn push(&mut self, range: Range<usize>, style: Inline) {
        if range.is_empty() || style == Inline::default() {
            return;
        }
        if let Some(last) = self.0.last_mut()
            && last.range.end == range.start
            && style.equation.is_none()
            && style.mention.is_none()
            && last.style == style
        {
            last.range.end = range.end;
        } else {
            self.0.push(Run { range, style })
        }
    }
    pub fn slice(&self, range: Range<usize>) -> Self {
        let mut out = Self::default();
        for r in &self.0 {
            let lo = r.range.start.max(range.start);
            let hi = r.range.end.min(range.end);
            if lo < hi {
                out.push(lo - range.start..hi - range.start, r.style.clone())
            }
        }
        out
    }
    pub fn append(&mut self, offset: usize, other: Self) {
        for Run { range, style } in other.0 {
            self.push(offset + range.start..offset + range.end, style)
        }
    }
    pub fn mentions(&self) -> impl Iterator<Item = (usize, &crate::mention::Mention)> {
        self.0
            .iter()
            .filter_map(|run| Some((run.range.start, run.style.mention.as_deref()?)))
    }
    pub fn equations(&self) -> impl Iterator<Item = (usize, &str)> {
        self.0
            .iter()
            .filter_map(|r| Some((r.range.start, r.style.equation.as_deref()?)))
    }
    pub fn style_at(&self, i: usize) -> Inline {
        let index = self.0.partition_point(|run| run.range.end <= i);
        self.0
            .get(index)
            .filter(|r| r.range.contains(&i))
            .map(|r| r.style.clone())
            .unwrap_or_default()
    }
    pub fn threads(&self) -> impl Iterator<Item = u64> + '_ {
        self.0
            .iter()
            .flat_map(|run| run.style.threads.iter().copied())
    }
    pub fn clear_colors(&mut self) {
        if self
            .0
            .iter()
            .any(|r| r.style.color.is_some() || r.style.background.is_some())
        {
            self.apply(0..self.0.last().unwrap().range.end, |style| {
                style.color = None;
                style.background = None;
            });
        }
    }
    // Sync never exports local comments. Retain suggestion markers so the
    // encoder will reject unresolved edits instead of publishing both versions.
    pub(crate) fn without_comment_ids(&mut self) {
        if self.threads().next().is_some() {
            self.apply(0..self.0.last().unwrap().range.end, |s| s.threads.clear());
        }
    }
    pub fn without_threads(mut self) -> Self {
        if self.threads().next().is_some() {
            let end = self.0.last().unwrap().range.end;
            self.apply(0..end, |s| {
                s.threads.clear();
                s.suggestion = None;
            });
        }
        self
    }
    pub fn typing_style(&self, position: usize) -> Inline {
        let mut style = self.style_at(position.saturating_sub(1));
        style = style.for_typing();
        let next = self.style_at(position);
        style
            .threads
            .retain(|id| position > 0 && next.threads.contains(id));
        if next.link != style.link {
            style.link = None
        }
        style
    }
    pub fn uniform(len: usize, style: Inline) -> Self {
        let mut out = Self::default();
        out.push(0..len, style);
        out
    }
    pub fn replace(&mut self, range: Range<usize>, len: usize, inserted: Self) {
        let mut out = self.slice(0..range.start);
        out.append(range.start, inserted);
        out.append(range.start + len, self.slice(range.end..usize::MAX));
        *self = out;
    }
    pub(crate) fn visit(&self, range: Range<usize>, mut f: impl FnMut(Range<usize>, Inline)) {
        let mut pos = range.start;
        for r in &self.0 {
            let start = r.range.start.max(range.start);
            let end = r.range.end.min(range.end);
            if start >= end {
                continue;
            }
            if start > pos {
                f(pos..start, Inline::default())
            }
            f(start..end, r.style.clone());
            pos = end;
        }
        if pos < range.end {
            f(pos..range.end, Inline::default())
        }
    }
    pub fn active(&self, range: Range<usize>, format: Format) -> bool {
        if range.is_empty() {
            return self.typing_style(range.start).enabled(format);
        }
        let mut all = true;
        self.visit(range, |_, style| all &= style.enabled(format));
        all
    }
    pub fn apply(&mut self, range: Range<usize>, mut change: impl FnMut(&mut Inline)) {
        let mut replacement = Self::default();
        self.visit(range.clone(), |span, mut style| {
            change(&mut style);
            replacement.push(span.start - range.start..span.end - range.start, style)
        });
        let len = range.len();
        self.replace(range, len, replacement)
    }
    // Called only when typing a closing delimiter in a body field.
    pub fn close_delimiter(&mut self, text: &mut String, cursor: usize) -> Option<usize> {
        let prefix = text.get(..cursor)?;
        for &(token, command) in MARKDOWN_KEYS {
            let Some(before) = prefix.strip_suffix(token) else {
                continue;
            };
            let Some(start) = before.rfind(token) else {
                continue;
            };
            let inner = &before[start + token.len()..];
            if inner.is_empty()
                || inner.trim() != inner
                || inner.contains('\n')
                || before[..start].ends_with(['\\', token.as_bytes()[0] as char])
                || before[..start].ends_with(char::is_alphanumeric)
                || self.style_at(start).code
            {
                continue;
            }
            let f = match command {
                "Bold" => Format::Bold,
                "Italic" => Format::Italic,
                "InlineCode" => Format::Code,
                "Strikethrough" => Format::Strike,
                _ => continue,
            };
            let close = cursor - token.len();
            let end = close - token.len();
            for r in [close..cursor, start..start + token.len()] {
                self.replace(r.clone(), 0, Self::default());
                text.replace_range(r, "");
            }
            self.apply(start..end, |style| style.set(f, true));
            return Some(end);
        }
        None
    }
    pub fn toggle(&mut self, range: Range<usize>, format: Format) {
        let on = !self.active(range.clone(), format);
        self.apply(range, |style| style.set(format, on))
    }
    pub(crate) fn page_links(&self) -> impl Iterator<Item = usize> + '_ {
        self.0.iter().flat_map(|run| {
            let link = run
                .style
                .link
                .as_deref()
                .and_then(|url| url.strip_prefix("nori://local/page/"))
                .and_then(|id| id.parse::<usize>().ok().filter(|n| n.to_string() == id));
            let mention = run.style.mention.as_ref().and_then(|m| match m.target {
                crate::mention::Target::Page(id) => Some(id),
                _ => None,
            });
            link.into_iter().chain(mention)
        })
    }
    pub(crate) fn has_destinations(&self) -> bool {
        use crate::mention::Target;
        self.0.iter().any(|r| {
            r.style.link.is_some()
                || r.style
                    .mention
                    .as_ref()
                    .is_some_and(|m| matches!(m.target, Target::Page(_) | Target::Heading(_)))
        })
    }
    pub fn link_at(&self, offset: usize) -> Option<(Range<usize>, String)> {
        let i = self.0.iter().position(|r| r.range.contains(&offset))?;
        let link = self.0[i].style.link.clone()?;
        let mut range = self.0[i].range.clone();
        for r in self.0[..i].iter().rev() {
            if r.range.end != range.start || r.style.link.as_ref() != Some(&link) {
                break;
            }
            range.start = r.range.start;
        }
        for r in &self.0[i + 1..] {
            if r.range.start != range.end || r.style.link.as_ref() != Some(&link) {
                break;
            }
            range.end = r.range.end;
        }
        Some((range, link))
    }
    pub fn styled(
        &self,
        text: SharedString,
        selection: Option<Range<usize>>,
        marked: Option<Range<usize>>,
        find: &[Range<usize>],
        threads: &crate::discussion::Highlights,
    ) -> StyledText {
        self.styled_tokens(
            text,
            selection,
            marked,
            find,
            Decorations {
                tokens: &[],
                link: None,
                threads,
            },
        )
    }
    pub fn styled_tokens(
        &self,
        text: SharedString,
        selection: Option<Range<usize>>,
        marked: Option<Range<usize>>,
        find: &[Range<usize>],
        decorations: Decorations<'_>,
    ) -> StyledText {
        let Decorations {
            tokens,
            link,
            threads,
        } = decorations;
        let mut token = 0;
        let mut runs = vec![];
        let mut fonts = vec![];
        self.visit(0..text.len(), |span, style| {
            let mut stops = vec![span.start, span.end];
            for r in selection.iter().chain(marked.iter()).chain(find) {
                stops.extend(
                    [r.start, r.end]
                        .into_iter()
                        .filter(|&p| span.start < p && p < span.end),
                );
            }
            for (r, _) in tokens
                .iter()
                .skip(token)
                .take_while(|(r, _)| r.start < span.end)
            {
                stops.extend(
                    [r.start, r.end]
                        .into_iter()
                        .filter(|&i| span.start < i && i < span.end),
                )
            }
            stops.sort_unstable();
            stops.dedup();
            if style.code {
                fonts.push((span, "Consolas".into()))
            }
            for pair in stops.windows(2) {
                let i = pair[0];
                let mut h = style.highlight();
                if let Some((url, color)) = link
                    && style.link.as_deref() == Some(url)
                    && style.color.is_none()
                    && !style.code
                    && style.mention.is_none()
                    && style.equation.is_none()
                {
                    h.color = Some(color);
                }
                while token < tokens.len() && tokens[token].0.end <= i {
                    token += 1;
                }
                if style.color.is_none()
                    && let Some((r, fg)) = tokens.get(token)
                    && r.contains(&i)
                {
                    h.color = Some(rgb(*fg).into());
                }
                if let Some((_, insert)) = style.suggestion {
                    let (_, fg, bg) = TINTS[if insert { 4 } else { 8 }];
                    if style.equation.is_none() && style.mention.is_none() {
                        h.color = Some(rgb(fg).into());
                    }
                    h.background_color = Some(rgb(bg).into());
                    if insert {
                        h.underline = Some(UnderlineStyle {
                            thickness: px(1.),
                            ..Default::default()
                        });
                    } else {
                        h.strikethrough = Some(StrikethroughStyle {
                            thickness: px(1.),
                            ..Default::default()
                        });
                    }
                } else if let Some(index) = threads.tint(&style.threads) {
                    let base = h
                        .background_color
                        .unwrap_or_else(|| Hsla::from(rgb(CANVAS)));
                    h.background_color = Some(base.blend(rgba(THREAD_FILL[index]).into()));
                    h.underline = Some(UnderlineStyle {
                        thickness: px(1.),
                        color: Some(rgba(THREAD_LINE[index]).into()),
                        ..Default::default()
                    });
                }
                if find.iter().any(|r| r.contains(&i)) {
                    h.background_color = Some(rgb(0x66512b).into())
                }
                if marked.as_ref().is_some_and(|r| r.contains(&i)) {
                    h.underline = Some(UnderlineStyle {
                        thickness: px(1.),
                        ..Default::default()
                    })
                }
                if selection.as_ref().is_some_and(|r| r.contains(&i)) {
                    let base = h
                        .background_color
                        .unwrap_or_else(|| Hsla::from(rgb(CANVAS)));
                    h.background_color = Some(base.blend(rgba(SELECTION).into()))
                }
                if h != HighlightStyle::default() || style.code {
                    runs.push((i..pair[1], h))
                }
            }
        });
        StyledText::new(text)
            .with_highlights(runs)
            .with_font_family_overrides(fonts)
    }
    pub fn plain_text<'a>(&self, text: &'a str) -> std::borrow::Cow<'a, str> {
        self.render_text(text, None)
    }
    pub fn render_text<'a>(
        &self,
        text: &'a str,
        space: Option<&crate::Workspace>,
    ) -> std::borrow::Cow<'a, str> {
        if self.equations().next().is_none() && self.mentions().next().is_none() {
            return text.into();
        }
        let mut out = String::new();
        self.visit(0..text.len(), |range, s| {
            if let Some(m) = s.mention {
                if let Some(space) = space {
                    out.push_str(&m.display(space));
                } else {
                    out.push_str(&m.label);
                }
            } else if let Some(formula) = s.equation {
                out.push_str("$$");
                out.push_str(&formula);
                out.push_str("$$");
            } else {
                out.push_str(&text[range]);
            }
        });
        out.into()
    }

    pub fn clipboard(self, text: String) -> gpui::ClipboardItem {
        let clean = self.without_threads();
        match clean.plain_text(&text) {
            std::borrow::Cow::Borrowed(_) => {
                gpui::ClipboardItem::new_string_with_json_metadata(text, clean)
            }
            std::borrow::Cow::Owned(plain) => {
                gpui::ClipboardItem::new_string_with_json_metadata(plain, (text, clean))
            }
        }
    }
    pub fn from_clipboard(text: &str, metadata: &str) -> Option<(String, Self)> {
        if let Ok((raw, marks)) = serde_json::from_str::<(String, Self)>(metadata) {
            return (marks.valid_for(&raw) && marks.plain_text(&raw) == text)
                .then(|| (raw, marks.without_threads()));
        }
        serde_json::from_str::<Self>(metadata)
            .ok()
            .filter(|m| m.valid_for(text))
            .map(|m| (text.to_owned(), m.without_threads()))
    }
    pub fn markdown(&self, text: &str) -> String {
        // Coalesce adjacent identical formatting before writing delimiters.
        if self.threads().next().is_some() {
            return self.clone().without_threads().markdown(text);
        }
        let mut out = String::new();
        self.visit(0..text.len(), |range, s| {
            let chunk = &text[range];
            let mut part = if let Some(m) = &s.mention {
                m.markdown()
            } else if let Some(formula) = &s.equation {
                ["$$", formula, "$$"].concat()
            } else if s.code {
                format!("`{chunk}`")
            } else {
                chunk.to_owned()
            };
            if s.bold {
                part = format!("**{part}**")
            }
            if s.italic {
                part = format!("*{part}*")
            }
            if s.strike {
                part = format!("~~{part}~~")
            }
            if s.underline {
                part = format!("<u>{part}</u>")
            }
            if let Some(url) = s.link {
                part = format!("[{part}]({url})")
            }
            out.push_str(&part)
        });
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn object_glyphs_are_invisible_on_inherited_text_colors() {
        use crate::mention::{Mention, Target};
        let equation = Inline {
            equation: Some("x".into()),
            ..Default::default()
        };
        let mention = Inline {
            mention: Some(Box::new(Mention {
                target: Target::Page(0),
                label: "Page".to_owned(),
            })),
            ..Default::default()
        };
        for object in [equation, mention] {
            let base = gpui::TextStyle {
                color: gpui::rgb(0xf0efed).into(),
                ..Default::default()
            };
            assert_eq!(base.highlight(object.highlight()).color.a, 0.);
        }
    }
    #[test]
    fn adjacent_mentions_survive_formatting_and_clipboard() {
        use crate::mention::{Mention, Target};
        let text = "\u{fffc}\u{fffc}".to_string();
        let mut marks = Marks::default();
        for i in [0, 3] {
            marks.apply(i..i + 3, |s| {
                s.mention = Some(Box::new(Mention {
                    target: Target::Page(42),
                    label: "Draft".into(),
                }))
            });
        }
        marks.toggle(0..6, Format::Bold);
        marks.toggle(0..6, Format::Clear);
        assert!(marks.valid_for(&text));
        assert!(marks.typing_style(3).mention.is_none());
        let item = marks.clipboard(text.clone());
        let plain = item.text().unwrap();
        assert_eq!(plain, "DraftDraft");
        let (raw, restored) = Marks::from_clipboard(&plain, item.metadata().unwrap()).unwrap();
        assert_eq!(raw, text);
        assert_eq!(restored.mentions().count(), 2);
        assert_eq!(
            restored.mentions().next().unwrap().1.markdown(),
            "[Draft](nori://local/page/42)"
        );
    }
    #[test]
    fn equations_on_clipboard_have_a_plain_text_alternative() {
        let text = "α \u{fffc} end".to_string();
        let mut marks = Marks::default();
        marks.apply(3..6, |s| {
            s.equation = Some("x^2".into());
            s.threads.push(1);
        });
        assert!(marks.valid_for(&text));
        assert!(!marks.valid_for("α ABC end"));
        let clipboard = marks.clipboard(text.clone());
        let plain = clipboard.text().unwrap();
        assert_eq!(plain, "α $$x^2$$ end");
        let meta = clipboard.metadata().unwrap();
        let (restored, marks) = Marks::from_clipboard(&plain, meta).unwrap();
        assert_eq!(text, restored);
        assert_eq!(marks.equations().next(), Some((3, "x^2")));
        assert_eq!(marks.threads().next(), None);
        assert!(Marks::from_clipboard("edited text", meta).is_none());
    }
    #[test]
    fn toggling_mixed_styles_coalesces_runs() {
        let mut m = Marks::default();
        m.toggle(0..4, Format::Bold);
        m.toggle(2..6, Format::Italic);
        assert!(m.active(2..4, Format::Italic));
        assert!(!m.active(0..6, Format::Italic));
        m.toggle(0..6, Format::Italic);
        assert_eq!(m.0.len(), 2);
        m.toggle(0..6, Format::Bold);
        assert_eq!(m.0.len(), 1);
        m.toggle(0..6, Format::Clear);
        assert!(m.is_empty())
    }
    #[test]
    fn unicode_insert_delete_and_link_edges() {
        let mut m = Marks::default();
        m.toggle(0..4, Format::Bold);
        m.apply(0..5, |s| s.link = Some("https://example.com".into()));
        assert!(m.valid_for("🦀x"));
        assert!(!m.valid_for("x🦀"));
        assert_eq!(m.link_at(4).unwrap().0, 0..5);
        assert_eq!(m.typing_style(5).link, None);
        m.replace(0..4, 2, Marks::default());
        assert!(m.valid_for("éx"));
        assert_eq!(m.link_at(2).unwrap().0, 2..3);
    }
}

#[cfg(test)]
mod delimiters {
    use super::*;
    #[test]
    fn paired_markers() {
        for (token, f) in [
            ("**", Format::Bold),
            ("*", Format::Italic),
            ("`", Format::Code),
            ("~", Format::Strike),
        ] {
            let mut s = format!("é {token}🦀{token} tail");
            let mut m = Marks::default();
            m.toggle(0..s.len(), Format::Underline);
            let at = s.len() - 5;
            assert_eq!(m.close_delimiter(&mut s, at), Some(7));
            assert_eq!(s, "é 🦀 tail");
            assert!(m.active(3..7, f));
            assert!(m.active(0..s.len(), Format::Underline));
            assert!(m.valid_for(&s));
        }
        for raw in [
            "**bold*",
            "**",
            "a*b*",
            "* space*",
            "*space *",
            "\\*escaped*",
        ] {
            let mut s = raw.to_string();
            assert_eq!(Marks::default().close_delimiter(&mut s, raw.len()), None)
        }
    }
}
