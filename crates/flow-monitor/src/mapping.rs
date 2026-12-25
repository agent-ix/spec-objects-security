//! Where each condition of a declared rule gets its value at run time: the table of
//! FR-064, and the only one.

use ix_trace_rs::implements;

use crate::error::{Error, ErrorCode};
use crate::in_force::EndpointTest;
use crate::report::{Condition, Report, Rule, Step, safe};
use crate::{CATEGORIES, KINDS};

/// The agreement of a sink and a provider that the model does not state.
pub const UNKNOWN: &str = "unknown";

/// What a condition reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// The kind in the event, or that of the sink in the model.
    Kind,
    /// The categories in the event.
    Categories,
    /// The purpose in the event.
    Purpose,
    /// What the model states for the sink and the provider of the event.
    Agreement,
    /// The controls that protect the sink of the event in the model.
    Safeguards,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// All conditions of this side must hold.
    Match,
    /// One condition of this side allows the write.
    Unless,
}

/// A condition that the table maps.
pub struct Mapped<'a> {
    pub side: Side,
    pub source: Source,
    pub values: Vec<&'a str>,
    /// The tests that a control has to pass to give its safeguards.
    pub require: &'a [EndpointTest],
    /// The place in the declared rule, with path, field and values.
    pub origin: String,
}

type PathStep = (&'static str, &'static str, &'static str);
const CARRIES: PathStep = ("carries", "outgoing", "data_classification");
const CARRIED: &[PathStep] = &[CARRIES];
const DELIVERED: &[PathStep] = &[("delivers_to", "incoming", "connection"), CARRIES];
const PROTECTED: &[PathStep] = &[("protects", "incoming", "control")];

fn is_path(steps: &[Step], path: &[PathStep]) -> bool {
    steps.len() == path.len()
        && steps.iter().zip(path).all(|(step, (edge, direction, to))| {
            step.edge == *edge && step.direction == *direction && step.to == [*to]
        })
}

fn source(condition: &Condition) -> Option<Source> {
    match (
        condition.field.as_str(),
        &condition.path,
        &condition.any_path,
    ) {
        ("kind", Some(path), None) if path.is_empty() => Some(Source::Kind),
        ("purpose", Some(path), None) if path.is_empty() => Some(Source::Purpose),
        ("processor_agreement", Some(path), None) if path.is_empty() => Some(Source::Agreement),
        ("safeguards", Some(path), None) if is_path(path, PROTECTED) => Some(Source::Safeguards),
        ("regulated_categories", None, Some(paths)) => {
            let has = |path| paths.iter().any(|steps| is_path(steps, path));
            (paths.len() == 2 && has(DELIVERED) && has(CARRIED)).then_some(Source::Categories)
        }
        _ => None,
    }
}

/// Whether an unknown value cannot help a write to pass on this side.
fn is_strict(source: Source, side: Side, values: &[&str]) -> bool {
    match (source, side) {
        (Source::Kind | Source::Categories, Side::Match)
        | (Source::Purpose | Source::Safeguards, Side::Unless) => true,
        (Source::Kind | Source::Categories, Side::Unless)
        | (Source::Purpose | Source::Safeguards, Side::Match) => false,
        (Source::Agreement, Side::Match) => values.contains(&UNKNOWN),
        (Source::Agreement, Side::Unless) => !values.contains(&UNKNOWN),
    }
}

/// Refuses a value that the report does not know for the field, and a report that
/// knows other kinds or categories than a sink event.
fn check_values(
    report: &Report,
    source: Source,
    field: &str,
    values: &[&str],
    place: &str,
) -> Result<(), Error> {
    let (archetype, of_event): (_, Option<&[&str]>) = match source {
        Source::Kind => ("data_sink", Some(&KINDS)),
        Source::Categories => ("data_classification", Some(&CATEGORIES)),
        Source::Agreement => ("data_sink", None),
        Source::Safeguards => ("control", None),
        Source::Purpose => return Ok(()),
    };
    let known = report.vocabulary(archetype, field)?;
    if of_event.is_some_and(|of_event| known != of_event) {
        return Err(Error::new(
            ErrorCode::Vocabulary,
            format!("the report states other values for {archetype}.{field} than a sink event has"),
        ));
    }
    for value in values {
        if !known.iter().any(|known| known == value) {
            return Err(Error::new(
                ErrorCode::Vocabulary,
                format!("{place} names {value:?}, which is no value of {archetype}.{field}"),
            ));
        }
    }
    Ok(())
}

fn path_text(steps: &[Step]) -> String {
    let steps: Vec<String> = steps
        .iter()
        .map(|step| format!("{} {} {}", step.edge, step.direction, step.to.join(" ")))
        .collect();
    format!("[{}]", steps.join(", "))
}

fn map<'a>(
    report: &Report,
    condition: &'a Condition,
    side: Side,
    place: &str,
) -> Result<Mapped<'a>, Error> {
    let field = condition.field.as_str();
    let refused = |why| Error::new(ErrorCode::Condition, format!("{place} on {field:?}: {why}"));
    let (Some(values), None, None) = (&condition.any_of, condition.absent, condition.present)
    else {
        return Err(refused("only `any_of` can be checked at run time"));
    };
    let source = source(condition)
        .ok_or_else(|| refused("no event or model fact is mapped to this path and field"))?;
    // A test of a document can be applied only where the generator picks the
    // documents itself: the controls that protect a sink.
    let mut steps = condition
        .path
        .iter()
        .chain(condition.any_path.iter().flatten())
        .flatten();
    let require: &[EndpointTest] = match (source, condition.path.as_deref()) {
        (Source::Safeguards, Some([step])) => &step.require,
        _ if steps.any(|step| !step.require.is_empty()) => {
            return Err(refused(
                "a `require` on this path cannot be checked at run time",
            ));
        }
        _ => &[],
    };
    let values: Vec<&str> = values.iter().map(String::as_str).collect();
    if values.is_empty() {
        return Err(refused("the list of values is empty"));
    }
    if !is_strict(source, side, &values) {
        return Err(refused("an unknown value could make a write pass here"));
    }
    for value in &values {
        safe(value, place)?;
    }
    check_values(report, source, field, &values, place)?;
    let path = match (&condition.path, &condition.any_path) {
        (Some(path), _) => format!("path {}", path_text(path)),
        (None, paths) => {
            let paths = paths.iter().flatten().map(|path| path_text(path));
            format!("any_path {}", paths.collect::<Vec<_>>().join(", "))
        }
    };
    Ok(Mapped {
        side,
        source,
        origin: format!(
            "{place} {path} field {field} any_of [{}]",
            values.join(", ")
        ),
        values,
        require,
    })
}

