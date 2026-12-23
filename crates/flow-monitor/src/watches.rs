//! The `watches` lines of a rule file: which categories a clause is about.

use ix_trace_rs::implements;

use crate::CATEGORIES;
use crate::error::{Error, ErrorCode};
use crate::mapping::{Mapped, Side, Source};

const MARK: &str = "// watches ";
const WORD: &str = "watches";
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
/// When a comment that begins with `watches` does not have the form of FR-064, for any
/// clause.
#[implements("FR-064-AC-17")]
pub fn watches(rule: &str, clause: &str) -> Result<Option<Watches>, Error> {
    let mut found: Option<Watches> = None;
    for (number, line) in (1..).zip(rule.lines()) {
        if !is_meant(line) {
            continue;
        }
        let (of, list) = line
            .trim_start()
            .strip_prefix(MARK)
            .and_then(statement)
            .ok_or_else(|| malformed(number, line))?;
        if of == clause {
            let watches = found.get_or_insert(Watches { lists: Vec::new() });
            watches.lists.extend(list);
        }
    }
    Ok(found)
}

/// Whether a line is a comment whose first word is `watches`, in any spelling. One
/// that is nearly right must not be dropped: its condition would be missing.
fn is_meant(line: &str) -> bool {
    let Some(comment) = line.trim_start().strip_prefix("//") else {
        return false;
    };
    let comment = comment.trim_start_matches('/').trim_start();
    let word = comment
        .split(|character: char| !is_of_name(character))
        .next()
        .unwrap_or_default();
    word.eq_ignore_ascii_case(WORD)
}

/// Whether a clause name can have this character.
const fn is_of_name(character: char) -> bool {
    character.is_ascii_alphanumeric() || character == '_'
}

/// The one place that writes the line.
fn written(clause: &str, categories: &[&str]) -> String {
    if categories.is_empty() {
        format!("{MARK}{clause}: {ANY}")
    } else {
        format!("{MARK}{clause}: {LISTED}{}", categories.join(SEPARATOR))
    }
}

fn malformed(number: usize, line: &str) -> Error {
    let clause = "<clause>";
    Error::new(
        ErrorCode::Watches,
        format!(
            "line {number} of the rule file, {line:?}, is no watches line, which is \"{}\", or \"{}\" with the categories that apply",
            written(clause, &[]),
            written(clause, &CATEGORIES),
        ),
    )
}

/// The clause that a line is for, and the categories that it lists, if any.
fn statement(stated: &str) -> Option<(&str, Option<Vec<&'static str>>)> {
    let (clause, what) = stated.split_once(": ")?;
    if clause.is_empty() || !clause.chars().all(is_of_name) {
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

/// The `watches` line that states which categories a clause is about, without a line
/// break. No category stands for a clause that is about every subject event.
///
/// # Errors
///
/// When the clause has another character than ASCII letters, digits and `_`, or a
/// category is none of [`CATEGORIES`](crate::CATEGORIES).
#[implements("FR-064-AC-18")]
pub fn watches_line(clause: &str, categories: &[&str]) -> Result<String, Error> {
    let refused = |what: String| Error::new(ErrorCode::Watches, what);
    if clause.is_empty() || !clause.chars().all(is_of_name) {
        return Err(refused(format!("{clause:?} is no clause name")));
    }
    if let Some(unknown) = categories
        .iter()
        .find(|category| !CATEGORIES.contains(category))
    {
        return Err(refused(format!("{unknown:?} is no category")));
    }
    // Each once, also when a declared rule repeats one.
    let named: Vec<&str> = CATEGORIES
        .into_iter()
        .filter(|known| categories.contains(known))
        .collect();
    Ok(written(clause, &named))
}

/// The lines for a generated clause.
#[implements("FR-064-AC-16")]
pub fn lines(clause: &str, conditions: &[Mapped<'_>]) -> Result<String, Error> {
    let mut lines = conditions
        .iter()
        .filter(|it| it.side == Side::Match && it.source == Source::Categories)
        .map(|it| watches_line(clause, &it.values))
        .collect::<Result<Vec<_>, _>>()?;
    if lines.is_empty() {
        lines.push(watches_line(clause, &[])?);
    }
    Ok(lines.into_iter().map(|line| line + "\n").collect())
}
