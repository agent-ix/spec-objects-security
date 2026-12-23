//! The rules of the example streams, and what a session over each stream has to
//! report. The verdicts are those that `fsl monitor` gave. Nothing here evaluates
//! a rule.

/// The access-logging rule, `monitors/access_logging.fsl`.
pub const RULE: &str = include_str!("../../../spec_objects_security/monitors/access_logging.fsl");
/// The monitor request for [`RULE`], `monitors/request.json`.
pub const REQUEST: &str = include_str!("../../../spec_objects_security/monitors/request.json");
/// The release of `fsl` that gave the verdicts in [`EXAMPLES`], [`SINK_EXAMPLES`] and
/// [`READING_EXAMPLES`].
pub const FSL_VERSION: &str = "0.3.1";

/// A stream of numbered events, and what a session over it has to report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Example {
    /// Unique among the examples of all three events.
    pub name: &'static str,
    /// The source that the session reads. An event of another one is refused.
    pub source: &'static str,
    /// The text of the stream, one event on each line.
    pub stream: &'static str,
    /// The start and end of the period asked for.
    pub asked: Option<(&'static str, &'static str)>,
    /// One verdict for each window that the rule is run on, in the order of the
    /// windows, and no other.
    pub verdicts: &'static [WindowVerdict],
    /// What the session has to report.
    pub expected: Expected,
}

/// The verdict of the monitor on one window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowVerdict {
    /// The number of the window close.
    pub window_sequence: u64,
    /// The verdict.
    pub verdict: Verdict,
}

/// What the monitor says about one window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The rule holds.
    Holds,
    /// The rule does not hold.
    Violated {
        /// The number of the event that the monitor names, if it names one.
        event_sequence: Option<u64>,
    },
    /// The monitor ended without a verdict.
    Undecided,
    /// The monitor refused a line of the window and found no violation in it.
    Refused,
}

/// The members of a session result that follow from the events, the period and
/// the verdicts. Times are RFC 3339; compare them as instants.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Expected {
    /// As the result schema spells it.
    pub outcome: &'static str,
    /// As the result schema spells them. Compare them as a set.
    pub reasons: &'static [&'static str],
    /// `period.start` and `period.end`.
    pub period: (&'static str, &'static str),
    /// `covered_until`.
    pub covered_until: &'static str,
    /// `span.first_sequence`; none when there is no `span`.
    pub first_sequence: Option<u64>,
    /// `windows`.
    pub windows: u64,
    /// `events`.
    pub events: Counts,
    /// `subjects`.
    pub subjects: Counts,
    /// The first and last number of each gap, in order.
    pub gaps: &'static [(u64, u64)],
    /// The window and event number of each violation, in order.
    pub violations: &'static [(u64, u64)],
    /// `faults`. Empty for another event than a reading event.
    pub faults: &'static [&'static str],
}

/// What the window closes state, and what was received.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Counts {
    /// The number that the source states.
    pub expected: u64,
    /// The number received.
    pub seen: u64,
}

/// A time on the day of the examples.
macro_rules! at {
    ($of_day:literal) => {
        concat!("2026-03-02T", $of_day, "+01:00")
    };
}

mod readings;
mod sinks;
pub use readings::{READING_EXAMPLES, READING_REQUEST, READING_RULE};
pub use sinks::{SINK_EXAMPLES, SinkExample};

macro_rules! stream {
    ($name:literal) => {
        include_str!(concat!(
            "../../../tests/fixtures/monitoring/streams/",
            $name,
            ".jsonl"
        ))
    };
}

macro_rules! result {
    ($name:literal) => {
        include_str!(concat!(
            "../../../tests/fixtures/monitoring/results/",
            $name,
            ".json"
        ))
    };
}

/// The time at which every example session ends.
pub const ENDED: &str = at!("09:00:00");

const fn holds(window_sequence: u64) -> WindowVerdict {
    WindowVerdict {
        window_sequence,
        verdict: Verdict::Holds,
    }
}

const fn refused(window_sequence: u64) -> WindowVerdict {
    WindowVerdict {
        window_sequence,
        verdict: Verdict::Refused,
    }
}

const fn violated(window_sequence: u64, event_sequence: u64) -> WindowVerdict {
    WindowVerdict {
        window_sequence,
        verdict: Verdict::Violated {
            event_sequence: Some(event_sequence),
        },
    }
}

