//! The `watches` lines of a rule file: which categories a clause is about.

use ix_trace_rs::implements;

use crate::CATEGORIES;
use crate::error::{Error, ErrorCode};
use crate::mapping::{Mapped, Side, Source};

const MARK: &str = "// watches ";
const ANY: &str = "any category";
const LISTED: &str = "categories ";
const SEPARATOR: &str = "|";

/// Which subject events a clause has to check, as its `watches` lines state it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Watches {
    /// One list for each line with categories. `any category` asks for nothing.
    lists: Vec<Vec<&'static str>>,
}

impl Watches {
    /// Whether the clause watches a subject event with these categories. An empty
    /// text is no category.
    #[must_use]
    #[implements("FR-064-AC-17")]
    pub fn is_watched(&self, categories: &[&str]) -> bool {
        self.lists
            .iter()
            .all(|list| list.iter().any(|listed| categories.contains(listed)))
    }
}

/// Reads the `watches` lines for one clause out of the text of a rule file. `None`
/// when the file has no line for it: nobody can tell then what the clause has to
/// check.
///
/// # Errors
///
/// When a `watches` line does not have the form of FR-064, for any clause.
#[implements("FR-064-AC-17")]
pub fn watches(rule: &str, clause: &str) -> Result<Option<Watches>, Error> {
    let mut found: Option<Watches> = None;
    for (number, line) in (1..).zip(rule.lines()) {
        let Some(stated) = line.trim_start().strip_prefix(MARK) else {
            continue;
        };
        let (of, list) = statement(stated).ok_or_else(|| malformed(number, line))?;
        if of == clause {
            let watches = found.get_or_insert(Watches { lists: Vec::new() });
            watches.lists.extend(list);
        }
    }
    Ok(found)
}

fn malformed(number: usize, line: &str) -> Error {
    let form = format!(
        "\"{MARK}<clause>: {ANY}\" or \"{MARK}<clause>: {LISTED}<category>{SEPARATOR}<category>\""
    );
    Error::new(
        ErrorCode::Watches,
        format!("line {number} of the rule file, {line:?}, is no {form}"),
    )
}

/// The clause that a line is for, and the categories that it lists, if any.
fn statement(stated: &str) -> Option<(&str, Option<Vec<&'static str>>)> {
    let (clause, what) = stated.split_once(": ")?;
    if clause.is_empty() || clause.contains(char::is_whitespace) {
        return None;
    }
    if what == ANY {
        return Some((clause, None));
    }
    let mut list = Vec::new();
    for name in what.strip_prefix(LISTED)?.split(SEPARATOR) {
        let category = CATEGORIES.into_iter().find(|known| *known == name)?;
        if list.contains(&category) {
            return None;
        }
        list.push(category);
    }
    Some((clause, Some(list)))
}

/// The lines for a generated clause.
#[implements("FR-064-AC-16")]
pub fn lines(clause: &str, conditions: &[Mapped<'_>]) -> String {
    let stated: Vec<String> = conditions
        .iter()
        .filter(|it| it.side == Side::Match && it.source == Source::Categories)
        .map(|it| {
            // Each once, also when the declared rule repeats one.
            let named = CATEGORIES
                .into_iter()
                .filter(|known| it.values.contains(known));
            format!("{LISTED}{}", named.collect::<Vec<_>>().join(SEPARATOR))
        })
        .collect();
    let line = |what: &str| format!("{MARK}{clause}: {what}\n");
    if stated.is_empty() {
        line(ANY)
    } else {
        stated.iter().map(|what| line(what)).collect()
    }
}
