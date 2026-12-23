//! Asks the model of FR-061 about the events that the reference reader read.

#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};

use agent_ix_flow_monitor::KINDS;
use agent_ix_monitoring_contracts::Verdict;

use crate::session_model::{self as model, Body, Counts};
use crate::support::session::{Asked, Contract, Kind, Line, Session, Time, Window, session};

/// The kind of an event that is neither a close nor a subject event.
const OTHER: u8 = u8::MAX;

/// The model reads times as units of one clock. It only compares them, so the
/// place of a time among all times of the session serves as its unit.
struct Clock(Vec<Time>);

impl Clock {
    fn new(lines: &[Line], more: &[&Time]) -> Self {
        let mut times: Vec<Time> = more.iter().map(|time| (*time).clone()).collect();
        for line in lines {
            if let Line::Event(event) = line {
                times.push(event.time.clone());
                times.extend(event.window.iter().map(|window| window.opened.clone()));
            }
        }
        times.sort();
        times.dedup();
        Self(times)
    }

    fn of(&self, time: &Time) -> i64 {
        self.0.binary_search(time).expect("a time of the session") as i64
    }
}

/// What the two answers have to agree on. `covered_until` is left out for a
/// stream with an event in no range, see [`same_session`].
#[derive(Debug, PartialEq, Eq)]
struct Answer {
    outcome: &'static str,
    reasons: BTreeSet<&'static str>,
    period: (i64, i64),
    covered_until: Option<i64>,
    windows: u64,
    events: Counts,
    subjects: Counts,
    gap_count: u64,
    violation_count: u64,
    gaps: Vec<(u64, u64)>,
    violations: Vec<(u64, u64)>,
    run: Vec<u64>,
}

fn kinds(contract: &Contract) -> BTreeSet<u8> {
    match contract {
        Contract::Access => BTreeSet::from([model::ACCESS]),
        Contract::Sink(kinds) => kinds.iter().copied().collect(),
        Contract::Reading => unreachable!("the model of FR-061 is of accesses and writes"),
    }
}

/// Every count of a close by kind, also of kinds that the rule is not about.
fn stated(window: &Window) -> BTreeMap<u8, u64> {
    let mut counts = window.subjects.clone();
    for (kind, name) in (1..).zip(KINDS) {
        if let Some(count) = window.writes[name].as_u64() {
            counts.insert(kind, count);
        }
    }
    counts
}

/// The session that the reference reader gives, when the model gives the same.
///
/// `verdict` answers for the numbers of a window, its close last. With `strict`, the two
/// must also agree on `covered_until` after an event that is in no range.
pub fn same_session(
    lines: &[Line],
    contract: &Contract,
    asked: Option<(Time, Time)>,
    ended: &Time,
    strict: bool,
    verdict: impl Fn(&[u64]) -> Verdict,
) -> Result<Session, String> {
    let more: Vec<&Time> = asked
        .iter()
        .flat_map(|(start, end)| [start, end])
        .chain([ended])
        .collect();
    let clock = Clock::new(lines, &more);
    let of_model: Vec<model::Line<&serde_json::Value>> = lines
        .iter()
        .map(|line| {
            let Line::Event(event) = line else {
                return model::Line::Refused;
            };
            let body = match (&event.window, event.kind) {
                (Some(window), _) => Body::Close {
                    opened: clock.of(&window.opened),
                    events: window.events,
                    stated: stated(window),
                },
                (None, Kind::Subject(kind)) => Body::Observed {
                    kind,
                    observation: &event.observation,
                },
                (None, _) => Body::Observed {
                    kind: OTHER,
                    observation: &event.observation,
                },
            };
            model::Line::Event(model::Event {
                sequence: event.number,
                time: clock.of(&event.time),
                body,
            })
        })
        .collect();

    let mut windows = Vec::new();
    let found = session(
        lines,
        asked
            .clone()
            .map(|(start, end)| Asked::new(start, end).expect("a period")),
        ended,
        |window| {
            let numbers: Vec<u64> = window.iter().map(|event| event.number).collect();
            let answer = verdict(&numbers);
            windows.push(numbers);
            answer
        },
    );

    let mut runs = windows.iter();
    let mut other_events = None;
    let expected = model::session(
        &of_model,
        &kinds(contract),
        asked
            .as_ref()
            .map(|(start, end)| (clock.of(start), clock.of(end))),
        clock.of(ended),
        |held| {
            // Both must run the rule on the same events. The number of the close is
            // known only to the reader, and `run` is compared below.
            let Some(run) = runs.next() else {
                return model::Verdict::Undecided;
            };
            let (close, events) = run.split_last().expect("the close");
            let numbers: Vec<u64> = held.iter().map(|event| event.sequence).collect();
            if numbers != events {
                other_events = Some(format!("window {close}: {numbers:?} and not {events:?}"));
            }
            match verdict(run) {
                Verdict::Holds => model::Verdict::Holds,
                Verdict::Undecided => model::Verdict::Undecided,
                Verdict::Refused => model::Verdict::Refused,
                Verdict::Violated { event_sequence } => model::Verdict::Violated(
                    event_sequence.and_then(|at| numbers.iter().position(|it| *it == at)),
                ),
            }
        },
    );
    if let Some(difference) = other_events {
        return Err(difference);
    }

    let first = |list: &[(u64, u64)]| list.iter().take(100).copied().collect::<Vec<_>>();
    let covered = strict || !expected.outside;
    let answers = [
        Answer {
            outcome: found.outcome,
            reasons: found.reasons.clone(),
            period: (clock.of(&found.period.0), clock.of(&found.period.1)),
            covered_until: covered.then(|| clock.of(&found.covered_until)),
            windows: found.windows as u64,
            events: Counts {
                expected: found.events.0,
                seen: found.events.1,
            },
            subjects: Counts {
                expected: found.subjects.0,
                seen: found.subjects.1,
            },
            gap_count: found.gaps.len() as u64,
            violation_count: found.violations.len() as u64,
            gaps: first(&found.gaps),
            violations: first(&found.violations),
            run: found.run.clone(),
        },
        Answer {
            outcome: expected.outcome.name(),
            reasons: expected.reasons,
            period: expected.period,
            covered_until: covered.then_some(expected.covered_until),
            windows: expected.windows,
            events: expected.events,
            subjects: expected.subjects,
            gap_count: expected.gap_count,
            violation_count: expected.violation_count,
            gaps: expected.gaps,
            violations: expected.violations,
            run: expected.run,
        },
    ];
    if answers[0] == answers[1] {
        return Ok(found);
    }
    Err(format!(
        "reader: {:#?}\nmodel: {:#?}",
        answers[0], answers[1]
    ))
}
