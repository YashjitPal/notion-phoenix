use super::*;

fn scalar(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::Bool(b) => b.to_string(),
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    }
}

fn summary(value: &Value) -> String {
    let kind = value["type"].as_str().unwrap_or_default();
    let v = &value[kind];
    match kind {
        "date" => {
            let mut s = scalar(&v["start"]);
            if let Some(end) = v["end"].as_str() {
                s.push_str(" → ");
                s.push_str(end);
            }
            s
        }
        "select" | "status" => scalar(&v["name"]),
        "place" => match (v["lat"].as_f64(), v["lon"].as_f64()) {
            (Some(lat), Some(lon)) if lat.abs() <= 90. && lon.abs() <= 180. => {
                let label = v["name"]
                    .as_str()
                    .or_else(|| v["address"].as_str())
                    .unwrap_or("Place");
                format!("{label} · {lat}, {lon}")
            }
            _ => String::new(),
        },
        "formula" | "rollup" => summary(v),
        "created_by" | "last_edited_by" => v["name"].as_str().unwrap_or("Notion user").into(),
        "multi_select" | "people" | "files" => v
            .as_array()
            .into_iter()
            .flatten()
            .map(|x| x["name"].as_str().unwrap_or("Unnamed"))
            .collect::<Vec<_>>()
            .join(", "),
        "relation" | "array" => format!(
            "{} linked{}",
            v.as_array().map_or(0, Vec::len),
            if value["has_more"] == true {
                " or more"
            } else {
                ""
            }
        ),
        "unique_id" => format!(
            "{}{}",
            v["prefix"]
                .as_str()
                .map(|s| format!("{s}-"))
                .unwrap_or_default(),
            scalar(&v["number"])
        ),
        _ if v.is_array() || v.is_object() => format!("[{}]", kind.replace('_', " ")),
        _ => scalar(v),
    }
}

pub(super) fn decode(col: &Column, value: &Value) -> Result<(Cell, bool)> {
    let v = &value[&col.kind];
    let mut cell = Cell::default();
    let writable = match col.kind.as_str() {
        "title" | "rich_text" => {
            let (text, marks, safe) = blocks::rich(v)?;
            cell.text = text;
            cell.marks = marks;
            safe && v.as_array().is_some_and(|items| items.len() < 25) && value["has_more"] != true
        }
        "number" => {
            ensure!(v.is_null() || v.is_number(), "Invalid number property.");
            cell.text = scalar(v);
            true
        }
        "checkbox" => {
            cell.text = v.as_bool().context("Missing checkbox state.")?.to_string();
            true
        }
        "url" | "email" | "phone_number" => {
            ensure!(v.is_null() || v.is_string(), "Invalid text property.");
            cell.text = scalar(v);
            true
        }
        "select" | "status" => {
            cell.text = summary(value);
            !col.options.is_empty()
                && (v.is_null() || col.options.get(&cell.text).is_some_and(|id| id == &v["id"]))
        }
        "multi_select" => {
            cell.text = summary(value);
            value["has_more"] != true
                && v.as_array().is_some_and(|values| {
                    values.len() < 100
                        && values.iter().all(|item| {
                            item["name"].as_str().is_some_and(|name| {
                                !name.contains(',')
                                    && col.options.get(name).is_some_and(|id| id == &item["id"])
                            })
                        })
                })
        }
        "date" => {
            cell.text = summary(value);
            v.is_null() || (v["end"].is_null() && v["time_zone"].is_null() && is_date(&cell.text))
        }
        _ => {
            cell.text = summary(value);
            false
        }
    };
    Ok((cell, writable))
}

fn is_date(s: &str) -> bool {
    s.len() == 10
        && s.parse::<jiff::civil::Date>()
            .is_ok_and(|date| date.to_string() == s)
}

pub(super) fn encode(col: &Column, cell: &Cell) -> Result<(Value, Cell)> {
    ensure!(
        cell.background.is_none() && cell.foreground.is_none(),
        "Whole-cell colors cannot be sent to a database."
    );
    let mut expected = cell.clone();
    let s = cell.text.as_str();
    if matches!(col.kind.as_str(), "title" | "rich_text") {
        let text = blocks::encode(s, &cell.marks)?;
        ensure!(
            text.len() < 25,
            "Too many rich text runs for a complete page-property readback."
        );
        return Ok((json!({(&col.kind):text}), expected));
    }
    ensure!(
        cell.marks.is_empty(),
        "This property accepts plain values only."
    );
    let value = match col.kind.as_str() {
        "checkbox" => {
            let b = match s.trim().to_ascii_lowercase().as_str() {
                "yes" | "true" | "1" | "☑" => true,
                "no" | "false" | "0" | "☐" => false,
                _ => bail!("Use true or false for a checkbox."),
            };
            expected.text = b.to_string();
            json!(b)
        }
        "number" if !s.is_empty() => {
            let n: serde_json::Number = s.trim().parse().context("Enter a number.")?;
            ensure!(
                n.as_f64()
                    .is_some_and(|v| v.is_finite() && v.abs() <= 9_007_199_254_740_991.),
                "This number exceeds the exact integer range."
            );
            expected.text = n.to_string();
            json!(n)
        }
        "status" | "select" if !s.is_empty() => {
            let id = col
                .options
                .get(s)
                .context("Choose an existing option. New options cannot be created here.")?;
            json!({"id":id})
        }
        "multi_select" => {
            let mut names = Vec::new();
            let mut options = Vec::new();
            if !s.is_empty() {
                for name in s.split(',').map(str::trim) {
                    let id = col
                        .options
                        .get(name)
                        .context("Use existing tags separated by commas.")?;
                    ensure!(
                        !names.contains(&name) && names.len() < 100,
                        "Choose each tag only once."
                    );
                    names.push(name);
                    options.push(json!({"id":id}));
                }
            }
            expected.text = names.join(", ");
            Value::Array(options)
        }
        "date" if !s.is_empty() => {
            ensure!(is_date(s), "Use a calendar date in YYYY-MM-DD format.");
            json!({"start":s})
        }
        "url" | "email" | "phone_number" if !s.is_empty() => {
            ensure!(
                s.encode_utf16().count() <= 2000 && !s.chars().any(char::is_control),
                "Enter a single value up to 2,000 characters."
            );
            if col.kind == "url" {
                ensure!(
                    url::Url::parse(s).is_ok_and(|u| matches!(u.scheme(), "http" | "https")),
                    "Enter an HTTP or HTTPS URL."
                );
            }
            if col.kind == "email" {
                ensure!(
                    s.contains('@') && !s.contains(char::is_whitespace),
                    "Enter a valid email address."
                );
            }
            json!(s)
        }
        "number" | "url" | "email" | "phone_number" | "select" | "date" => Value::Null,
        "status" => bail!("Choose an existing status."),
        _ => bail!("Read-only property."),
    };
    Ok((json!({(&col.kind):value}), expected))
}