/// Two windows with one audited access each. Every other example states what
/// differs from it.
const COMPLETE: Example = Example {
    name: "complete",
    source: "ward-records",
    stream: stream!("complete"),
    asked: None,
    verdicts: &[holds(43), holds(46)],
    expected: PASS,
};

const PASS: Expected = Expected {
    outcome: "pass",
    reasons: &[],
    period: (at!("08:00:00"), at!("08:10:00")),
    covered_until: at!("08:10:00"),
    first_sequence: Some(41),
    windows: 2,
    events: Counts {
        expected: 4,
        seen: 4,
    },
    subjects: Counts {
        expected: 2,
        seen: 2,
    },
    gaps: &[],
    violations: &[],
    faults: &[],
};

const INCOMPLETE: Expected = Expected {
    outcome: "incomplete",
    ..PASS
};

const VIOLATION: Expected = Expected {
    outcome: "violation",
    violations: &[(46, 44)],
    ..PASS
};

/// Every example stream of access events, and some of them again with a period asked
/// for.
pub const EXAMPLES: &[Example] = &[
    COMPLETE,
    Example {
        name: "other-offset",
        stream: stream!("other-offset"),
        ..COMPLETE
    },
    Example {
        name: "duplicate",
        stream: stream!("duplicate"),
        ..COMPLETE
    },
    Example {
        name: "empty-window",
        stream: stream!("empty-window"),
        verdicts: &[holds(43), holds(46), holds(47)],
        expected: Expected {
            period: (at!("08:00:00"), at!("08:15:00")),
            covered_until: at!("08:15:00"),
            windows: 3,
            ..PASS
        },
        ..COMPLETE
    },
    Example {
        name: "confirmed-empty",
        stream: stream!("confirmed-empty"),
        verdicts: &[holds(46), holds(47)],
        expected: Expected {
            first_sequence: Some(46),
            outcome: "nothing_observed",
            reasons: &["no_subject_event"],
            period: (at!("08:05:00"), at!("08:15:00")),
            covered_until: at!("08:15:00"),
            events: Counts {
                expected: 0,
                seen: 0,
            },
            subjects: Counts {
                expected: 0,
                seen: 0,
            },
            ..PASS
        },
        ..COMPLETE
    },
    Example {
        name: "violation",
        stream: stream!("violation"),
        verdicts: &[holds(43), violated(46, 44)],
        expected: Expected {
            reasons: &["rule_violated"],
            ..VIOLATION
        },
        ..COMPLETE
    },
    // The audit 45 differs from the access 44 in the one member that the name says.
    Example {
        name: "audit-of-other-actor",
        stream: stream!("audit-of-other-actor"),
        verdicts: &[holds(43), violated(46, 44)],
        expected: Expected {
            reasons: &["rule_violated"],
            ..VIOLATION
        },
        ..COMPLETE
    },
    Example {
        name: "audit-of-other-item",
        stream: stream!("audit-of-other-item"),
        verdicts: &[holds(43), violated(46, 44)],
        expected: Expected {
            reasons: &["rule_violated"],
            ..VIOLATION
        },
        ..COMPLETE
    },
    Example {
        name: "audit-of-other-action",
        stream: stream!("audit-of-other-action"),
        verdicts: &[holds(43), violated(46, 44)],
        expected: Expected {
            reasons: &["rule_violated"],
            ..VIOLATION
        },
        ..COMPLETE
    },
    // The accesses 44 to 47 have no audit. None is of health data: they have no
    // category, or one of the three others.
    Example {
        name: "unwatched-categories",
        stream: stream!("unwatched-categories"),
        verdicts: &[holds(43), holds(48)],
        expected: Expected {
            events: Counts {
                expected: 6,
                seen: 6,
            },
            subjects: Counts {
                expected: 5,
                seen: 5,
            },
            ..PASS
        },
        ..COMPLETE
    },
    // Two accesses with different actions, and then the audit of each.
    Example {
        name: "two-open-accesses",
        stream: stream!("two-open-accesses"),
        verdicts: &[holds(43), holds(48)],
        expected: Expected {
            events: Counts {
                expected: 6,
                seen: 6,
            },
            subjects: Counts {
                expected: 3,
                seen: 3,
            },
            ..PASS
        },
        ..COMPLETE
    },
    // The audit 45 states the category of the item as well.
    Example {
        name: "audit-with-category",
        stream: stream!("audit-with-category"),
        ..COMPLETE
    },
    Example {
        name: "silent",
        stream: stream!("silent"),
        verdicts: &[],
        expected: Expected {
            first_sequence: None,
            reasons: &["no_window"],
            period: (at!("09:00:00"), at!("09:00:00")),
            covered_until: at!("09:00:00"),
            windows: 0,
            events: Counts {
                expected: 0,
                seen: 0,
            },
            subjects: Counts {
                expected: 0,
                seen: 0,
            },
            ..INCOMPLETE
        },
        ..COMPLETE
    },
    Example {
        name: "lost-event",
        stream: stream!("lost-event"),
        verdicts: &[holds(43)],
        expected: Expected {
            reasons: &["sequence_gap"],
            covered_until: at!("08:05:00"),
            events: Counts {
                expected: 4,
                seen: 3,
            },
            gaps: &[(45, 45)],
            ..INCOMPLETE
        },
        ..COMPLETE
    },
    Example {
        name: "lost-first-event",
        stream: stream!("lost-first-event"),
        verdicts: &[holds(46)],
        expected: Expected {
            reasons: &["sequence_gap"],
            covered_until: at!("08:00:00"),
            events: Counts {
                expected: 4,
                seen: 3,
            },
            subjects: Counts {
                expected: 2,
                seen: 1,
            },
            gaps: &[(41, 41)],
            ..INCOMPLETE
        },
        ..COMPLETE
    },
    Example {
        name: "lost-close",
        stream: stream!("lost-close"),
        verdicts: &[holds(46)],
        expected: Expected {
            first_sequence: Some(44),
            reasons: &["sequence_gap", "window_mismatch"],
            period: (at!("08:05:00"), at!("08:10:00")),
            windows: 1,
            events: Counts {
                expected: 2,
                seen: 2,
            },
            subjects: Counts {
                expected: 1,
                seen: 1,
            },
            gaps: &[(43, 43)],
            ..INCOMPLETE
        },
        ..COMPLETE
    },
    Example {
        name: "cut-window",
        stream: stream!("cut-window"),
        verdicts: &[holds(43)],
        expected: Expected {
            reasons: &["stream_cut"],
            period: (at!("08:00:00"), at!("08:06:31")),
            covered_until: at!("08:05:00"),
            windows: 1,
            events: Counts {
                expected: 2,
                seen: 2,
            },
            subjects: Counts {
                expected: 1,
                seen: 1,
            },
            ..INCOMPLETE
        },
        ..COMPLETE
    },
    Example {
        name: "no-close",
        stream: stream!("no-close"),
        verdicts: &[],
        expected: Expected {
            first_sequence: None,
            reasons: &["no_window", "stream_cut"],
            period: (at!("09:00:00"), at!("09:00:00")),
            covered_until: at!("09:00:00"),
            windows: 0,
            events: Counts {
                expected: 0,
                seen: 0,
            },
            subjects: Counts {
                expected: 0,
                seen: 0,
            },
            ..INCOMPLETE
        },
        ..COMPLETE
    },
    Example {
        name: "refused-last-close",
        stream: stream!("refused-last-close"),
        verdicts: &[holds(43)],
        expected: Expected {
            reasons: &["event_refused", "stream_cut"],
            period: (at!("08:00:00"), at!("08:06:31")),
            covered_until: at!("08:05:00"),
            windows: 1,
            events: Counts {
                expected: 2,
                seen: 2,
            },
            subjects: Counts {
                expected: 1,
                seen: 1,
            },
            ..INCOMPLETE
        },
        ..COMPLETE
    },
    Example {
        name: "reordered-pair",
        stream: stream!("reordered-pair"),
        verdicts: &[holds(43)],
        expected: Expected {
            reasons: &["sequence_conflict", "sequence_gap"],
            covered_until: at!("08:05:00"),
            events: Counts {
                expected: 4,
                seen: 3,
            },
            subjects: Counts {
                expected: 2,
                seen: 1,
            },
            gaps: &[(44, 44)],
            ..INCOMPLETE
        },
        ..COMPLETE
    },
    // The dropped event is the audit that would satisfy 41.
    Example {
        name: "number-used-twice",
        stream: stream!("number-used-twice"),
        verdicts: &[holds(46)],
        expected: Expected {
            reasons: &["sequence_conflict"],
            covered_until: at!("08:00:00"),
            ..INCOMPLETE
        },
        ..COMPLETE
    },
    Example {
        name: "damaged-line",
        stream: stream!("damaged-line"),
        verdicts: &[holds(46)],
        expected: Expected {
            reasons: &["event_refused", "sequence_gap"],
            covered_until: at!("08:00:00"),
            events: Counts {
                expected: 4,
                seen: 3,
            },
            gaps: &[(42, 42)],
            ..INCOMPLETE
        },
        ..COMPLETE
    },
    // The line of 42 has the member `sequence` twice.
    Example {
        name: "repeated-member",
        stream: stream!("repeated-member"),
        verdicts: &[holds(46)],
        expected: Expected {
            reasons: &["event_refused", "sequence_gap"],
            covered_until: at!("08:00:00"),
            events: Counts {
                expected: 4,
                seen: 3,
            },
            gaps: &[(42, 42)],
            ..INCOMPLETE
        },
        ..COMPLETE
    },
    // The time of 42 is on 30 February.
    Example {
        name: "impossible-date",
        stream: stream!("impossible-date"),
        verdicts: &[holds(46)],
        expected: Expected {
            reasons: &["event_refused", "sequence_gap"],
            covered_until: at!("08:00:00"),
            events: Counts {
                expected: 4,
                seen: 3,
            },
            gaps: &[(42, 42)],
            ..INCOMPLETE
        },
        ..COMPLETE
    },
    // The time of 42 has the second 60.
    Example {
        name: "second-60",
        stream: stream!("second-60"),
        verdicts: &[holds(46)],
        expected: Expected {
            reasons: &["event_refused", "sequence_gap"],
            covered_until: at!("08:00:00"),
            events: Counts {
                expected: 4,
                seen: 3,
            },
            gaps: &[(42, 42)],
            ..INCOMPLETE
        },
        ..COMPLETE
    },
    // The last close, 47, has the number of accesses `-0`.
    Example {
        name: "count-of-minus-zero",
        stream: stream!("count-of-minus-zero"),
        expected: Expected {
            reasons: &["event_refused"],
            ..INCOMPLETE
        },
        ..COMPLETE
    },
    // The number 41 is written as `41.0`.
    Example {
        name: "sequence-with-fraction",
        stream: stream!("sequence-with-fraction"),
        verdicts: &[holds(46)],
        expected: Expected {
            reasons: &["event_refused", "sequence_gap"],
            covered_until: at!("08:00:00"),
            events: Counts {
                expected: 4,
                seen: 3,
            },
            subjects: Counts {
                expected: 2,
                seen: 1,
            },
            gaps: &[(41, 41)],
            ..INCOMPLETE
        },
        ..COMPLETE
    },
    Example {
        name: "refused-close",
        stream: stream!("refused-close"),
        verdicts: &[holds(46)],
        expected: Expected {
            first_sequence: Some(44),
            reasons: &["event_refused", "sequence_gap", "window_mismatch"],
            period: (at!("08:05:00"), at!("08:10:00")),
            windows: 1,
            events: Counts {
                expected: 2,
                seen: 2,
            },
            subjects: Counts {
                expected: 1,
                seen: 1,
            },
            gaps: &[(43, 43)],
            ..INCOMPLETE
        },
        ..COMPLETE
    },
    // An empty line follows the last event.
    Example {
        name: "empty-line",
        stream: stream!("empty-line"),
        expected: Expected {
            reasons: &["event_refused"],
            ..INCOMPLETE
        },
        ..COMPLETE
    },
    // No event is received, so nothing is cut off.
    Example {
        name: "refused-only-close",
        stream: stream!("refused-only-close"),
        verdicts: &[],
        expected: Expected {
            first_sequence: None,
            reasons: &["event_refused", "no_window"],
            period: (at!("09:00:00"), at!("09:00:00")),
            covered_until: at!("09:00:00"),
            windows: 0,
            events: Counts {
                expected: 0,
                seen: 0,
            },
            subjects: Counts {
                expected: 0,
                seen: 0,
            },
            ..INCOMPLETE
        },
        ..COMPLETE
    },
    // The session begins with the event 44, so 43 is no gap.
    Example {
        name: "refused-first-close",
        stream: stream!("refused-first-close"),
        verdicts: &[holds(46)],
        expected: Expected {
            first_sequence: Some(44),
            reasons: &["event_refused"],
            period: (at!("08:05:00"), at!("08:10:00")),
            windows: 1,
            events: Counts {
                expected: 2,
                seen: 2,
            },
            subjects: Counts {
                expected: 1,
                seen: 1,
            },
            ..INCOMPLETE
        },
        ..COMPLETE
    },
    // The refused close 44 is that of a window without events.
    Example {
        name: "refused-empty-close",
        stream: stream!("refused-empty-close"),
        verdicts: &[holds(43)],
        expected: Expected {
            reasons: &["event_refused"],
            period: (at!("08:00:00"), at!("08:05:00")),
            covered_until: at!("08:05:00"),
            windows: 1,
            events: Counts {
                expected: 2,
                seen: 2,
            },
            subjects: Counts {
                expected: 1,
                seen: 1,
            },
            ..INCOMPLETE
        },
        ..COMPLETE
    },
    Example {
        name: "other-source",
        stream: stream!("other-source"),
        verdicts: &[holds(43)],
        expected: Expected {
            reasons: &["event_refused", "sequence_gap"],
            covered_until: at!("08:05:00"),
            events: Counts {
                expected: 4,
                seen: 3,
            },
            subjects: Counts {
                expected: 2,
                seen: 1,
            },
            gaps: &[(44, 44)],
            ..INCOMPLETE
        },
        ..COMPLETE
    },
    Example {
        name: "wrong-access-count",
        stream: stream!("wrong-access-count"),
        verdicts: &[holds(43)],
        expected: Expected {
            reasons: &["window_mismatch"],
            covered_until: at!("08:05:00"),
            subjects: Counts {
                expected: 3,
                seen: 2,
            },
            ..INCOMPLETE
        },
        ..COMPLETE
    },
    // The first event with the number stands, and its window was closed.
    Example {
        name: "conflict-after-close",
        stream: stream!("conflict-after-close"),
        expected: Expected {
            reasons: &["sequence_conflict"],
            ..INCOMPLETE
        },
        ..COMPLETE
    },
    Example {
        name: "skipped-number",
        stream: stream!("skipped-number"),
        verdicts: &[holds(43), holds(47)],
        expected: Expected {
            reasons: &["sequence_gap", "window_mismatch"],
            covered_until: at!("08:05:00"),
            gaps: &[(44, 44)],
            ..INCOMPLETE
        },
        ..COMPLETE
    },
    // One close, with the number 1, that counts an event before it.
    Example {
        name: "impossible-count",
        stream: stream!("impossible-count"),
        verdicts: &[],
        expected: Expected {
            first_sequence: Some(1),
            reasons: &["window_mismatch"],
            period: (at!("08:00:00"), at!("08:05:00")),
            covered_until: at!("08:00:00"),
            windows: 1,
            events: Counts {
                expected: 0,
                seen: 0,
            },
            subjects: Counts {
                expected: 0,
                seen: 0,
            },
            ..INCOMPLETE
        },
        ..COMPLETE
    },
    Example {
        name: "close-before-opened",
        stream: stream!("close-before-opened"),
        expected: Expected {
            reasons: &["window_mismatch"],
            period: (at!("08:00:00"), at!("08:04:00")),
            covered_until: at!("08:05:00"),
            ..INCOMPLETE
        },
        ..COMPLETE
    },
    Example {
        name: "understated-count",
        stream: stream!("understated-count"),
        verdicts: &[],
        expected: Expected {
            first_sequence: Some(42),
            reasons: &["window_mismatch"],
            period: (at!("08:00:00"), at!("08:05:00")),
            covered_until: at!("08:00:00"),
            windows: 1,
            events: Counts {
                expected: 1,
                seen: 1,
            },
            subjects: Counts {
                expected: 0,
                seen: 0,
            },
            ..INCOMPLETE
        },
        ..COMPLETE
    },
    Example {
        name: "oversized-count",
        stream: stream!("oversized-count"),
        verdicts: &[],
        expected: Expected {
            first_sequence: Some(1),
            reasons: &["window_mismatch"],
            period: (at!("08:00:00"), at!("08:05:00")),
            covered_until: at!("08:00:00"),
            windows: 1,
            events: Counts {
                expected: 0,
                seen: 0,
            },
            subjects: Counts {
                expected: 0,
                seen: 0,
            },
            ..INCOMPLETE
        },
        ..COMPLETE
    },
    Example {
        name: "count-over-earlier-close",
        stream: stream!("count-over-earlier-close"),
        verdicts: &[holds(43)],
        expected: Expected {
            reasons: &["window_mismatch"],
            covered_until: at!("08:05:00"),
            events: Counts {
                expected: 2,
                seen: 2,
            },
            subjects: Counts {
                expected: 1,
                seen: 1,
            },
            ..INCOMPLETE
        },
        ..COMPLETE
    },
    // The access 41 has no audit, and no close counts it.
    Example {
        name: "restart-inside-window",
        stream: stream!("restart-inside-window"),
        verdicts: &[],
        expected: Expected {
            first_sequence: Some(42),
            reasons: &["window_mismatch"],
            period: (at!("08:03:00"), at!("08:05:00")),
            covered_until: at!("08:03:00"),
            windows: 1,
            events: Counts {
                expected: 2,
                seen: 2,
            },
            subjects: Counts {
                expected: 1,
                seen: 1,
            },
            ..INCOMPLETE
        },
        ..COMPLETE
    },
    Example {
        name: "restart-between-windows",
        stream: stream!("restart-between-windows"),
        expected: Expected {
            reasons: &["window_mismatch"],
            covered_until: at!("08:05:00"),
            ..INCOMPLETE
        },
        ..COMPLETE
    },
    Example {
        name: "restart-with-jump",
        stream: stream!("restart-with-jump"),
        verdicts: &[holds(43), holds(1046)],
        expected: Expected {
            reasons: &["sequence_gap", "window_mismatch"],
            covered_until: at!("08:05:00"),
            gaps: &[(44, 1043)],
            ..INCOMPLETE
        },
        ..COMPLETE
    },
    Example {
        name: "violation-after-lost-close",
        stream: stream!("violation-after-lost-close"),
        verdicts: &[holds(40), violated(46, 44)],
        expected: Expected {
            first_sequence: Some(40),
            reasons: &["rule_violated", "sequence_gap", "window_mismatch"],
            period: (at!("07:55:00"), at!("08:10:00")),
            covered_until: at!("08:00:00"),
            events: Counts {
                expected: 2,
                seen: 2,
            },
            subjects: Counts {
                expected: 1,
                seen: 1,
            },
            gaps: &[(43, 43)],
            ..VIOLATION
        },
        ..COMPLETE
    },
    Example {
        name: "violation-after-restart",
        stream: stream!("violation-after-restart"),
        verdicts: &[holds(43), violated(46, 44)],
        expected: Expected {
            reasons: &["rule_violated", "window_mismatch"],
            covered_until: at!("08:05:00"),
            ..VIOLATION
        },
        ..COMPLETE
    },
    Example {
        name: "silent-asked",
        stream: stream!("silent"),
        asked: Some((at!("08:00:00"), at!("08:10:00"))),
        verdicts: &[],
        expected: Expected {
            first_sequence: None,
            reasons: &["no_window"],
            covered_until: at!("08:00:00"),
            windows: 0,
            events: Counts {
                expected: 0,
                seen: 0,
            },
            subjects: Counts {
                expected: 0,
                seen: 0,
            },
            ..INCOMPLETE
        },
        ..COMPLETE
    },
    // The session ends at the close 43. The violation is in the window after it.
    Example {
        name: "violation-after-period-asked",
        stream: stream!("violation"),
        asked: Some((at!("08:00:00"), at!("08:05:00"))),
        verdicts: &[holds(43)],
        expected: Expected {
            period: (at!("08:00:00"), at!("08:05:00")),
            covered_until: at!("08:05:00"),
            windows: 1,
            events: Counts {
                expected: 2,
                seen: 2,
            },
            subjects: Counts {
                expected: 1,
                seen: 1,
            },
            ..PASS
        },
        ..COMPLETE
    },
    Example {
        name: "complete-asked-exactly",
        asked: Some((at!("08:00:00"), at!("08:10:00"))),
        ..COMPLETE
    },
    Example {
        name: "complete-asked-for-less",
        asked: Some((at!("08:01:00"), at!("08:09:00"))),
        expected: Expected {
            period: (at!("08:01:00"), at!("08:09:00")),
            ..PASS
        },
        ..COMPLETE
    },
    Example {
        name: "complete-asked-from-earlier",
        asked: Some((at!("07:59:00"), at!("08:10:00"))),
        expected: Expected {
            reasons: &["stream_cut"],
            period: (at!("07:59:00"), at!("08:10:00")),
            covered_until: at!("07:59:00"),
            ..INCOMPLETE
        },
        ..COMPLETE
    },
    Example {
        name: "complete-asked-to-later",
        asked: Some((at!("08:00:00"), at!("08:10:01"))),
        expected: Expected {
            reasons: &["stream_cut"],
            period: (at!("08:00:00"), at!("08:10:01")),
            ..INCOMPLETE
        },
        ..COMPLETE
    },
    Example {
        name: "complete-asked-after-it",
        asked: Some((at!("08:11:00"), at!("08:20:00"))),
        expected: Expected {
            reasons: &["stream_cut"],
            period: (at!("08:11:00"), at!("08:20:00")),
            covered_until: at!("08:11:00"),
            ..INCOMPLETE
        },
        ..COMPLETE
    },
];

