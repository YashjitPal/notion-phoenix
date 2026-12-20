use crate::reference::*;
use serde::{Deserialize, Serialize};
use std::{ops::Range, sync::LazyLock};
use syntect::parsing::{ParseState, ScopeStack, SyntaxSet};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Code {
    pub language: String,
    pub wrap: bool,
}
impl Default for Code {
    fn default() -> Self {
        Self {
            language: DEFAULT_LANGUAGE.to_owned(),
            wrap: false,
        }
    }
}
pub type Paint = Vec<(Range<usize>, u32)>;
static SYNTAX: LazyLock<SyntaxSet> = LazyLock::new(SyntaxSet::load_defaults_newlines);
fn color(stack: &ScopeStack) -> Option<u32> {
    for scope in stack.as_slice().iter().rev() {
        let key = scope.to_string();
        let class = key.split('.').next()?;
        match class {
            "comment" => return Some(SYNTAX_COMMENT),
            "string" => return Some(SYNTAX_STRING),
            "constant" => return Some(SYNTAX_NUMBER),
            "keyword" if key.starts_with("keyword.operator") => return Some(SYNTAX_OPERATOR),
            "keyword" | "storage" => return Some(SYNTAX_KEYWORD),
            "support" if key.starts_with("support.type") => return Some(SYNTAX_STRING),
            _ => {}
        }
    }
    None
}
pub fn highlights(language: &str, text: &str) -> Paint {
    if text.is_empty() || language == "Plain Text" || text.len() > 250_000 {
        return vec![];
    }
    let token = match language {
        "Shell" | "Bash" => "sh",
        "JavaScript" => "js",
        "Markdown" => "md",
        "C#" => "cs",
        "C++" => "cpp",
        other => other,
    };
    let Some(syntax) = SYNTAX.find_syntax_by_token(token) else {
        return vec![];
    };
    let mut state = ParseState::new(syntax);
    let mut stack = ScopeStack::new();
    let mut spans = Vec::new();
    let mut base = 0;
    for line in text.split_inclusive('\n') {
        if line.len() > 12000 {
            return vec![];
        }
        let Ok(ops) = state.parse_line(line, &SYNTAX) else {
            return vec![];
        };
        let mut prev = 0;
        for (at, op) in ops {
            if at > prev
                && let Some(rgb) = color(&stack)
            {
                spans.push((base + prev..base + at, rgb));
            }
            if stack.apply(&op).is_err() {
                return vec![];
            }
            prev = at;
        }
        if prev < line.len()
            && let Some(rgb) = color(&stack)
        {
            spans.push((base + prev..base + line.len(), rgb))
        }
        base += line.len();
    }
    spans
}
pub fn indentation(text: &str, cursor: usize) -> String {
    let line = text[..cursor].rsplit('\n').next().unwrap_or("");
    let indent = &line[..line.len() - line.trim_start_matches([' ', '\t']).len()];
    format!("\n{indent}")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn syntax_positions_are_utf8_bytes() {
        let input = "fn main(){\n    let text = \"🍐\"; // fruit\n}";
        let spans = highlights("Rust", input);
        for (needle, tint) in [
            ("fn", SYNTAX_KEYWORD),
            ("🍐", SYNTAX_STRING),
            ("fruit", SYNTAX_COMMENT),
        ] {
            assert!(
                spans
                    .iter()
                    .any(|(r, c)| *c == tint && input[r.clone()].contains(needle)),
                "{needle} {spans:?}"
            );
        }
        assert!(highlights("Plain Text", input).is_empty());
        assert_eq!(indentation(input, input.find("text").unwrap()), "\n    ");
    }
}
