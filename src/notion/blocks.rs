use super::*;
use crate::{
    block::Color,
    list::BlockStyle,
    reference::{CELL_WIDTH, COLOR_NAMES},
    rich_text::{Inline, Marks},
    table::{Cell, Table},
};
use serde_json::json;

fn color(value: &Value) -> Option<Color> {
    let name = value.as_str()?;
    if name == "default" {
        return None;
    }
    let (label, suffix) = name
        .strip_suffix("_background")
        .map_or((name, "text"), |v| (v, "background"));
    let name = format!("{label} {suffix}");
    COLOR_NAMES
        .iter()
        .find(|s| s.eq_ignore_ascii_case(&name))
        .and_then(|s| Color::named(s))
}

fn link(s: &str) -> bool {
    url::Url::parse(s).is_ok_and(|url| matches!(url.scheme(), "http" | "https" | "mailto"))
}

pub(super) fn rich(items: &Value) -> Result<(String, Marks, bool)> {
    let mut text = String::new();
    let mut marks = Marks::default();
    let mut writable = true;
    for item in items.as_array().context("Invalid rich text.")? {
        let a = &item["annotations"];
        let mut style = Inline {
            bold: a["bold"] == true,
            italic: a["italic"] == true,
            underline: a["underline"] == true,
            strike: a["strikethrough"] == true,
            code: a["code"] == true,
            ..Default::default()
        };
        if let Some(c) = color(&a["color"]) {
            style.set(c.format(), true);
        } else if !a["color"].is_null() && a["color"] != "default" {
            writable = false;
        }
        if item["type"] == "mention" {
            let mention = &item["mention"];
            if let Some(remote) = mention["page"]["id"]
                .as_str()
                .or_else(|| mention["database"]["id"].as_str())
                .and_then(|s| api::id(s).ok())
            {
                style.link = Some(format!("https://www.notion.so/{remote}"));
            } else if let Some(href) = item["href"].as_str().filter(|url| link(url)) {
                style.link = Some(href.to_owned());
            }
        }
        if let Some(url) = item["text"]["link"]["url"].as_str() {
            if link(url) {
                style.link = Some(url.to_owned());
            } else {
                writable = false;
            }
        }
        let start = text.len();
        if item["type"] == "equation" {
            style.equation = Some(
                item["equation"]["expression"]
                    .as_str()
                    .context("Missing equation.")?
                    .into(),
            );
            text.push('\u{fffc}');
            writable = false;
        } else {
            writable &= item["type"] == "text";
            text.push_str(
                item["text"]["content"]
                    .as_str()
                    .or_else(|| item["plain_text"].as_str())
                    .context("Missing text.")?,
            );
        }
        marks.append(start, Marks::uniform(text.len() - start, style));
    }
    Ok((text, marks, writable))
}

