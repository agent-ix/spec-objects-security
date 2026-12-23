//! A model of the session rules of FR-061 and of the access rule of FR-055.
//!
//! It is written from the text of the requirements and shares no code with the
//! reference reader, so that a comparison of the two can find a mistake in
//! either. It works on events and not on text: whoever writes the stream knows
//! which lines have to be refused, and says so with [`Line::Refused`].
//!
//! Times are whole units of one clock. Kinds are the numbers of the
//! observation. A window close is a [`Body::Close`], whatever its number is.

#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};

/// The longest list of gaps or violations that a result holds.
const LISTED: usize = 100;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event<O> {
    pub sequence: u64,
    pub time: i64,
    pub body: Body<O>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Body<O> {
    /// Any event that is no window close.
    Observed { kind: u8, observation: O },
    /// A window close. `stated` is the count that the source gives for a kind; a
    /// kind that is not in it is stated as 0.
    Close {
        opened: i64,
        events: u64,
        stated: BTreeMap<u8, u64>,
    },
}

/// One line of the input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Line<O> {
    Event(Event<O>),
    /// A line that is damaged, breaks the schema or names another source.
    Refused,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Holds,
    /// The rule does not hold. The number is the index of the event that the
    /// monitor names among the events of the window; none stands for the close.
    Violated(Option<usize>),
    Undecided,
    /// The monitor refused a line of the window and found no violation in it.
    Refused,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Pass,
    NothingObserved,
    Violation,
    Incomplete,
}

impl Outcome {
    pub fn name(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::NothingObserved => "nothing_observed",
            Self::Violation => "violation",
            Self::Incomplete => "incomplete",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Counts {
    pub expected: u64,
    pub seen: u64,
}

/// What FR-061 says about one session, apart from the names of the rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pub outcome: Outcome,
    pub reasons: BTreeSet<&'static str>,
    pub period: (i64, i64),
    pub covered_until: i64,
    pub windows: u64,
    pub events: Counts,
    pub subjects: Counts,
    pub gap_count: u64,
    pub gaps: Vec<(u64, u64)>,
    pub violation_count: u64,
    /// `window_sequence` and `event_sequence`.
    pub violations: Vec<(u64, u64)>,
    /// The number of the close of each window that the rule is run on.
    pub run: Vec<u64>,
    /// Whether an event received before the last close is in no range.
    pub outside: bool,
}

/// The windows of a stream and what the rule may be asked about them.
struct Window<'a, O> {
    close: &'a Event<O>,
    opened: i64,
    /// First number of the range and the number of the close. None: no range.
    range: Option<(u64, u64)>,
    held: Vec<&'a Event<O>>,
    complete: bool,
    counts_agree: bool,
    follows_close_before: bool,
    stated: u64,
}

