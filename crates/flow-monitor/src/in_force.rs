//! The `require` tests of a path step (quire-rs FR-105), as far as the generator has
//! to apply them: to the controls that protect a sink. The report holds the tests and
//! the fields that they read, and not which controls passed them for a sink that no
//! rule denies.

use std::collections::BTreeMap;

use ix_trace_rs::implements;
use serde::Deserialize;
use serde_json::Value;
use time::format_description::well_known::Rfc3339;
use time::{Date, OffsetDateTime};

/// One test of one frontmatter field of the document that a step reaches.
#[derive(Deserialize)]
#[serde(try_from = "RawTest")]
pub struct EndpointTest {
    field: String,
    check: Check,
}

enum Check {
    /// The field holds none of these values. They are trimmed and in lower case.
    NoneOf(Vec<String>),
    /// The field states no interval, or one that covers the whole evaluation date.
    InEffect,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawTest {
    field: String,
    none_of: Option<Vec<String>>,
    in_effect: Option<bool>,
}

impl TryFrom<RawTest> for EndpointTest {
    type Error = &'static str;

    fn try_from(raw: RawTest) -> Result<Self, Self::Error> {
        let check = match (raw.none_of, raw.in_effect) {
            (Some(values), None) if !values.is_empty() => {
                Check::NoneOf(values.iter().map(|value| fold(value)).collect())
            }
            (None, Some(true)) => Check::InEffect,
            _ => return Err("a `require` test has `none_of` values or `in_effect: true`"),
        };
        Ok(Self {
            field: raw.field,
            check,
        })
    }
}

/// The form in which Quire compares a value with those of `none_of`.
fn fold(value: &str) -> String {
    value.trim().to_ascii_lowercase()
}

impl EndpointTest {
    /// Whether a document with these fields passes on `on`. A field that it does not
    /// state passes, and a value that cannot be read does not.
    #[implements("FR-064-AC-19")]
    pub fn passes(&self, fields: &BTreeMap<String, Value>, on: Date) -> bool {
        let Some(value) = fields.get(&self.field) else {
            return true;
        };
        match &self.check {
            Check::NoneOf(refused) => holds_none(value, refused),
            Check::InEffect => covers(value, on),
        }
    }
}

fn holds_none(value: &Value, refused: &[String]) -> bool {
    let allowed = |value: &Value| {
        value.as_str().is_some_and(|text| {
            !text.trim().is_empty() && !refused.iter().any(|refused| *refused == fold(text))
        })
    };
    match value {
        Value::Array(values) => !values.is_empty() && values.iter().all(allowed),
        value => allowed(value),
    }
}

/// Whether the interval `{start, end?}` covers all of `on`, in UTC. `start` is
/// inclusive and `end` exclusive.
fn covers(value: &Value, on: Date) -> bool {
    let Value::Object(interval) = value else {
        return false;
    };
    if interval.keys().any(|key| key != "start" && key != "end") {
        return false;
    }
    let Some(start) = interval.get("start").and_then(instant) else {
        return false;
    };
    if start > on.midnight().assume_utc() {
        return false;
    }
    let Some(end) = interval.get("end") else {
        return true;
    };
    match (instant(end), on.next_day()) {
        (Some(end), Some(next)) => end > start && end >= next.midnight().assume_utc(),
        _ => false,
    }
}

/// An RFC 3339 date-time, or a date, which means its first instant in UTC.
fn instant(value: &Value) -> Option<OffsetDateTime> {
    let text = value.as_str()?;
    let text = match text.as_bytes().get(10) {
        None => format!("{text}T00:00:00Z"),
        Some(b'T' | b't') => text.to_owned(),
        Some(_) => return None,
    };
    OffsetDateTime::parse(&text, &Rfc3339).ok()
}