pub(super) fn decode(v: &Value, level: u16, rows: Option<Vec<Value>>) -> Result<(Block, bool)> {
    let kind = v["type"].as_str().context("Missing block type.")?;
    let data = &v[kind];
    ensure!(
        v["in_trash"] != true && v["archived"] != true,
        "Notion returned a trashed block."
    );
    let mut b = Block {
        level,
        color: color(&data["color"]),
        ..Default::default()
    };
    let mut editable = false;
    b.kind = match kind {
        "paragraph" => Kind::Text,
        "heading_1" => Kind::Heading,
        "heading_2" => Kind::Subheading,
        "heading_3" => Kind::Heading3,
        "heading_4" => Kind::Heading4,
        "bulleted_list_item" => Kind::Bullet,
        "numbered_list_item" => Kind::Numbered,
        "to_do" => Kind::Todo(
            data["checked"]
                .as_bool()
                .context("Missing checkbox state.")?,
        ),
        "quote" => Kind::Quote,
        "toggle" => Kind::Toggle(true),
        "callout" => {
            b.callout_icon = Some(emoji(&data["icon"]));
            Kind::Callout
        }
        "code" => {
            let mut code = crate::code::Code::default();
            if let Some(lang) = data["language"].as_str() {
                code.language = lang.to_owned();
            }
            b.code = Some(code);
            Kind::Code
        }
        "divider" => Kind::Divider,
        "table_of_contents" => Kind::Contents,
        "breadcrumb" => Kind::Breadcrumb,
        "equation" => {
            b.text = data["expression"]
                .as_str()
                .context("Missing equation.")?
                .into();
            Kind::Equation
        }
        "table" => {
            let n = data["table_width"]
                .as_u64()
                .filter(|n| (1..=256).contains(n))
                .context("Invalid table width.")?;
            editable = true;
            let mut table = Table {
                row_keys: vec![],
                column_keys: vec![],
                widths: vec![CELL_WIDTH; n as usize],
                rows: vec![],
                spans: vec![],
                header_row: data["has_column_header"] == true,
                header_column: data["has_row_header"] == true,
            };
            for row in rows.context("Missing table rows.")? {
                let mut cells = Vec::new();
                for cell in row["table_row"]["cells"]
                    .as_array()
                    .context("Invalid table row.")?
                {
                    let (text, marks, safe) = rich(cell)?;
                    editable &= safe;
                    cells.push(Cell {
                        text,
                        marks,
                        ..Default::default()
                    });
                }
                table.rows.push(cells);
            }
            if let Some(merges) = data["merged_cells"].as_array() {
                for span in merges {
                    let number = |name: &str| {
                        span[name]
                            .as_u64()
                            .and_then(|n| usize::try_from(n).ok())
                            .context("Invalid merged cell.")
                    };
                    let top = number("row_index")?;
                    let left = number("column_index")?;
                    let end = |start: usize, len: usize| {
                        start
                            .checked_add(len)
                            .and_then(|n| n.checked_sub(1))
                            .context("Invalid merged cell.")
                    };
                    table.spans.push(crate::table::Span {
                        top,
                        left,
                        bottom: end(top, number("row_span")?)?,
                        right: end(left, number("column_span")?)?,
                    });
                }
            }
            ensure!(table.valid(), "Incomplete table.");
            b.table = Some(Box::new(table));
            Kind::Table
        }
        "image" => {
            let mut writable = true;
            if data["caption"].is_array() {
                (b.text, b.marks, writable) = rich(&data["caption"])?;
            }
            return Ok((b, writable));
        }
        "bookmark" | "link_preview" | "embed" | "video" | "audio" | "file" | "pdf" => {
            let href = data["url"]
                .as_str()
                .or_else(|| data["external"]["url"].as_str())
                .filter(|s| link(s));
            b.text = data["name"].as_str().or(href).unwrap_or(kind).into();
            if let Some(href) = href {
                b.marks = Marks::uniform(
                    b.text.len(),
                    Inline {
                        link: Some(href.into()),
                        ..Default::default()
                    },
                );
            }
            return Ok((b, false));
        }
        "column_list" | "column" | "synced_block" => return Ok((b, false)),
        "link_to_page" => {
            let target = data["page_id"]
                .as_str()
                .or_else(|| data["database_id"].as_str())
                .or_else(|| data["data_source_id"].as_str());
            b.text = "Linked page".into();
            if let Some(id) = target.and_then(|s| api::id(s).ok()) {
                b.marks = Marks::uniform(
                    b.text.len(),
                    Inline {
                        link: Some(format!("https://www.notion.so/{id}")),
                        ..Default::default()
                    },
                );
            }
            return Ok((b, false));
        }
        "child_page" | "child_database" => {
            b.text = data["title"].as_str().unwrap_or("Untitled").to_string();
            let href = format!(
                "https://www.notion.so/{}",
                api::id(v["id"].as_str().unwrap_or_default())?
            );
            b.marks = Marks::uniform(
                b.text.len(),
                Inline {
                    link: Some(href),
                    ..Default::default()
                },
            );
            return Ok((b, false));
        }
        _ => {
            b.text = format!("[{}]", kind.replace('_', " "));
            return Ok((b, false));
        }
    };
    if b.kind.is_heading() && data["is_toggleable"] == true {
        b.style = BlockStyle::ToggleHeading(true);
    }
    if b.kind.editable() {
        (b.text, b.marks, editable) = rich(&data["rich_text"])?;
    }
    Ok((b, editable))
}

pub(super) fn emoji(value: &Value) -> String {
    if value["type"] == "emoji" {
        value["emoji"].as_str().unwrap_or_default().to_string()
    } else {
        String::new()
    }
}

pub(super) fn plain(text: &str) -> Result<Vec<Value>> {
    encode(text, &Marks::default())
}

