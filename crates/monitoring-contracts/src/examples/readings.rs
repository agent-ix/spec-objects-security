//! The examples of reading events. All of them are run on one rule about a cold store.

use super::{Counts, Example, Expected, holds, refused, violated};

macro_rules! rule_file {
    ($file:literal) => {
        include_str!(concat!(
            "../../../../tests/fixtures/monitoring/reading-rule/",
            $file
        ))
    };
}

macro_rules! stream {
    ($name:literal) => {
        include_str!(concat!(
            "../../../../tests/fixtures/monitoring/reading-streams/",
            $name,
            ".jsonl"
        ))
    };
}

/// The rule of [`READING_EXAMPLES`]: the alarm is on in each reading at 8 degrees or
/// warmer.
pub const READING_RULE: &str = rule_file!("rule.fsl");
/// The monitor request for [`READING_RULE`].
pub const READING_REQUEST: &str = rule_file!("request.json");

/// A window with two readings and one with one reading. Two of the three are at 8
/// degrees or warmer, and have the alarm on. Every other example states what differs
/// from it.
const WARM: Example = Example {
    name: "alarm-when-warm",
    source: "cold-store-2",
    stream: stream!("alarm-when-warm"),
    asked: None,
    verdicts: &[holds(9), holds(11)],
    expected: PASS,
};

const PASS: Expected = Expected {
    outcome: "pass",
    reasons: &[],
    period: (at!("08:00:00"), at!("08:10:00")),
    covered_until: at!("08:10:00"),
    first_sequence: Some(7),
    windows: 2,
    events: counts(3, 3),
    subjects: counts(3, 3),
    gaps: &[],
    violations: &[],
    faults: &[],
};

const INCOMPLETE: Expected = Expected {
    outcome: "incomplete",
    ..PASS
};

/// The recording ended with faults that are about no single reading.
const CUT: Expected = Expected {
    reasons: &["stream_cut"],
    covered_until: at!("08:05:00"),
    period: (at!("08:00:00"), at!("08:11:00")),
    ..INCOMPLETE
};

const fn counts(expected: u64, seen: u64) -> Counts {
    Counts { expected, seen }
}

/// Every example stream of reading events.
pub const READING_EXAMPLES: &[Example] = &[
    WARM,
    // No reading is at 8 degrees or warmer, so the rule had nothing to check.
    Example {
        name: "never-warm",
        stream: stream!("never-warm"),
        ..WARM
    },
    // The reading 10 is at 8 degrees and has the alarm off.
    Example {
        name: "no-alarm",
        stream: stream!("no-alarm"),
        verdicts: &[holds(9), violated(11, 10)],
        expected: Expected {
            outcome: "violation",
            reasons: &["rule_violated"],
            violations: &[(11, 10)],
            ..PASS
        },
        ..WARM
    },
    Example {
        name: "no-reading",
        stream: stream!("no-reading"),
        verdicts: &[holds(7), holds(8)],
        expected: Expected {
            outcome: "nothing_observed",
            reasons: &["no_subject_event"],
            events: counts(0, 0),
            subjects: counts(0, 0),
            ..PASS
        },
        ..WARM
    },
    Example {
        name: "lost-reading",
        stream: stream!("lost-reading"),
        verdicts: &[holds(11)],
        expected: Expected {
            reasons: &["sequence_gap"],
            covered_until: at!("08:00:00"),
            events: counts(3, 2),
            subjects: counts(3, 2),
            gaps: &[(8, 8)],
            ..INCOMPLETE
        },
        ..WARM
    },
    // The reading 8 has no temperature, so the monitor refuses it.
    Example {
        name: "missing-value",
        stream: stream!("missing-value"),
        verdicts: &[refused(9), holds(11)],
        expected: Expected {
            reasons: &["monitor_failed"],
            covered_until: at!("08:00:00"),
            ..INCOMPLETE
        },
        ..WARM
    },
    // The fault 10 is about a reading of the window before it.
    Example {
        name: "late-reading",
        stream: stream!("late-reading"),
        verdicts: &[holds(9), holds(12)],
        expected: Expected {
            reasons: &["window_mismatch"],
            covered_until: at!("08:00:00"),
            faults: &["late"],
            ..INCOMPLETE
        },
        ..WARM
    },
    // The reading 11 follows the fault 10, and has the alarm off.
    Example {
        name: "no-alarm-after-fault",
        stream: stream!("no-alarm-after-fault"),
        verdicts: &[holds(9), violated(12, 11)],
        expected: Expected {
            outcome: "violation",
            reasons: &["rule_violated", "window_mismatch"],
            covered_until: at!("08:00:00"),
            violations: &[(12, 11)],
            faults: &["refused"],
            ..PASS
        },
        ..WARM
    },
    Example {
        name: "fault-first",
        stream: stream!("fault-first"),
        verdicts: &[holds(10)],
        expected: Expected {
            reasons: &["window_mismatch"],
            period: (at!("08:00:00"), at!("08:05:00")),
            covered_until: at!("08:00:00"),
            first_sequence: Some(8),
            windows: 1,
            events: counts(2, 2),
            subjects: counts(2, 2),
            faults: &["unclear"],
            ..INCOMPLETE
        },
        ..WARM
    },
    // The window close 9 counts the fault 8 as an event of its window. The window is
    // not run, although the reading 7 in it has the alarm off at 9 degrees.
    Example {
        name: "fault-in-window",
        stream: stream!("fault-in-window"),
        verdicts: &[holds(11)],
        expected: Expected {
            reasons: &["window_mismatch"],
            covered_until: at!("08:00:00"),
            events: counts(3, 2),
            subjects: counts(2, 2),
            faults: &["repeated"],
            ..INCOMPLETE
        },
        ..WARM
    },
    Example {
        name: "cancelled",
        stream: stream!("cancelled"),
        expected: Expected {
            faults: &["cancelled"],
            ..CUT
        },
        ..WARM
    },
    Example {
        name: "several-faults",
        stream: stream!("several-faults"),
        expected: Expected {
            faults: &["limit", "no_end", "out_of_order"],
            ..CUT
        },
        ..WARM
    },
    // The fault 12 is about the last reading, and the recording ended as it should.
    Example {
        name: "late-last-reading",
        stream: stream!("late-last-reading"),
        verdicts: &[holds(9), holds(11), holds(13)],
        expected: Expected {
            reasons: &["window_mismatch"],
            windows: 3,
            covered_until: at!("08:05:00"),
            faults: &["late"],
            ..INCOMPLETE
        },
        ..WARM
    },
    Example {
        name: "killed-before-reading",
        stream: stream!("killed-before-reading"),
        verdicts: &[holds(7)],
        expected: Expected {
            period: (at!("08:00:00"), at!("08:00:00")),
            covered_until: at!("08:00:00"),
            windows: 1,
            events: counts(0, 0),
            subjects: counts(0, 0),
            faults: &["killed"],
            ..CUT
        },
        ..WARM
    },
    Example {
        name: "only-fault",
        stream: stream!("only-fault"),
        verdicts: &[],
        expected: Expected {
            reasons: &["no_window", "stream_cut"],
            period: (at!("09:00:00"), at!("09:00:00")),
            covered_until: at!("09:00:00"),
            first_sequence: None,
            windows: 0,
            events: counts(0, 0),
            subjects: counts(0, 0),
            faults: &["killed"],
            ..CUT
        },
        ..WARM
    },
];
