//! Reads the tables and gap lists of an exported DOCX through Pandoc.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use serde_json::Value;

use super::consumer::pandoc;

/// The DOCX at `path` as a Pandoc document tree.
pub fn read(path: &Path) -> Value {
    let output = Command::new(pandoc())
        .arg(path)
        .args(["--from", "docx", "--to", "json"])
        .output()
        .expect("run Pandoc");
    assert!(
        output.status.success(),
        "Pandoc cannot read {}: {}",
        path.display(),
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("Pandoc JSON")
}

/// The text of a node, with the words of its parts separated.
fn text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Array(items) => items
            .iter()
            .map(text)
            .filter(|text| !text.is_empty())
            .collect::<Vec<_>>()
            .join(" "),
        Value::Object(fields) => match fields.get("t").and_then(|tag| tag.as_str()) {
            Some("Space" | "SoftBreak" | "LineBreak") => " ".to_owned(),
            Some("Str") => fields
                .get("c")
                .and_then(|content| content.as_str())
                .unwrap_or_default()
                .to_owned(),
            Some("Code") => fields
                .get("c")
                .and_then(|content| content.as_array())
                .and_then(|parts| parts.get(1))
                .and_then(|text| text.as_str())
                .unwrap_or_default()
                .to_owned(),
            _ => fields.get("c").map(text).unwrap_or_default(),
        },
        _ => String::new(),
    }
}

/// The cells of every table row, in document order.
pub fn rows(document: &Value) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    collect_rows(document, &mut rows);
    rows
}

fn append_rows(value: &Value, rows: &mut Vec<Vec<String>>) {
    for row in value.as_array().into_iter().flatten() {
        let cells = row
            .as_array()
            .and_then(|parts| parts.get(1))
            .and_then(Value::as_array)
            .expect("Pandoc positional Row cell list");
        rows.push(
            cells
                .iter()
                .map(|cell| {
                    cell.as_array()
                        .and_then(|parts| parts.get(4))
                        .map(text)
                        .unwrap_or_default()
                        .split_whitespace()
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .collect(),
        );
    }
}

fn collect_rows(value: &Value, rows: &mut Vec<Vec<String>>) {
    if value["t"] == "Table" {
        let table = value["c"].as_array().expect("Pandoc Table contents");
        let head_rows = table
            .get(3)
            .and_then(Value::as_array)
            .and_then(|parts| parts.get(1))
            .expect("Pandoc TableHead rows");
        append_rows(head_rows, rows);
        for body in table.get(4).and_then(Value::as_array).into_iter().flatten() {
            let parts = body.as_array().expect("Pandoc TableBody contents");
            if let Some(head_rows) = parts.get(2) {
                append_rows(head_rows, rows);
            }
            if let Some(body_rows) = parts.get(3) {
                append_rows(body_rows, rows);
            }
        }
        if let Some(foot_rows) = table
            .get(5)
            .and_then(Value::as_array)
            .and_then(|parts| parts.get(1))
        {
            append_rows(foot_rows, rows);
        }
        return;
    }
    match value {
        Value::Array(items) => {
            for item in items {
                collect_rows(item, rows);
            }
        }
        Value::Object(fields) => {
            for item in fields.values() {
                collect_rows(item, rows);
            }
        }
        _ => {}
    }
}

/// The section and item of each client item that a "Gaps" list reports.
pub fn client_gaps(ast: &Value) -> BTreeSet<(String, String)> {
    fn scan_blocks(blocks: &[Value], result: &mut BTreeSet<(String, String)>) {
        let mut in_gaps = false;
        for block in blocks {
            if block["t"] == "Header" {
                in_gaps = block["c"]
                    .as_array()
                    .and_then(|parts| parts.get(2))
                    .map(text)
                    .unwrap_or_default()
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
                    == "Gaps";
            } else if in_gaps
                && block["t"] == "BulletList"
                && let Some(items) = block["c"].as_array()
            {
                for item in items {
                    let text = text(item);
                    if let Some((_, detail)) = text.split_once("client_item_unconfirmed ")
                        && let Some((section, rest)) = detail.split_once(':')
                        && let Some(item_id) = rest.split_whitespace().next()
                    {
                        result.insert((section.trim().to_owned(), item_id.to_owned()));
                    }
                }
            }
        }
    }
    fn visit(value: &Value, result: &mut BTreeSet<(String, String)>) {
        match value {
            Value::Object(fields) => {
                if let Some(blocks) = fields.get("blocks").and_then(Value::as_array) {
                    scan_blocks(blocks, result);
                }
                for child in fields.values() {
                    visit(child, result);
                }
            }
            Value::Array(items) => {
                for child in items {
                    visit(child, result);
                }
            }
            _ => {}
        }
    }
    let mut result = BTreeSet::new();
    visit(ast, &mut result);
    result
}

/// The ids in a cell of client items.
pub fn item_ids(cell: &str) -> BTreeSet<String> {
    cell.split(';')
        .filter_map(|part| part.trim().split_once(':').map(|(id, _)| id.trim()))
        .filter(|id| {
            !id.is_empty()
                && id.chars().all(|character| {
                    character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
                })
        })
        .map(str::to_owned)
        .collect()
}

/// The ids in a cell of documents.
pub fn document_ids(cell: &str) -> BTreeSet<String> {
    cell.split_whitespace()
        .map(|token| {
            token.trim_matches(|character: char| {
                !character.is_ascii_alphanumeric() && character != '-'
            })
        })
        .filter(|token| token.starts_with("DOS-"))
        .map(str::to_owned)
        .collect()
}