pub(super) fn encode(text: &str, marks: &Marks) -> Result<Vec<Value>> {
    let mut out = Vec::new();
    ensure!(marks.valid_for(text), "Invalid local formatting.");
    let mut segments = Vec::new();
    marks.visit(0..text.len(), |r, s| segments.push((r, s)));
    for (range, style) in segments {
        ensure!(
            style.equation.is_none()
                && style.mention.is_none()
                && style.suggestion.is_none()
                && style.threads.is_empty()
                && style
                    .link
                    .as_deref()
                    .is_none_or(|s| link(s) && s.encode_utf16().count() <= 2000)
                && !(style.color.is_some() && style.background.is_some()),
            "This edit contains local or unsupported formatting."
        );
        let color = if let Some(i) = style.color.or(style.background) {
            let name = COLOR_NAMES
                .get(i + 1)
                .context("Unknown color.")?
                .split_whitespace()
                .next()
                .unwrap()
                .to_lowercase();
            if style.background.is_some() {
                format!("{name}_background")
            } else {
                name
            }
        } else {
            "default".to_owned()
        };
        let mut text = &text[range];
        while !text.is_empty() {
            let mut count = 0;
            let at = text
                .char_indices()
                .find(|(_, c)| {
                    count += c.len_utf16();
                    count > 2000
                })
                .map_or(text.len(), |(at, _)| at);
            let (part, rest) = text.split_at(at);
            text = rest;
            out.push(json!({"type":"text","text":{"content":part,"link":style.link.as_ref().map(|url|json!({"url":url}))},
                "annotations":{"bold":style.bold,"italic":style.italic,"underline":style.underline,"strikethrough":style.strike,"code":style.code,"color":color}}));
            ensure!(
                out.len() <= 100,
                "This block exceeds Notion’s rich text limit."
            );
        }
    }
    Ok(out)
}

pub(super) fn icon(symbol: &str) -> Result<Value> {
    if symbol.is_empty() {
        return Ok(Value::Null);
    }
    ensure!(
        crate::emoji::DATA.positions.contains_key(symbol),
        "Only emoji icons can be sent to Notion. Local files and symbols stay private."
    );
    Ok(json!({"type":"emoji","emoji":symbol}))
}

fn color_name(value: Option<Color>) -> String {
    let Some(value) = value.filter(|c| c.tint().is_some()) else {
        return "default".to_owned();
    };
    let name = value
        .label()
        .split_whitespace()
        .next()
        .unwrap()
        .to_ascii_lowercase();
    if value.background() {
        format!("{name}_background")
    } else {
        name
    }
}

fn language(b: &Block) -> Result<String> {
    let name = &b.code.as_ref().context("Missing code language.")?.language;
    if name == "Rocq" || name == "coq" {
        return Ok("coq".into());
    }
    ensure!(
        crate::reference::LANGUAGES
            .iter()
            .any(|l| l.eq_ignore_ascii_case(name))
            || name == "java/c/c++/c#",
        "Unsupported Notion code language."
    );
    Ok(name.to_ascii_lowercase())
}

fn expression(b: &Block) -> Result<&str> {
    ensure!(
        (1..=1000).contains(&b.text.encode_utf16().count()) && b.marks.is_empty(),
        "Notion equations need 1–1000 characters and no text formatting."
    );
    Ok(&b.text)
}