/// Results that the result schema accepts, by file name without `.json`.
pub const RESULTS_VALID: &[(&str, &str)] = &[
    ("incomplete", result!("valid/incomplete")),
    (
        "incomplete-no-window",
        result!("valid/incomplete-no-window"),
    ),
    ("incomplete-readings", result!("valid/incomplete-readings")),
    ("nothing-observed", result!("valid/nothing-observed")),
    ("pass", result!("valid/pass")),
    ("violation", result!("valid/violation")),
    (
        "violation-in-empty-window",
        result!("valid/violation-in-empty-window"),
    ),
    ("violation-not-ended", result!("valid/violation-not-ended")),
    (
        "violation-of-another-rule",
        result!("valid/violation-of-another-rule"),
    ),
    ("violation-with-gap", result!("valid/violation-with-gap")),
];

/// Results of version 1 that its schema accepts, by file name without `.json`: one for
/// each outcome, and one without a window. For a program that reads a stored one.
pub const RESULTS_V1: &[(&str, &str)] = &[
    ("incomplete", result!("v1/incomplete")),
    ("incomplete-no-window", result!("v1/incomplete-no-window")),
    ("nothing-observed", result!("v1/nothing-observed")),
    ("pass", result!("v1/pass")),
    ("violation", result!("v1/violation")),
];

