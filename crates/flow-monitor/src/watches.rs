//! The `watches` lines of a rule file: which subject events a clause is about, by the
//! categories of an access or a write, or by the values of a reading.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use ix_trace_rs::implements;

use crate::CATEGORIES;
use crate::error::{Error, ErrorCode};
use crate::mapping::{Mapped, Side, Source};

const MARK: &str = "// watches ";
const WORD: &str = "watches";
const ANY: &str = "any category";
const LISTED: &str = "categories ";
const SEPARATOR: &str = "|";
const ANY_READING: &str = "any reading";
const READINGS_WITH: &str = "readings with ";
const AT_LEAST: &str = " at least ";
/// The member of a reading that is no value.
const KIND: &str = "kind";
/// The longest name of a value.
const MAX_NAME: usize = 64;
/// The largest integer that a value can have, and that every JSON reader keeps.
const MAX_INTEGER: i64 = 9_007_199_254_740_991;

/// Which subject events a clause has to check, as its `watches` lines state it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Watches(Lines);

/// The lines of one clause. All of them are about the same kind of event.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Lines {
    /// One list for each line with categories. `any category` asks for nothing.
    Categories(Vec<Vec<&'static str>>),
    /// One condition for each line with a value. `any reading` asks for nothing.
    Readings(Vec<AtLeast>),
}

/// The value `name` of a reading is not below `least`.
#[derive(Clone, Debug, PartialEq, Eq)]
struct AtLeast {
    name: String,
    least: i64,
}

impl Lines {
    /// Adds a further line. False when it is about the other kind of event.
    fn add(&mut self, line: Self) -> bool {
        match (self, line) {
            (Self::Categories(lists), Self::Categories(more)) => lists.extend(more),
            (Self::Readings(conditions), Self::Readings(more)) => conditions.extend(more),
            _ => return false,
        }
        true
    }
}

impl Watches {
    /// Whether the clause watches an access or a write with these categories. An empty
    /// text is no category. A clause about readings watches none.
    #[must_use]
    #[implements("FR-064-AC-17", "FR-067-AC-6")]
    pub fn is_watched(&self, categories: &[&str]) -> bool {
        match &self.0 {
            Lines::Categories(lists) => lists
                .iter()
                .all(|list| list.iter().any(|listed| categories.contains(listed))),
            Lines::Readings(_) => false,
        }
    }

    /// Whether the clause watches a reading. `integer` gives the integer that the
    /// reading has under a name, if it has one. A clause about categories watches none.
    #[must_use]
    #[implements("FR-067-AC-6")]
    pub fn is_reading_watched(&self, integer: impl Fn(&str) -> Option<i64>) -> bool {
        match &self.0 {
            Lines::Readings(conditions) => conditions
                .iter()
                .all(|it| integer(&it.name).is_some_and(|found| found >= it.least)),
            Lines::Categories(_) => false,
        }
    }

    /// Whether the lines are about readings, and not about accesses or writes. A tool
    /// has to refuse a rule about the other events before a session begins.
    #[must_use]
    #[implements("FR-067-AC-6")]
    pub const fn is_about_readings(&self) -> bool {
        matches!(self.0, Lines::Readings(_))
    }
}

/// Reads the `watches` lines for one clause out of the text of a rule file. `None`
/// when the file has no line for it: nobody can tell then what the clause has to
/// check.
///
/// # Errors
///
/// When a comment that begins with `watches` does not have the form of FR-064 or
/// FR-067, or when a clause has lines about categories and lines about readings, for
/// any clause.
#[implements("FR-064-AC-17", "FR-067-AC-6")]
pub fn watches(rule: &str, clause: &str) -> Result<Option<Watches>, Error> {
    let mut found: BTreeMap<&str, Lines> = BTreeMap::new();
    for (number, line) in (1..).zip(rule.lines()) {
        if !is_meant(line) {
            continue;
        }
        let (of, stated) = line
            .trim_start()
            .strip_prefix(MARK)
            .and_then(statement)
            .ok_or_else(|| malformed(number, line))?;
        match found.entry(of) {
            Entry::Vacant(first) => {
                first.insert(stated);
            }
            Entry::Occupied(mut lines) => {
                if !lines.get_mut().add(stated) {
                    return Err(Error::new(
                        ErrorCode::Watches,
                        format!(
                            "line {number} of the rule file, {line:?}, does not go with an earlier line for {of}: a clause is about readings or about categories, and not about both"
                        ),
                    ));
                }
            }
        }
    }
    Ok(found.remove(clause).map(Watches))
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
    let [any, with] = reading_watches_forms(clause);
    Error::new(
        ErrorCode::Watches,
        format!(
            "line {number} of the rule file, {line:?}, is no watches line, which is \"{}\", or \"{}\" with the categories that apply, or for a rule about readings \"{any}\", or \"{with}\"",
            written(clause, &[]),
            written(clause, &CATEGORIES),
        ),
    )
}

/// The two forms of the line for a clause about readings, for a person to complete:
/// every reading, and the readings with a value that is not below a limit.
#[must_use]
#[implements("FR-067-AC-6")]
pub fn reading_watches_forms(clause: &str) -> [String; 2] {
    [
        format!("{MARK}{clause}: {ANY_READING}"),
        format!("{MARK}{clause}: {READINGS_WITH}<value>{AT_LEAST}<integer>"),
    ]
}

/// The condition in a line about readings: `<value> at least <integer>`.
fn condition(stated: &str) -> Option<AtLeast> {
    let (name, limit) = stated.split_once(AT_LEAST)?;
    let is_name = name.len() <= MAX_NAME
        && name != KIND
        && name.starts_with(|first: char| first.is_ascii_lowercase())
        && name
            .chars()
            .all(|it| it.is_ascii_lowercase() || it.is_ascii_digit() || it == '_');
    let least: i64 = limit.parse().ok()?;
    // Only the one spelling that a value in an event can have.
    let is_plain = (-MAX_INTEGER..=MAX_INTEGER).contains(&least) && least.to_string() == limit;
    (is_name && is_plain).then(|| AtLeast {
        name: name.to_owned(),
        least,
    })
}

/// The clause that a line is for, and what the line states.
fn statement(stated: &str) -> Option<(&str, Lines)> {
    let (clause, what) = stated.split_once(": ")?;
    if clause.is_empty() || !clause.chars().all(is_of_name) {
        return None;
    }
    if what == ANY {
        return Some((clause, Lines::Categories(Vec::new())));
    }
    if what == ANY_READING {
        return Some((clause, Lines::Readings(Vec::new())));
    }
    if let Some(with) = what.strip_prefix(READINGS_WITH) {
        return Some((clause, Lines::Readings(vec![condition(with)?])));
    }
    let mut list = Vec::new();
    for name in what.strip_prefix(LISTED)?.split(SEPARATOR) {
        let category = CATEGORIES.into_iter().find(|known| *known == name)?;
        if list.contains(&category) {
            return None;
        }
        list.push(category);
    }
    Some((clause, Lines::Categories(vec![list])))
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
