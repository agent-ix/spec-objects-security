//! The examples of sink events, each with the generated rule that it is run on.

use super::{Counts, Example, Expected, WindowVerdict, holds, violated};

macro_rules! stream {
    ($name:literal) => {
        include_str!(concat!(
            "../../../../tests/fixtures/monitoring/sink-streams/",
            $name,
            ".jsonl"
        ))
    };
}

macro_rules! rule_file {
    ($rule:literal, $file:literal) => {
        include_str!(concat!(
            "../../../../tests/fixtures/flow-monitor/rules/",
            $rule,
            "/",
            $file
        ))
    };
}

/// A stream of numbered sink events with the rule it is run on, and what a session
/// over it has to report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SinkExample {
    /// The stream and the session to expect.
    pub example: Example,
    /// The text of the generated rule file.
    pub rule: &'static str,
    /// The text of the monitor request for [`rule`](Self::rule).
    pub request: &'static str,
}

/// Two windows with a covered prompt and a covered tool call, and a write to a
/// screen, under the prompt rule. Every other example of that rule states what
/// differs from it.
const COVERED: SinkExample = SinkExample {
    example: Example {
        name: "covered-write",
        source: "ward-app",
        stream: stream!("covered-write"),
        asked: None,
        verdicts: &[holds(13), holds(15)],
        expected: PASS,
    },
    rule: rule_file!("health-in-llm-prompt-or-tool-call", "rule.fsl"),
    request: rule_file!("health-in-llm-prompt-or-tool-call", "request.json"),
};

const PASS: Expected = Expected {
    outcome: "pass",
    reasons: &[],
    period: (at!("08:00:00"), at!("08:10:00")),
    covered_until: at!("08:10:00"),
    first_sequence: Some(11),
    windows: 2,
    events: same(3),
    subjects: same(2),
    gaps: &[],
    violations: &[],
    faults: &[],
};

/// The event 14 is refused.
const REFUSED: Expected = Expected {
    outcome: "incomplete",
    reasons: &["event_refused", "sequence_gap"],
    covered_until: at!("08:05:00"),
    events: Counts {
        expected: 3,
        seen: 2,
    },
    subjects: Counts {
        expected: 2,
        seen: 1,
    },
    gaps: &[(14, 14)],
    ..PASS
};

/// One window with one write to a screen, under the purpose rule.
const TREATMENT: SinkExample = SinkExample {
    example: Example {
        name: "screen-for-treatment",
        stream: stream!("screen-for-treatment"),
        verdicts: &[holds(12)],
        expected: ONE_WINDOW,
        ..COVERED.example
    },
    rule: rule_file!("health-display-for-treatment-only", "rule.fsl"),
    request: rule_file!("health-display-for-treatment-only", "request.json"),
};

const ONE_WINDOW: Expected = Expected {
    period: (at!("08:00:00"), at!("08:05:00")),
    covered_until: at!("08:05:00"),
    windows: 1,
    events: same(1),
    subjects: same(1),
    ..PASS
};

const HELD_12: &[WindowVerdict] = &[holds(12)];
const DENIED_11: &[WindowVerdict] = &[violated(12, 11)];

/// One window with one write under the prompt rule.
const fn one_prompt(name: &'static str, stream: &'static str) -> Example {
    Example {
        name,
        stream,
        verdicts: HELD_12,
        expected: ONE_WINDOW,
        ..COVERED.example
    }
}

/// The write 11 of an example with one window is denied.
const fn denied(example: Example) -> Example {
    Example {
        verdicts: DENIED_11,
        expected: Expected {
            outcome: "violation",
            reasons: &["rule_violated"],
            violations: &[(12, 11)],
            ..example.expected
        },
        ..example
    }
}

/// The write 11 of an example with one window has no kind that the rule names.
const fn of_other_kind(example: Example) -> Example {
    Example {
        expected: Expected {
            outcome: "nothing_observed",
            reasons: &["no_subject_event"],
            subjects: same(0),
            ..example.expected
        },
        ..example
    }
}

const fn under_the_purpose_rule(example: Example) -> SinkExample {
    SinkExample {
        example,
        ..TREATMENT
    }
}

const fn same(count: u64) -> Counts {
    Counts {
        expected: count,
        seen: count,
    }
}

const fn under_the_prompt_rule(example: Example) -> SinkExample {
    SinkExample { example, ..COVERED }
}