pub(super) fn table_row(row: &[Cell]) -> Result<Value> {
    ensure!(
        (1..=100).contains(&row.len()),
        "Notion accepts up to 100 cells in a row."
    );
    let cells = row
        .iter()
        .map(|cell| {
            ensure!(
                cell.foreground.is_none() && cell.background.is_none(),
                "Whole-cell colors stay local. Use inline text colors instead."
            );
            encode(&cell.text, &cell.marks)
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(json!({"table_row":{"cells":cells}}))
}

pub(super) fn can_parent(b: &Block) -> bool {
    matches!(
        b.kind,
        Kind::Text
            | Kind::Bullet
            | Kind::Numbered
            | Kind::Todo(_)
            | Kind::Quote
            | Kind::Callout
            | Kind::Toggle(_)
    ) || b.kind.is_heading() && b.toggle_open().is_some()
}

pub(super) fn new_block(b: &Block) -> Result<Value> {
    ensure!(
        b.image.is_none() && b.presentation.is_none(),
        "Images and imported special blocks cannot be uploaded as new text."
    );
    ensure!(
        b.target.is_none()
            && b.start_index.is_none()
            && (b.style.is_default() || (b.kind.is_heading() && b.toggle_open().is_some())),
        "Custom list numbering and local block styles cannot be sent to Notion."
    );
    let kind = match b.kind {
        Kind::Text => "paragraph",
        Kind::Heading => "heading_1",
        Kind::Subheading => "heading_2",
        Kind::Heading3 => "heading_3",
        Kind::Heading4 => "heading_4",
        Kind::Bullet => "bulleted_list_item",
        Kind::Numbered => "numbered_list_item",
        Kind::Todo(_) => "to_do",
        Kind::Quote => "quote",
        Kind::Toggle(_) => "toggle",
        Kind::Callout => "callout",
        Kind::Code => "code",
        Kind::Divider => "divider",
        Kind::Contents => "table_of_contents",
        Kind::Breadcrumb => "breadcrumb",
        Kind::Equation => "equation",
        Kind::Table => "table",
        Kind::Page | Kind::PageLink => bail!("Local page links cannot be inserted into Notion."),
    };
    let mut data = json!({});
    if b.kind.editable() {
        data["rich_text"] = json!(encode(&b.text, &b.marks)?);
    } else if b.kind != Kind::Equation {
        ensure!(
            b.text.is_empty() && b.marks.is_empty(),
            "Unexpected block text."
        );
    }
    if crate::reference::colorable(b.kind) {
        data["color"] = json!(color_name(b.color));
    }
    match b.kind {
        Kind::Todo(checked) => data["checked"] = json!(checked),
        Kind::Callout => {
            ensure!(
                !b.callout_symbol().is_empty(),
                "Choose an emoji for the new callout."
            );
            data["icon"] = icon(b.callout_symbol())?;
        }
        Kind::Code => data["language"] = json!(language(b)?),
        Kind::Equation => data["expression"] = json!(expression(b)?),
        Kind::Table => {
            let table = b.table.as_ref().context("Missing table.")?;
            ensure!(
                table.valid() && table.spans.is_empty() && table.rows.len() <= 100,
                "New simple tables need 1–100 rows with no merged cells."
            );
            data = json!({"table_width":table.widths.len(), "has_column_header":table.header_row,
                "has_row_header":table.header_column,
                "children":table.rows.iter().map(|cells| table_row(cells)).collect::<Result<Vec<_>>>()?});
        }
        h if h.is_heading() => data["is_toggleable"] = json!(b.toggle_open().is_some()),
        _ => {}
    }
    Ok(json!({"object":"block","type":kind, (kind):data}))
}

// Validate the entire edit before sending any PATCH. Preserve omitted fields
// such as a Notion mention in an otherwise unchanged to-do.
pub(super) fn patch(local: &Block, row: &Row) -> Result<Option<Value>> {
    let remote = &row.block;
    let mut candidate = canonical(remote);
    let mut patch = json!({});
    if local.text != remote.text || local.marks != remote.marks {
        if row.kind == "image" {
            ensure!(
                row.writable && remote.image.is_some(),
                "This caption cannot safely be changed."
            );
            patch["caption"] = json!(encode(&local.text, &local.marks)?);
        } else if local.kind == Kind::Equation && remote.kind == Kind::Equation {
            patch["expression"] = json!(expression(local)?);
        } else {
            ensure!(
                row.writable && remote.kind.editable(),
                "This block contains content Notion Phoenix cannot safely send."
            );
            patch["rich_text"] = json!(encode(&local.text, &local.marks)?);
        }
        candidate.text.clone_from(&local.text);
        candidate.marks.clone_from(&local.marks);
    }
    if let (Kind::Todo(a), Kind::Todo(b)) = (local.kind, remote.kind)
        && a != b
    {
        patch["checked"] = json!(a);
        candidate.kind = local.kind;
    }
    if local.color != candidate.color {
        ensure!(
            crate::reference::colorable(remote.kind)
                && !matches!(row.kind.as_str(), "child_page" | "child_database")
                && (remote.kind != Kind::Text || row.kind == "paragraph"),
            "This block does not support color updates."
        );
        patch["color"] = json!(color_name(local.color));
        candidate.color = local.color;
    }
    if local.callout_icon != candidate.callout_icon && remote.kind == Kind::Callout {
        ensure!(
            !local.callout_symbol().is_empty() && !remote.callout_symbol().is_empty(),
            "Only existing emoji callout icons can be changed."
        );
        patch["icon"] = icon(local.callout_symbol())?;
        candidate.callout_icon.clone_from(&local.callout_icon);
    }
    if local.code != candidate.code && remote.kind == Kind::Code {
        patch["language"] = json!(language(local)?);
        candidate.code.clone_from(&local.code);
    }
    if local.kind.is_heading()
        && local.style != candidate.style
        && (local.style.is_default() || local.toggle_open().is_some())
    {
        patch["is_toggleable"] = json!(local.toggle_open().is_some());
        candidate.style = local.style;
    }
    ensure!(
        candidate == *local,
        "Notion cannot change this block type or local style in place."
    );
    if patch == json!({}) {
        return Ok(None);
    }
    Ok(Some(json!({(&row.kind):patch})))
}