/// Every condition of a rule, in its order: those of `match` first.
#[implements("FR-064-AC-3", "FR-064-AC-20", "FR-056-AC-3", "FR-059-AC-1")]
pub fn conditions<'a>(report: &Report, rule: &'a Rule) -> Result<Vec<Mapped<'a>>, Error> {
    let name = &rule.name;
    if rule.subject != ["data_sink"] {
        let subject = rule.subject.join(", ");
        return Err(Error::new(
            ErrorCode::Subject,
            format!("the subject of {name} is {subject:?} and not data_sink alone"),
        ));
    }
    if rule.all_of.is_empty() {
        return Err(Error::new(
            ErrorCode::Condition,
            format!("{name} has no condition in match"),
        ));
    }
    let mut mapped: Vec<Mapped<'_>> = Vec::new();
    for (index, condition) in rule.all_of.iter().enumerate() {
        let place = format!("match[{index}]");
        let next = map(report, condition, Side::Match, &place)?;
        if next.source == Source::Kind && mapped.iter().any(|it| it.source == Source::Kind) {
            return Err(Error::new(
                ErrorCode::Condition,
                format!("{place} on \"kind\": the rule has another condition on it"),
            ));
        }
        mapped.push(next);
    }
    for (index, condition) in rule.unless_any.iter().enumerate() {
        let place = format!("unless_any[{index}]");
        mapped.push(map(report, condition, Side::Unless, &place)?);
    }
    Ok(mapped)
}