/// Every example stream of sink events.
pub const SINK_EXAMPLES: &[SinkExample] = &[
    COVERED,
    under_the_prompt_rule(Example {
        name: "uncovered-write",
        stream: stream!("uncovered-write"),
        verdicts: &[holds(13), violated(15, 14)],
        expected: Expected {
            outcome: "violation",
            reasons: &["rule_violated"],
            violations: &[(15, 14)],
            ..PASS
        },
        ..COVERED.example
    }),
    // Health data goes to a log and to two screens.
    under_the_prompt_rule(Example {
        name: "other-kinds",
        stream: stream!("other-kinds"),
        expected: Expected {
            outcome: "nothing_observed",
            reasons: &["no_subject_event"],
            subjects: same(0),
            ..PASS
        },
        ..COVERED.example
    }),
    under_the_prompt_rule(Example {
        name: "unknown-kind",
        stream: stream!("unknown-kind"),
        verdicts: &[holds(13)],
        expected: REFUSED,
        ..COVERED.example
    }),
    under_the_prompt_rule(Example {
        name: "no-categories",
        stream: stream!("no-categories"),
        verdicts: &[holds(13)],
        expected: REFUSED,
        ..COVERED.example
    }),
    under_the_prompt_rule(Example {
        name: "no-provider",
        stream: stream!("no-provider"),
        verdicts: &[holds(13)],
        expected: REFUSED,
        ..COVERED.example
    }),
    under_the_prompt_rule(Example {
        name: "write-without-close",
        stream: stream!("write-without-close"),
        verdicts: &[holds(13)],
        expected: Expected {
            outcome: "incomplete",
            reasons: &["stream_cut"],
            period: (at!("08:00:00"), at!("08:06:30")),
            covered_until: at!("08:05:00"),
            windows: 1,
            events: same(2),
            subjects: same(1),
            ..PASS
        },
        ..COVERED.example
    }),
    // The close 15 states two tool calls.
    under_the_prompt_rule(Example {
        name: "subject-count-off",
        stream: stream!("subject-count-off"),
        verdicts: &[holds(13)],
        expected: Expected {
            outcome: "incomplete",
            reasons: &["window_mismatch"],
            covered_until: at!("08:05:00"),
            subjects: Counts {
                expected: 3,
                seen: 2,
            },
            ..PASS
        },
        ..COVERED.example
    }),
    // The close 13 states the prompt 11 as a tool call. The totals are equal.
    under_the_prompt_rule(Example {
        name: "swapped-kinds",
        stream: stream!("swapped-kinds"),
        verdicts: &[holds(15)],
        expected: Expected {
            outcome: "incomplete",
            reasons: &["window_mismatch"],
            covered_until: at!("08:00:00"),
            ..PASS
        },
        ..COVERED.example
    }),
    // The close 13 states two screens. The rule is not about screens.
    under_the_prompt_rule(Example {
        name: "other-count-off",
        stream: stream!("other-count-off"),
        ..COVERED.example
    }),
    // Each example from here to the purpose rule turns on one condition of the prompt
    // rule. This write is denied: health data, and no agreement with the provider.
    under_the_prompt_rule(denied(one_prompt(
        "uncovered-prompt",
        stream!("uncovered-prompt"),
    ))),
    // The model does not have the sink, so only the event says what it is.
    under_the_prompt_rule(denied(one_prompt(
        "prompt-at-unknown-sink",
        stream!("prompt-at-unknown-sink"),
    ))),
    under_the_prompt_rule(denied(one_prompt(
        "tool-call-at-unknown-sink",
        stream!("tool-call-at-unknown-sink"),
    ))),
    // The event calls the write a log. The model says that the sink is a prompt.
    under_the_prompt_rule(denied(of_other_kind(one_prompt(
        "prompt-sent-as-log",
        stream!("prompt-sent-as-log"),
    )))),
    under_the_prompt_rule(denied(of_other_kind(one_prompt(
        "tool-call-sent-as-log",
        stream!("tool-call-sent-as-log"),
    )))),
    // A log in the event and in the model.
    under_the_prompt_rule(of_other_kind(one_prompt(
        "uncovered-log",
        stream!("uncovered-log"),
    ))),
    // The data has each category except health.
    under_the_prompt_rule(one_prompt(
        "prompt-without-health",
        stream!("prompt-without-health"),
    )),
    // The agreement at the sink is with another provider.
    under_the_prompt_rule(denied(one_prompt(
        "prompt-to-other-provider",
        stream!("prompt-to-other-provider"),
    ))),
    // The agreement with the provider is at another sink.
    under_the_prompt_rule(denied(one_prompt(
        "prompt-to-provider-of-other-sink",
        stream!("prompt-to-provider-of-other-sink"),
    ))),
    // The event states that there is no processor, and the model has one.
    under_the_prompt_rule(denied(one_prompt(
        "prompt-called-without-processor",
        stream!("prompt-called-without-processor"),
    ))),
    // No agreement is needed.
    under_the_prompt_rule(one_prompt(
        "prompt-without-processor",
        stream!("prompt-without-processor"),
    )),
    // A control with the safeguard protects the sink.
    under_the_prompt_rule(one_prompt(
        "pseudonymized-prompt",
        stream!("pseudonymized-prompt"),
    )),
    under_the_prompt_rule(one_prompt(
        "anonymized-prompt",
        stream!("anonymized-prompt"),
    )),
    TREATMENT,
    SinkExample {
        example: Example {
            name: "screen-for-invoicing",
            stream: stream!("screen-for-invoicing"),
            verdicts: &[violated(12, 11)],
            expected: Expected {
                outcome: "violation",
                reasons: &["rule_violated"],
                violations: &[(12, 11)],
                ..ONE_WINDOW
            },
            ..TREATMENT.example
        },
        ..TREATMENT
    },
    // Only the event says that the sink is a screen, and then only the model.
    under_the_purpose_rule(denied(Example {
        name: "screen-at-unknown-sink",
        stream: stream!("screen-at-unknown-sink"),
        ..TREATMENT.example
    })),
    under_the_purpose_rule(denied(of_other_kind(Example {
        name: "screen-sent-as-log",
        stream: stream!("screen-sent-as-log"),
        ..TREATMENT.example
    }))),
    under_the_purpose_rule(of_other_kind(Example {
        name: "log-for-invoicing",
        stream: stream!("log-for-invoicing"),
        ..TREATMENT.example
    })),
    // The data has each category except health.
    under_the_purpose_rule(Example {
        name: "screen-without-health",
        stream: stream!("screen-without-health"),
        ..TREATMENT.example
    }),
];
