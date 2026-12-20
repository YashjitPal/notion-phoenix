use super::*;
use std::{fs, io::Write};

fn pipe_cells(line: &str) -> Option<Vec<String>> {
    let line = line.trim().strip_prefix('|')?.strip_suffix('|')?;
    let mut values = vec![];
    let mut cell = String::new();
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '|' => {
                values.push(cell.trim().to_string());
                cell.clear();
            }
            '\\' if matches!(chars.peek(), Some('|' | '\\')) => cell.push(chars.next().unwrap()),
            _ => cell.push(c),
        }
    }
    values.push(cell.trim().to_string());
    Some(values)
}

impl table::Table {
    fn markdown(&self, indent: &str) -> String {
        let mut lines = Vec::new();
        let row_text = |row: &[table::Cell]| {
            format!(
                "| {} |",
                row.iter()
                    .map(|c| c
                        .marks
                        .markdown(&c.text)
                        .replace('\\', "\\\\")
                        .replace('|', "\\|")
                        .replace('\n', "<br>"))
                    .collect::<Vec<_>>()
                    .join(" | ")
            )
        };
        let cols = self.widths.len();
        if self.header_row {
            lines.push(row_text(&self.rows[0]))
        } else {
            lines.push(row_text(&vec![table::Cell::default(); cols]))
        }
        lines.push(format!("| {} |", vec!["---"; cols].join(" | ")));
        for row in self.rows.iter().skip(usize::from(self.header_row)) {
            lines.push(row_text(row))
        }
        lines.join(&format!("\n{indent}"))
    }
}

