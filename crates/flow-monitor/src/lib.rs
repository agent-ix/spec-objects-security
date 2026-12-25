//! Generates a run-time monitor rule from a declared data-flow rule (FR-064).
//!
//! [`generate`] reads the flow report of `quire relations --flow --json` and gives
//! the rule file and the monitor request for one rule in it about data sinks.
//! `fsl monitor` runs them over the sink observations of FR-063. [`check`] compares
//! two existing files with what [`generate`] gives now, [`kinds`] reads the sink
//! kinds that a generated rule is about out of its clause name, and [`watches()`]
//! reads out of any rule file which categories a clause is about, or, for a rule about
//! readings (FR-067), which readings.
//!
//! Nothing here decides whether a rule holds. The crate reads no file, starts no
//! program, reads no clock and uses no network.

mod error;
mod in_force;
mod mapping;
mod report;
mod text;
mod watches;

use ix_trace_rs::implements;

pub use error::{Error, ErrorCode};
use mapping::Source;
use report::{Report, safe};
/// The evaluation date of [`generate`] and [`check`], and the month to make one with.
pub use time::{Date, Month};
pub use watches::{Watches, reading_watches_forms, watches, watches_line};

/// The name of the rule file. The request names it.
pub const RULE_FILE: &str = "rule.fsl";
/// The name of the monitor request.
pub const REQUEST_FILE: &str = "request.json";
/// The kinds of a sink. The first is 1 in an event.
pub const KINDS: [&str; 8] = [
    "ui_screen",
    "log",
    "export_file",
    "analytics_event",
    "llm_prompt",
    "tool_call",
    "outbound_message",
    "datastore",
];
/// The regulated-data categories. The first is 0 in an event.
pub const CATEGORIES: [&str; 4] = ["health", "personal", "financial", "physical_operation"];
/// The provider of a write whose data goes to no processor.
pub const NO_PROCESSOR: &str = "none";

const KINDS_MARK: &str = "_kinds_";
/// The longest clause name that a monitoring session result can hold.
const MAX_CLAUSE: usize = 64;

/// The two files that `fsl monitor` needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MonitorRule {
    /// The text of [`RULE_FILE`].
    pub rule: String,
    /// The text of [`REQUEST_FILE`].
    pub request: String,
}

/// Generates the monitor rule for the rule `name` of a `quire.flow-report/v1`.
///
/// `on` is the evaluation date: a control that does not pass the `require` of the
/// rule on that day, such as a rejected or expired one, gives no safeguard.
///
/// # Errors
///
/// When the report or the rule cannot be turned into a monitor rule that means the
/// same. The error names the document or value, and its code the kind of cause.
#[implements(
    "FR-064-AC-1",
    "FR-064-AC-6",
    "FR-064-AC-7",
    "FR-064-AC-8",
    "FR-064-AC-10",
    "FR-064-AC-19"
)]
pub fn generate(report: &str, name: &str, on: Date) -> Result<MonitorRule, Error> {
    let report = Report::read(report)?;
    let rule = report.rule(name)?;
    let document = document_name(name)?;
    let conditions = mapping::conditions(&report, rule)?;
    let of_kind = conditions
        .iter()
        .find(|condition| condition.source == Source::Kind);
    let digits: String = (1..)
        .zip(KINDS)
        .filter(|(_, kind)| of_kind.is_none_or(|condition| condition.values.contains(kind)))
        .map(|(digit, _): (u8, _)| digit.to_string())
        .collect();
    let clause = format!("{document}{KINDS_MARK}{digits}");
    if clause.len() > MAX_CLAUSE {
        return Err(Error::new(
            ErrorCode::RuleName,
            format!("the clause name {clause} has more than {MAX_CLAUSE} characters"),
        ));
    }
    Ok(MonitorRule {
        rule: text::rule_file(&report, name, &clause, &conditions, on)?,
        request: request(name, &document, &clause),
    })
}

/// The words of a rule name, each with a capital.
fn document_name(name: &str) -> Result<String, Error> {
    let name = safe(name, "the rule name")?;
    let ends_well = name.ends_with(|last: char| last.is_ascii_alphanumeric());
    if !name.starts_with(|first: char| first.is_ascii_alphabetic()) || !ends_well {
        return Err(Error::new(
            ErrorCode::RuleName,
            format!("the rule name {name} does not go from a letter to a letter or digit"),
        ));
    }
    Ok(name
        .split(|it: char| !it.is_ascii_alphanumeric())
        .filter_map(|word| word.split_at_checked(1))
        .map(|(first, rest)| first.to_ascii_uppercase() + rest)
        .collect())
}

/// The text of the request. It is written out here, because the order in which a
/// JSON library writes members can depend on the features that another crate of the
/// same build turns on.
fn request(name: &str, document: &str, clause: &str) -> String {
    format!(
        r#"{{
  "format": "native-monitor/1",
  "request": {{
    "models": [],
    "program": {{
      "source": {{
        "file": "{RULE_FILE}",
        "authority": "agent-ix",
        "identity": "{name}",
        "document": "{document}",
        "formal_revision": 1
      }}
    }},
    "clocks": {{ "observations": {{ "kind": "timed", "unit": "position" }} }},
    "clauses": [{{ "name": "{clause}" }}],
    "trace": {{ "kind": "timed" }}
  }}
}}
"#
    )
}

/// The names of the files that differ from what [`generate`] gives now for the rule
/// `name` on the evaluation date `on`. A file that does not exist is `None`, and
/// differs.
///
/// # Errors
///
/// When [`generate`] gives no rule.
#[implements("FR-064-AC-11")]
pub fn check(
    report: &str,
    name: &str,
    on: Date,
    rule: Option<&[u8]>,
    request: Option<&[u8]>,
) -> Result<Vec<&'static str>, Error> {
    let now = generate(report, name, on)?;
    let files = [
        (RULE_FILE, &now.rule, rule),
        (REQUEST_FILE, &now.request, request),
    ];
    Ok(files
        .into_iter()
        .filter(|(_, now, found)| *found != Some(now.as_bytes()))
        .map(|(file, ..)| file)
        .collect())
}

/// The numbers of the sink kinds that a rule with this clause name is about: 1 for
/// the first of [`KINDS`]. `None` when the name states no kinds.
#[must_use]
#[implements("FR-064-AC-9")]
pub fn kinds(clause: &str) -> Option<Vec<u8>> {
    let (_, digits) = clause.rsplit_once(KINDS_MARK)?;
    let found: Vec<u8> = digits
        .bytes()
        .map(|digit| match digit {
            b'1'..=b'8' => Some(digit - b'0'),
            _ => None,
        })
        .collect::<Option<_>>()?;
    let rising = found.windows(2).all(|pair| pair[0] < pair[1]);
    (rising && !found.is_empty()).then_some(found)
}
