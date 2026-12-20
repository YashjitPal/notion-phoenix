//! Per-block choices and the running counters used by list renderers.
use crate::{Block, Kind, reference::*};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
pub enum BlockStyle {
    #[default]
    Default,
    Large,
    ToggleHeading(bool),
    Disc,
    Circle,
    Square,
    Numbers,
    Letters,
    Roman,
}
impl BlockStyle {
    pub fn is_default(&self) -> bool {
        *self == Self::Default
    }
    pub fn choices(kind: Kind) -> (&'static [&'static str], &'static [Self]) {
        use BlockStyle::*;
        match kind {
            Kind::Quote => (QUOTE_SIZES, &[Default, Large]),
            Kind::Bullet => (BULLET_FORMATS, &[Default, Disc, Circle, Square]),
            Kind::Numbered => (NUMBER_FORMATS, &[Default, Numbers, Letters, Roman]),
            _ => (&[], &[]),
        }
    }
}

fn letters(mut n: u32) -> String {
    n = n.max(1);
    let mut out = Vec::new();
    while n > 0 {
        n -= 1;
        out.push(char::from(b'a' + (n % 26) as u8));
        n /= 26;
    }
    out.into_iter().rev().collect()
}

fn roman(mut n: u32) -> String {
    if n == 0 {
        return "0".into();
    }
    let mut out = String::new();
    for &(digits, value) in ROMAN_VALUES {
        for _ in 0..n / value {
            out.push_str(digits);
        }
        n %= value;
    }
    out
}

#[derive(Clone, Copy, Default)]
struct Run {
    kind: Kind,
    rank: usize,
    style: BlockStyle,
    number: u32,
}

#[derive(Default)]
pub struct Lists {
    stack: Vec<Run>,
    roman_widths: Vec<f32>,
}
pub struct Marker {
    pub text: String,
    pub width: f32,
    pub left: bool,
}

impl Lists {
    // Roman markers reserve enough space for earlier numerals in the sequence.
    fn roman_width(&mut self, n: u32) -> f32 {
        // A pasted start index can be arbitrarily high. Let layout size outliers.
        if n > 4096 {
            return 0.;
        }
        while self.roman_widths.len() < n as usize {
            let mut width = self.roman_widths.last().copied().unwrap_or(NUMBER_WIDTH);
            let digits = roman(self.roman_widths.len() as u32 + 1);
            let needed = digits
                .chars()
                .map(|c| {
                    ROMAN_WIDTHS
                        .iter()
                        .find(|(s, _)| s.starts_with(c))
                        .map_or(0., |pair| pair.1)
                })
                .sum::<f32>()
                + ROMAN_PERIOD;
            if needed > width {
                width = needed + ROMAN_GAP;
            }
            self.roman_widths.push(width);
        }
        self.roman_widths
            .get(n.saturating_sub(1) as usize)
            .copied()
            .unwrap_or(NUMBER_WIDTH)
    }
    pub fn advance(&mut self, b: &Block) -> Option<Marker> {
        use BlockStyle::*;
        let depth = b.level as usize;
        let entering = self.stack.len() <= depth;
        self.stack.resize(depth + 1, Run::default());
        let parent = depth.checked_sub(1).map(|d| self.stack[d]);
        let run = &mut self.stack[depth];
        if !matches!(b.kind, Kind::Bullet | Kind::Numbered) {
            *run = Run::default();
            return None;
        }
        if entering || run.kind != b.kind {
            let owner = parent.filter(|p| p.kind == b.kind);
            *run = Run {
                kind: b.kind,
                rank: if b.kind == Kind::Bullet {
                    depth
                } else if entering {
                    owner.map_or(0, |p| p.rank + 1)
                } else {
                    0
                },
                style: if entering && b.kind == Kind::Numbered {
                    owner.map_or(Default, |p| p.style)
                } else {
                    Default
                },
                number: 0,
            };
        }
        if !b.style.is_default() {
            run.style = b.style;
        }
        if b.kind == Kind::Bullet {
            let index = match run.style {
                Disc => 0,
                Circle => 1,
                Square => 2,
                _ => run.rank % 3,
            };
            return Some(Marker {
                text: BULLET_MARKERS[index].into(),
                width: LIST_COLUMN,
                left: false,
            });
        }
        run.number = b
            .start_index
            .unwrap_or_else(|| run.number.saturating_add(1));
        let n = run.number;
        let format = match run.style {
            Numbers | Letters | Roman => run.style,
            _ => [Numbers, Letters, Roman][run.rank % 3],
        };
        let digits = match format {
            Letters => letters(n),
            Roman => roman(n),
            _ => n.to_string(),
        };
        let width = if format == Roman {
            self.roman_width(n)
        } else {
            match digits.len() {
                1 | 2 => NUMBER_WIDTH,
                3 => NUMBER_WIDTH_3,
                4 => NUMBER_WIDTH_4,
                _ => 0.,
            }
        };
        Some(Marker {
            text: format!("{digits}."),
            width,
            left: format == Roman,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use BlockStyle::*;
    #[test]
    fn nested_counters_and_explicit_styles() {
        let mut lists = Lists::default();
        for (level, style, start_index, expected) in [
            (0, Default, None, "1."),
            (1, Default, None, "a."),
            (2, Default, None, "i."),
            (0, Default, None, "2."),
            (0, Letters, Some(26), "z."),
            (0, Default, None, "aa."),
            (1, Default, None, "a."),
            (0, Roman, Some(49), "xlix."),
            (0, Default, None, "l."),
        ] {
            let b = Block {
                kind: Kind::Numbered,
                level,
                start_index,
                style,
                ..Block::default()
            };
            assert_eq!(lists.advance(&b).unwrap().text, expected);
        }
        assert!(lists.advance(&Block::default()).is_none());
        let b = Block {
            kind: Kind::Numbered,
            start_index: Some(100),
            ..Block::default()
        };
        let m = lists.advance(&b).unwrap();
        assert_eq!((m.text.as_str(), m.width), ("100.", 32.));
        assert_eq!(roman(944), "cmxliv");
        assert_eq!(lists.roman_width(13), NUMBER_WIDTH);
        assert!((lists.roman_width(14) - 38.52).abs() < 0.01);
    }
    #[test]
    fn bullets_and_style_reset() {
        let mut lists = Lists::default();
        for (level, style, text) in [
            (0, Default, "•"),
            (1, Default, "◦"),
            (2, Default, "▪"),
            (0, Square, "▪"),
            (0, Default, "▪"),
        ] {
            assert_eq!(
                lists
                    .advance(&Block {
                        kind: Kind::Bullet,
                        level,
                        style,
                        ..Block::default()
                    })
                    .unwrap()
                    .text,
                text
            );
        }
        lists.advance(&Block::default());
        assert_eq!(
            lists
                .advance(&Block {
                    kind: Kind::Bullet,
                    ..Block::default()
                })
                .unwrap()
                .text,
            "•"
        );
    }
}