impl Page {
    pub fn markdown(&self, pages: &[Page]) -> String {
        let mut md = format!("# {}", self.name());
        for block in &self.blocks {
            md.push('\n');
            md.push_str(&"  ".repeat(usize::from(block.level)));
            let number = format!("{}. ", block.start_index.unwrap_or(1));
            if let Some(target) = block.target {
                let title = pages
                    .get(target)
                    .map_or("Page", Page::name)
                    .replace(']', "\\]");
                md.push_str(&format!("[{title}](nori://local/page/{target})"));
                continue;
            }
            if let Some(table) = &block.table {
                md.push_str(&table.markdown(&"  ".repeat(usize::from(block.level))));
                continue;
            }
            if let Some(code) = &block.code {
                let indent = "  ".repeat(usize::from(block.level));
                let mut fence = "```".to_string();
                while block
                    .text
                    .lines()
                    .any(|line| line.trim_start().starts_with(&fence))
                {
                    fence.push('`');
                }
                md.push_str(&fence);
                md.push_str(&code.language.to_lowercase());
                for line in block.text.split('\n') {
                    md.push('\n');
                    md.push_str(&indent);
                    md.push_str(line);
                }
                md.push('\n');
                md.push_str(&indent);
                md.push_str(&fence);
                continue;
            }
            md.push_str(match block.kind {
                Kind::Heading => "## ",
                Kind::Heading4 => "##### ",
                Kind::Contents => "<!-- table-of-contents -->",
                Kind::Breadcrumb => "<!-- breadcrumb -->",
                Kind::Equation => {
                    let indent = "  ".repeat(usize::from(block.level));
                    md.push_str("$$\n");
                    for line in block.text.lines() {
                        md.push_str(&indent);
                        md.push_str(line);
                        md.push('\n');
                    }
                    md.push_str(&indent);
                    md.push_str("$$");
                    continue;
                }
                Kind::Table | Kind::Code => "",
                Kind::Callout => "> [!NOTE] ",
                Kind::Heading3 => "#### ",
                Kind::Numbered => &number,
                Kind::Divider => "---",
                Kind::Subheading => "### ",
                Kind::Bullet => "- ",
                Kind::Todo(true) => "- [x] ",
                Kind::Todo(false) => "- [ ] ",
                Kind::Toggle(true) => "- <!-- toggle-open --> ",
                Kind::Toggle(false) => "- <!-- toggle-closed --> ",
                Kind::Quote => "> ",
                Kind::Text | Kind::Page | Kind::PageLink => "",
            });
            md.push_str(&block.marks.markdown(&block.text));
        }
        md.push('\n');
        md
    }
    pub(crate) fn from_markdown(name: &str, source: &str) -> Self {
        let mut lines = source.trim_start_matches('\u{feff}').lines().peekable();
        let title = if let Some(name) = lines.peek().and_then(|s| s.strip_prefix("# ")) {
            lines.next();
            name
        } else {
            name
        };
        let parse = |line: &str| {
            let spaces = line.len() - line.trim_start_matches(' ').len();
            let level = (spaces / 2).min(u16::MAX as usize) as u16;
            let line = &line[usize::from(level) * 2..];
            if line == "---" {
                return Block {
                    kind: Kind::Divider,
                    level,
                    text: String::new(),
                    ..Default::default()
                };
            }
            if let Some((number, text)) = line.split_once(". ")
                && let Ok(n) = number.parse::<u32>()
            {
                return Block {
                    kind: Kind::Numbered,
                    level,
                    text: text.to_owned(),
                    start_index: (n != 1).then_some(n),
                    ..Default::default()
                };
            }
            for (prefix, kind) in [
                ("##### ", Kind::Heading4),
                ("> [!NOTE] ", Kind::Callout),
                ("#### ", Kind::Heading3),
                ("### ", Kind::Subheading),
                ("## ", Kind::Heading),
                ("# ", Kind::Heading),
                ("- [x] ", Kind::Todo(true)),
                ("- [X] ", Kind::Todo(true)),
                ("- [ ] ", Kind::Todo(false)),
                ("- <!-- toggle-open --> ", Kind::Toggle(true)),
                ("- <!-- toggle-closed --> ", Kind::Toggle(false)),
                ("- ", Kind::Bullet),
                ("* ", Kind::Bullet),
                ("> ", Kind::Quote),
            ] {
                if let Some(text) = line.strip_prefix(prefix) {
                    return Block {
                        kind,
                        level,
                        text: text.into(),
                        ..Default::default()
                    };
                }
            }
            Block {
                kind: Kind::Text,
                level,
                text: line.to_owned(),
                ..Default::default()
            }
        };
        let mut blocks = vec![];
        while let Some(line) = lines.next() {
            let content = line.trim_start_matches(' ');
            let indent = &line[..line.len() - content.len()];
            let special = match content {
                "<!-- table-of-contents -->" => Some(Kind::Contents),
                "<!-- breadcrumb -->" => Some(Kind::Breadcrumb),
                "$$" if lines.clone().any(|s| s.strip_prefix(indent) == Some("$$")) => {
                    Some(Kind::Equation)
                }
                _ => None,
            };
            if let Some(kind) = special {
                let text = if kind == Kind::Equation {
                    lines
                        .by_ref()
                        .map(|line| line.strip_prefix(indent).unwrap_or(line))
                        .take_while(|line| *line != "$$")
                        .collect::<Vec<_>>()
                        .join("\n")
                } else {
                    String::new()
                };
                blocks.push(Block {
                    level: (indent.len() / 2) as u16,
                    kind,
                    text,
                    ..Default::default()
                });
                continue;
            }
            if let Some(header) = pipe_cells(content)
                && let Some(separators) = lines.peek().and_then(|line| pipe_cells(line))
                && header.len() == separators.len()
                && separators.iter().all(|sep| {
                    let s = sep.trim_matches(':');
                    !s.is_empty() && s.chars().all(|c| c == '-')
                })
            {
                lines.next();
                let cols = header.len();
                let mut rows = vec![header];
                while let Some(row) = lines.peek().and_then(|line| pipe_cells(line)) {
                    if row.len() != cols {
                        break;
                    }
                    rows.push(row);
                    lines.next();
                }
                let header_row = rows.len() == 1 || rows[0].iter().any(|s| !s.is_empty());
                let table = table::Table {
                    row_keys: vec![],
                    column_keys: vec![],
                    spans: vec![],
                    widths: vec![reference::CELL_WIDTH; cols],
                    header_column: false,
                    header_row,
                    rows: rows
                        .into_iter()
                        .skip(usize::from(!header_row))
                        .map(|row| {
                            row.into_iter()
                                .map(|text| table::Cell {
                                    text: text.replace("<br>", "\n"),
                                    ..Default::default()
                                })
                                .collect()
                        })
                        .collect(),
                };
                blocks.push(Block {
                    kind: Kind::Table,
                    level: (indent.len() / 2).min(u16::MAX as usize) as u16,
                    table: Some(Box::new(table)),
                    ..Default::default()
                });
                continue;
            }
            let fence = content.bytes().take_while(|&b| b == b'`').count();
            if fence < 3 {
                blocks.push(parse(line));
                continue;
            }
            let lang = content[fence..].trim();
            let language = crate::reference::LANGUAGES
                .iter()
                .find(|name| name.eq_ignore_ascii_case(lang))
                .copied()
                .unwrap_or(if lang.is_empty() { "Plain Text" } else { lang });
            let mut body = vec![];
            for value in lines.by_ref() {
                if value.trim().len() >= fence && value.trim().bytes().all(|c| c == b'`') {
                    break;
                }
                body.push(value.strip_prefix(indent).unwrap_or(value));
            }
            blocks.push(Block {
                kind: Kind::Code,
                code: Some(crate::code::Code {
                    language: language.to_string(),
                    wrap: false,
                }),
                level: (indent.len() / 2).min(u16::MAX as usize) as u16,
                text: body.join("\n"),
                ..Default::default()
            })
        }
        if blocks.is_empty() {
            blocks.push(Block::default())
        }
        Self {
            blocks: blocks.into(),
            created: Some(crate::workspace::now()),
            title: title.to_owned(),
            ..Default::default()
        }
    }
    pub fn slides(&self) -> impl Iterator<Item = &[Block]> {
        self.blocks
            .split(|b| b.kind == Kind::Divider || b.kind == Kind::Text && b.text.trim() == "---")
    }
}