/// The session of `lines` for a rule about the kinds `subjects`.
///
/// `verdict` answers for the events of a window in the order of their numbers,
/// without the close. `ended` is the time at which the session ended.
pub fn session<O: PartialEq>(
    lines: &[Line<O>],
    subjects: &BTreeSet<u8>,
    asked: Option<(i64, i64)>,
    ended: i64,
    mut verdict: impl FnMut(&[&Event<O>]) -> Verdict,
) -> Session {
    let mut reasons = BTreeSet::new();

    // What the consumer counts as received.
    let mut received: Vec<&Event<O>> = Vec::new();
    // The number of a conflicting event, and how many events were received before it.
    let mut conflicts: Vec<(u64, usize)> = Vec::new();
    for line in lines {
        let Line::Event(event) = line else {
            reasons.insert("event_refused");
            continue;
        };
        if received.contains(&event) {
            continue;
        }
        if received
            .last()
            .is_some_and(|last| event.sequence <= last.sequence)
        {
            reasons.insert("sequence_conflict");
            conflicts.push((event.sequence, received.len()));
            continue;
        }
        received.push(event);
        let closes = matches!(event.body, Body::Close { .. });
        if closes && asked.is_some_and(|(_, end)| event.time >= end) {
            break;
        }
    }

    let is_close = |event: &Event<O>| matches!(event.body, Body::Close { .. });
    let number_of = |number: u64| received.iter().find(|event| event.sequence == number);

    // The range of each window.
    let mut windows: Vec<Window<O>> = Vec::new();
    for close in &received {
        let Body::Close {
            opened,
            events,
            stated,
        } = &close.body
        else {
            continue;
        };
        let before = windows.last().map(|window| window.close);
        let range = close
            .sequence
            .checked_sub(*events)
            .filter(|first| *first >= 1)
            .filter(|first| before.is_none_or(|before| *first > before.sequence))
            .map(|first| (first, close.sequence));
        let held: Vec<&Event<O>> = range.map_or_else(Vec::new, |(first, end)| {
            received
                .iter()
                .filter(|event| (first..end).contains(&event.sequence))
                .copied()
                .collect()
        });
        let count = |kind: u8| {
            held.iter()
                .filter(|event| matches!(event.body, Body::Observed { kind: k, .. } if k == kind))
                .count() as u64
        };
        let says = |kind: u8| stated.get(&kind).copied().unwrap_or(0);
        windows.push(Window {
            close,
            opened: *opened,
            range,
            complete: held.len() as u64 == *events,
            counts_agree: subjects.iter().all(|kind| count(*kind) == says(*kind)),
            follows_close_before: before.is_none_or(|before| {
                *opened == before.time
                    && range.is_some_and(|(first, _)| first == before.sequence + 1)
            }),
            stated: subjects.iter().map(|kind| says(*kind)).sum(),
            held,
        });
    }

    // Gaps between the first number of the session and the last one received.
    let mut gaps: Vec<(u64, u64)> = Vec::new();
    if let Some(first) = received.first() {
        let mut next = match windows.first().and_then(|window| window.range) {
            Some((begin, _)) => begin.min(first.sequence),
            None => first.sequence,
        };
        for event in &received {
            if event.sequence > next {
                gaps.push((next, event.sequence - 1));
            }
            next = event.sequence + 1;
        }
    }
    if !gaps.is_empty() {
        reasons.insert("sequence_gap");
    }

    // Which windows disagree, which are run, and which are covered.
    let mut run = Vec::new();
    let mut violations = Vec::new();
    let mut covered = Vec::new();
    for window in &windows {
        let mismatch = window.range.is_none()
            || (window.complete && !window.counts_agree)
            || !window.follows_close_before
            || window.close.time < window.opened;
        if mismatch {
            reasons.insert("window_mismatch");
        }
        let may_run = window.range.is_some_and(|(first, end)| {
            let arrived = received
                .iter()
                .position(|event| event.sequence == end)
                .expect("the close was received");
            window.complete
                && window.counts_agree
                && number_of(first - 1).is_none_or(|event| is_close(event))
                && !conflicts
                    .iter()
                    .any(|(number, at)| (first..end).contains(number) && *at <= arrived)
        });
        let mut decided = false;
        if may_run {
            run.push(window.close.sequence);
            match verdict(&window.held) {
                Verdict::Holds => decided = true,
                Verdict::Violated(at) => {
                    decided = true;
                    let named = at.map_or(window.close, |at| window.held[at]);
                    violations.push((window.close.sequence, named.sequence));
                }
                Verdict::Undecided => {
                    reasons.insert("verdict_undecided");
                }
                Verdict::Refused => {
                    reasons.insert("monitor_failed");
                }
            }
        }
        covered.push(decided && !mismatch);
    }

    let mut outside = false;
    let last_close = windows.last().map(|window| window.close);
    if let Some(last) = last_close {
        let in_a_range = |number: u64| {
            windows
                .iter()
                .filter_map(|window| window.range)
                .any(|(first, end)| (first..end).contains(&number))
        };
        // The window after such an event gives the mismatch, so it is not covered.
        for event in &received {
            if is_close(event) || event.sequence > last.sequence || in_a_range(event.sequence) {
                continue;
            }
            outside = true;
            reasons.insert("window_mismatch");
            let after = windows
                .iter()
                .position(|window| window.close.sequence > event.sequence)
                .expect("the last close is after the event");
            covered[after] = false;
        }
    } else {
        reasons.insert("no_window");
    }

    let period = asked.unwrap_or_else(|| match (windows.first(), last_close, received.last()) {
        (Some(first), Some(close), Some(last)) => {
            (first.opened, first.opened.max(close.time).max(last.time))
        }
        _ => (ended, ended),
    });
    if let Some(last) = received.last() {
        let reaches = windows
            .first()
            .is_some_and(|first| first.opened <= period.0)
            && last_close.is_some_and(|close| close.time >= period.1);
        if !is_close(last) || !reaches {
            reasons.insert("stream_cut");
        }
    }
    let covered_until = windows
        .iter()
        .zip(&covered)
        .take_while(|(_, covered)| **covered)
        .last()
        .map(|(window, _)| window.close.time)
        .filter(|time| windows[0].opened <= period.0 && *time >= period.0)
        .unwrap_or(period.0);

    let with_range = || windows.iter().filter(|window| window.range.is_some());
    let events = Counts {
        expected: with_range()
            .map(|window| match window.close.body {
                Body::Close { events, .. } => events,
                Body::Observed { .. } => 0,
            })
            .sum(),
        seen: with_range().map(|window| window.held.len() as u64).sum(),
    };
    let is_subject = |event: &&&Event<O>| match event.body {
        Body::Observed { kind, .. } => subjects.contains(&kind),
        Body::Close { .. } => false,
    };
    let subject_counts = Counts {
        expected: with_range().map(|window| window.stated).sum(),
        seen: with_range()
            .map(|window| window.held.iter().filter(is_subject).count() as u64)
            .sum(),
    };

    let outcome = if !violations.is_empty() {
        reasons.insert("rule_violated");
        Outcome::Violation
    } else if !reasons.is_empty() {
        Outcome::Incomplete
    } else if subject_counts.expected == 0 && subject_counts.seen == 0 {
        reasons.insert("no_subject_event");
        Outcome::NothingObserved
    } else {
        Outcome::Pass
    };

    Session {
        outcome,
        reasons,
        period,
        covered_until,
        windows: windows.len() as u64,
        events,
        subjects: subject_counts,
        gap_count: gaps.len() as u64,
        gaps: gaps.into_iter().take(LISTED).collect(),
        violation_count: violations.len() as u64,
        violations: violations.into_iter().take(LISTED).collect(),
        run,
        outside,
    }
}

/// The access observation of FR-055, without its kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Access {
    pub actor: String,
    pub item: String,
    pub action: String,
    pub classification: String,
}

pub const ACCESS: u8 = 0;
pub const AUDIT: u8 = 1;

/// The access rule of FR-055 over the events before one window close: the index
/// of the first watched access that no later audit with the same actor, item and
/// action follows.
pub fn unaudited(window: &[(u8, &Access)]) -> Option<usize> {
    window.iter().enumerate().position(|(at, (kind, access))| {
        *kind == ACCESS
            && access.classification == "health"
            && !window[at + 1..].iter().any(|(kind, audit)| {
                *kind == AUDIT
                    && audit.actor == access.actor
                    && audit.item == access.item
                    && audit.action == access.action
            })
    })
}

/// Whether the premise of the access rule comes true: a watched access.
pub fn has_watched_access(window: &[(u8, &Access)]) -> bool {
    window
        .iter()
        .any(|(kind, access)| *kind == ACCESS && access.classification == "health")
}