/// Results that the result schema refuses, by file name without `.json`.
pub const RESULTS_REFUSED: &[(&str, &str)] = &[
    (
        "incomplete-with-gap-and-no-gap-reason",
        result!("refused/incomplete-with-gap-and-no-gap-reason"),
    ),
    (
        "incomplete-with-gap-reason-and-no-gap",
        result!("refused/incomplete-with-gap-reason-and-no-gap"),
    ),
    (
        "incomplete-with-no-window-and-another-reason",
        result!("refused/incomplete-with-no-window-and-another-reason"),
    ),
    (
        "incomplete-with-reason-of-nothing-observed",
        result!("refused/incomplete-with-reason-of-nothing-observed"),
    ),
    (
        "incomplete-with-reason-of-violation",
        result!("refused/incomplete-with-reason-of-violation"),
    ),
    (
        "incomplete-with-violation",
        result!("refused/incomplete-with-violation"),
    ),
    (
        "incomplete-with-window-and-no-window-reason",
        result!("refused/incomplete-with-window-and-no-window-reason"),
    ),
    (
        "incomplete-without-gap-range",
        result!("refused/incomplete-without-gap-range"),
    ),
    (
        "incomplete-without-reason",
        result!("refused/incomplete-without-reason"),
    ),
    (
        "nothing-observed-with-gap",
        result!("refused/nothing-observed-with-gap"),
    ),
    (
        "nothing-observed-with-subject-event",
        result!("refused/nothing-observed-with-subject-event"),
    ),
    (
        "nothing-observed-without-window",
        result!("refused/nothing-observed-without-window"),
    ),
    ("pass-with-gap", result!("refused/pass-with-gap")),
    ("pass-with-reason", result!("refused/pass-with-reason")),
    (
        "pass-with-violation",
        result!("refused/pass-with-violation"),
    ),
    ("pass-without-event", result!("refused/pass-without-event")),
    (
        "pass-without-subject-event",
        result!("refused/pass-without-subject-event"),
    ),
    (
        "pass-without-window",
        result!("refused/pass-without-window"),
    ),
    (
        "violation-without-count",
        result!("refused/violation-without-count"),
    ),
    (
        "violation-without-position",
        result!("refused/violation-without-position"),
    ),
    (
        "violation-without-rule-violated",
        result!("refused/violation-without-rule-violated"),
    ),
];