impl Nori {
    pub(crate) fn import_page(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let bot = Self::workspace_bot(cx);
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(
                if bot.is_some() {
                    "Import into Notion"
                } else {
                    "Import Markdown"
                }
                .into(),
            ),
        });
        cx.spawn_in(w, async move |this, cx| {
            let Ok(result) = picker.await else { return };
            let Some(result) = result.transpose() else {
                return;
            };
            let page = result.and_then(|paths| {
                let path = paths
                    .first()
                    .ok_or_else(|| anyhow::anyhow!("No file selected"))?;
                let name = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("New page");
                let mut page = Page::from_markdown(name, &fs::read_to_string(path)?);
                page.normalize_levels();
                Ok(page)
            });
            let _ = cx.update(|w, cx| {
                this.update(cx, |s, cx| match page {
                    Ok(page) => {
                        let id = s.workspace.pages.len();
                        if Self::workspace_bot(cx) != bot {
                            return;
                        }
                        s.workspace.pages.push(page);
                        if let Some(bot) = bot {
                            s.workspace.queue_page(id, bot);
                        }
                        s.open(id, true, w, cx);
                    }
                    Err(e) => {
                        s.error = Some(format!("Could not import Markdown. {e}"));
                        cx.notify()
                    }
                })
            });
        })
        .detach();
    }
    pub(crate) fn export_page(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let dir = std::env::var_os("USERPROFILE")
            .map(PathBuf::from)
            .unwrap_or_default();
        let name = self
            .page()
            .name()
            .replace(['<', '>', ':', '"', '/', '\\', '|', '?', '*'], "_");
        let picker = cx.prompt_for_new_path(&dir, Some(&format!("{name}.md")));
        let md = self.page().markdown(&self.workspace.pages);
        cx.spawn_in(w, async move |this, cx| {
            let Ok(result) = picker.await else { return };
            let Some(result) = result.transpose() else {
                return;
            };
            let saved = result.and_then(|path| {
                let mut file = fs::File::create_new(path)?;
                file.write_all(md.as_bytes())?;
                Ok(())
            });
            let _ = this.update(cx, |s, cx| {
                match saved {
                    Ok(()) => s.toasts.post("Exported Markdown"),
                    Err(e) => {
                        s.error = Some(format!("Could not export. Choose a new file name. {e}"))
                    }
                }
                cx.notify()
            });
        })
        .detach();
    }
    pub(crate) fn presentation_key(&mut self, key: &str, w: &mut Window, cx: &mut Context<Self>) {
        let Some(index) = self.presentation else {
            return;
        };
        match key {
            "escape" => {
                self.presentation = None;
                self.focus.focus(w, cx);
            }
            "space" | "right" | "down" | "enter" => {
                self.presentation = Some((index + 1).min(self.page().slides().count() - 1))
            }
            "left" | "up" => self.presentation = Some(index.saturating_sub(1)),
            _ => return,
        }
        cx.notify()
    }
}

#[cfg(test)]
mod tests {
    use super::Page;
    #[test]
    fn advanced_blocks_roundtrip() {
        let md =
            "# Notes\n<!-- breadcrumb -->\n<!-- table-of-contents -->\n## Energy\n$$\nE=mc^2\n$$\n";
        let p = Page::from_markdown("", md);
        assert_eq!(p.blocks.len(), 4);
        assert_eq!(p.blocks[3].kind, super::Kind::Equation);
        assert_eq!(p.blocks[3].text, "E=mc^2");
        assert_eq!(p.markdown(&[]), md);
    }
    #[test]
    fn pipe_table_roundtrip() {
        for md in [
            "# Matrix\n| A | B |\n| --- | --- |\n| a\\|b | φ<br>月 |\ntext\n",
            "# Matrix\n- item\n  |  |  |\n  | --- | --- |\n  | ab | cd |\n",
        ] {
            let p = Page::from_markdown("", md);
            let t = p.blocks.iter().find_map(|b| b.table.as_ref()).unwrap();
            assert!(t.valid());
            assert_eq!(p.markdown(&[]), md);
        }
        assert!(
            Page::from_markdown("", "| text |\n| other |").blocks[0]
                .table
                .is_none()
        )
    }
    #[test]
    fn nested_code_markdown_roundtrip() {
        let md = "# Draft\n- Sample\n  ````rust\n  fn main() {\n    ```\n    ---\n  }\n  ````\n";
        let p = Page::from_markdown("a", md);
        assert_eq!(p.blocks.len(), 2);
        assert_eq!(p.blocks[1].code.as_ref().unwrap().language, "Rust");
        assert_eq!(p.markdown(&[]), md);
    }
    #[test]
    fn local_markdown_roundtrip() {
        let md = "# Notes\n## Topic\n### Subtopic\n- Item\n- [x] Done\n- [ ] Open\n---\n> Quote\n\nText\n";
        let page = Page::from_markdown("missing", md);
        assert_eq!(page.markdown(&[]), md);
        assert_eq!(page.slides().count(), 2);
        assert_eq!(Page::from_markdown("file", "").blocks.len(), 1);
    }
}
