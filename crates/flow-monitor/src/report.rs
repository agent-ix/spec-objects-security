//! The flow report of quire-rs FR-096, as far as a rule about data sinks needs it.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;
use serde::Deserialize;
use serde::de::IgnoredAny;
use serde_json::Value;
use time::Date;

use crate::error::{Error, ErrorCode};
use crate::in_force::EndpointTest;

const SCHEMA: &str = "quire.flow-report/v1";
const MAX_TEXT: usize = 128;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Report {
    schema: String,
    rules: Vec<Rule>,
    vocabularies: BTreeMap<String, BTreeMap<String, Vec<String>>>,
    facts: BTreeMap<String, Vec<Document>>,
    #[serde(rename = "denials")]
    _denials: IgnoredAny,
    #[serde(rename = "remediations")]
    _remediations: IgnoredAny,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub name: String,
    pub subject: Vec<String>,
    #[serde(rename = "match")]
    pub all_of: Vec<Condition>,
    pub unless_any: Vec<Condition>,
    #[serde(rename = "check")]
    _check: IgnoredAny,
    #[serde(rename = "remediations")]
    _remediations: IgnoredAny,
    #[serde(rename = "rationale")]
    _rationale: IgnoredAny,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Condition {
    pub path: Option<Vec<Step>>,
    pub any_path: Option<Vec<Vec<Step>>>,
    pub field: String,
    pub any_of: Option<Vec<String>>,
    pub absent: Option<bool>,
    pub present: Option<bool>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub edge: String,
    pub direction: String,
    pub to: Vec<String>,
    /// The tests that a document has to pass to be reached (FR-105).
    #[serde(default)]
    pub require: Vec<EndpointTest>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Document {
    pub id: String,
    repo: Option<String>,
    #[serde(rename = "path")]
    _path: IgnoredAny,
    fields: BTreeMap<String, Value>,
    edges: Vec<Edge>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Edge {
    edge: String,
    direction: String,
    target: Target,
    archetype: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Target {
    id: String,
    repo: Option<String>,
}

impl Report {
    /// A report whose sinks and controls each have an id of their own and spell their
    /// values as the vocabularies do.
    pub fn read(text: &str) -> Result<Self, Error> {
        let report: Self = serde_json::from_str(text)
            .map_err(|cause| Error::new(ErrorCode::Report, format!("no {SCHEMA}: {cause}")))?;
        if report.schema != SCHEMA {
            let found = &report.schema;
            return Err(Error::new(
                ErrorCode::Report,
                format!("the report is {found:?} and not {SCHEMA}"),
            ));
        }
        for archetype in ["data_sink", "control"] {
            let mut ids = BTreeSet::new();
            for document in report.documents(archetype) {
                let id = safe(&document.id, archetype)?;
                if !ids.insert(id) {
                    return Err(Error::new(
                        ErrorCode::RepeatedId,
                        format!("more than one {archetype} has the id {id}"),
                    ));
                }
            }
        }
        for (archetype, field) in [
            ("data_sink", "kind"),
            ("data_sink", "processor_agreement"),
            ("control", "safeguards"),
        ] {
            report.check_spelling(archetype, field)?;
        }
        Ok(report)
    }

    /// Refuses a document with a value that the vocabulary of the field does not
    /// have. It does so also when the rule reads no such field: Quire ignores the
    /// case of a value, and an exact comparison does not.
    #[implements("FR-064-AC-6")]
    fn check_spelling(&self, archetype: &str, field: &str) -> Result<(), Error> {
        for document in self.documents(archetype) {
            for value in document.texts(field)? {
                let known = self.vocabulary(archetype, field)?;
                if !known.iter().any(|known| known == value) {
                    return Err(document.fault(format!("states the unknown {field} {value:?}")));
                }
            }
        }
        Ok(())
    }

    /// The one rule of this name.
    pub fn rule(&self, name: &str) -> Result<&Rule, Error> {
        let mut found = self.rules.iter().filter(|rule| rule.name == name);
        let fault = match (found.next(), found.next()) {
            (Some(rule), None) => return Ok(rule),
            (Some(_), Some(_)) => "has more than one rule",
            (None, _) => "has no rule",
        };
        Err(Error::new(
            ErrorCode::Rule,
            format!("the report {fault} {name:?}"),
        ))
    }

    /// The values that the report states for a field.
    pub fn vocabulary(&self, archetype: &str, field: &str) -> Result<&[String], Error> {
        self.vocabularies
            .get(archetype)
            .and_then(|fields| fields.get(field))
            .map(Vec::as_slice)
            .ok_or_else(|| {
                Error::new(
                    ErrorCode::Vocabulary,
                    format!("the report states no values for {archetype}.{field}"),
                )
            })
    }

    pub fn documents(&self, archetype: &str) -> &[Document] {
        self.facts.get(archetype).map_or(&[], Vec::as_slice)
    }

    /// Whether the facts of the sinks hold `processor`. They hold only the fields
    /// that a rule reads.
    pub fn shows_processors(&self) -> bool {
        let reads = |condition: &Condition| {
            condition.field == "processor" && condition.path.as_ref().is_some_and(Vec::is_empty)
        };
        self.rules
            .iter()
            .filter(|rule| rule.subject.iter().any(|subject| subject == "data_sink"))
            .any(|rule| rule.all_of.iter().chain(&rule.unless_any).any(reads))
    }

    /// The controls that protect a sink.
    pub fn controls(&self, sink: &Document) -> Result<Vec<&Document>, Error> {
        sink.edges
            .iter()
            .filter(|edge| {
                edge.edge == "protects"
                    && edge.direction == "incoming"
                    && edge.archetype == "control"
            })
            .map(|edge| {
                let target = &edge.target;
                self.documents("control")
                    .iter()
                    .find(|control| control.id == target.id && control.repo == target.repo)
                    .ok_or_else(|| {
                        sink.fault(format!(
                            "is protected by the control {:?}, of which the report has no facts",
                            target.id
                        ))
                    })
            })
            .collect()
    }
}

impl Document {
    /// Whether the document passes every test of a `require` list on `on`.
    pub fn is_in_force(&self, require: &[EndpointTest], on: Date) -> bool {
        require.iter().all(|test| test.passes(&self.fields, on))
    }

    /// The one text of a field, or none when the document does not state it.
    pub fn text(&self, field: &str) -> Result<Option<&str>, Error> {
        match self.fields.get(field) {
            None => Ok(None),
            Some(Value::String(text)) => Ok(Some(text)),
            Some(_) => Err(self.fault(format!("states no single text for {field}"))),
        }
    }

    /// The texts of a field that may have several.
    pub fn texts(&self, field: &str) -> Result<Vec<&str>, Error> {
        let fault = || self.fault(format!("states something else than texts for {field}"));
        match self.fields.get(field) {
            None => Ok(Vec::new()),
            Some(Value::String(text)) => Ok(vec![text]),
            Some(Value::Array(entries)) => entries
                .iter()
                .map(|entry| entry.as_str().ok_or_else(fault))
                .collect(),
            Some(_) => Err(fault()),
        }
    }

    pub fn fault(&self, fault: impl std::fmt::Display) -> Error {
        Error::new(ErrorCode::Document, format!("{} {fault}", self.id))
    }
}

/// `text`, when it can stand in a rule file, in a string and in a comment.
pub fn safe<'a>(text: &'a str, what: &str) -> Result<&'a str, Error> {
    let allowed = |byte: u8| byte.is_ascii_alphanumeric() || b"._:/-".contains(&byte);
    if !text.is_empty() && text.len() <= MAX_TEXT && text.bytes().all(allowed) {
        return Ok(text);
    }
    Err(Error::new(
        ErrorCode::UnsafeText,
        format!(
            "{what} {text:?} is not 1 to {MAX_TEXT} ASCII letters, digits, '.', '_', ':', '/' or '-'"
        ),
    ))
}
