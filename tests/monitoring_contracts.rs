//! FR-061: the shipped schemas of the numbered monitor event and of the
//! monitoring session result, applied to the fixtures in
//! `tests/fixtures/monitoring/`. The schemas of semantic-core come from the
//! package that `make install` installs.

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use ix_trace_rs::trace;
use jsonschema::Validator;
use serde_json::{Value, json};
use support::monitoring::{
    BASE, EVENT, SOURCE, ended, lines, monitoring, read_json, recorded, schemas, streams, validator,
};
use support::root;
use support::session::{Event, Kind, Line, Session, Time, Verdict, Window, session};

const RESULT: &str = "MonitoringSessionResultV1";

/// Each refusal as `<instance path>: <message>`; empty for a valid document.
fn refusals(validator: &Validator, document: &Value) -> Vec<String> {
    validator
        .iter_errors(document)
        .map(|error| format!("{}: {error}", error.instance_path()))
        .collect()
}

#[track_caller]
fn assert_accepted(validator: &Validator, name: &str, document: &Value) {
    let found = refusals(validator, document);
    assert!(found.is_empty(), "{name}: {found:#?}");
}

/// The document is refused, and one refusal is at `path` and holds `message`.
#[track_caller]
fn assert_refused(validator: &Validator, name: &str, document: &Value, path: &str, message: &str) {
    let found = refusals(validator, document);
    assert!(
        found
            .iter()
            .any(|line| line.starts_with(&format!("{path}: ")) && line.contains(message)),
        "{name}: no refusal at {path:?} with {message:?} in {found:#?}"
    );
}

fn stream(name: &str) -> Vec<Value> {
    fs::read_to_string(monitoring(&format!("streams/{name}.jsonl")))
        .expect("stream fixture")
        .lines()
        .map(|line| serde_json::from_str(line).expect("event line"))
        .collect()
}

fn result(name: &str) -> Value {
    read_json(&monitoring(&format!("results/valid/{name}.json")))
}

/// The access, audit and window close of the first window.
fn first_window() -> [Value; 3] {
    let mut events = stream("complete");
    events.truncate(3);
    events.try_into().expect("three events")
}

fn without(document: &Value, object: &str, member: &str) -> Value {
    let mut document = document.clone();
    document
        .pointer_mut(object)
        .and_then(Value::as_object_mut)
        .and_then(|object| object.remove(member))
        .unwrap_or_else(|| panic!("{object}/{member} exists"));
    document
}

fn with(document: &Value, object: &str, member: &str, value: Value) -> Value {
    let mut document = document.clone();
    document
        .pointer_mut(object)
        .and_then(Value::as_object_mut)
        .unwrap_or_else(|| panic!("{object} exists"))
        .insert(member.to_owned(), value);
    document
}

/// The JSON pointer and member names of every object in the document.
fn objects(document: &Value) -> Vec<(String, Vec<String>)> {
    fn walk(at: &str, value: &Value, found: &mut Vec<(String, Vec<String>)>) {
        match value {
            Value::Object(members) => {
                found.push((at.to_owned(), members.keys().cloned().collect()));
                for (name, member) in members {
                    walk(&format!("{at}/{name}"), member, found);
                }
            }
            Value::Array(entries) => {
                for (index, entry) in entries.iter().enumerate() {
                    walk(&format!("{at}/{index}"), entry, found);
                }
            }
            _ => {}
        }
    }
    let mut found = Vec::new();
    walk("", document, &mut found);
    found
}

#[test]
#[trace("FR-061-AC-1")]
fn an_event_without_a_required_member_is_refused_by_name() {
    let events = validator(EVENT);
    for event in first_window() {
        for member in ["schema", "source", "sequence", "time", "observation"] {
            assert_refused(
                &events,
                member,
                &without(&event, "", member),
                "",
                &format!("\"{member}\" is a required property"),
            );
        }
    }
}

#[test]
#[trace("FR-061-AC-2")]
fn a_window_close_without_the_count_of_its_source_is_refused_by_name() {
    let events = validator(EVENT);
    let [_, _, close] = first_window();
    for (object, member) in [
        ("", "window"),
        ("/window", "opened"),
        ("/window", "events"),
        ("/window", "accesses"),
    ] {
        assert_refused(
            &events,
            member,
            &without(&close, object, member),
            object,
            &format!("\"{member}\" is a required property"),
        );
    }
    let empty = with(
        &with(&close, "/window", "events", json!(0)),
        "/window",
        "accesses",
        json!(0),
    );
    assert_accepted(&events, "a confirmed count of zero", &empty);
}

#[test]
#[trace("FR-061-AC-3")]
fn only_a_window_close_has_a_window_and_it_holds_no_ids() {
    let events = validator(EVENT);
    let [access, audit, close] = first_window();
    for event in [access, audit] {
        assert_refused(
            &events,
            "a window on another event",
            &with(&event, "", "window", close["window"].clone()),
            "/window",
            "not allowed",
        );
    }
    for (member, text) in [
        ("actor", "u1"),
        ("item", "r1"),
        ("action", "read"),
        ("classification", "health"),
    ] {
        let object = format!("/observation/sample/{member}");
        assert_refused(
            &events,
            member,
            &with(&close, &object, "text", json!(text)),
            &format!("{object}/text"),
            "\"\" was expected",
        );
    }
    let accesses_in_no_event = with(&close, "/window", "events", json!(0));
    assert_refused(
        &events,
        "one access in no event",
        &accesses_in_no_event,
        "/window/accesses",
        "0 was expected",
    );
}

/// The `observation` of each line of a shipped FR-055 log.
fn log_observations(name: &str) -> Vec<Value> {
    let path = root()
        .join("spec_objects_security/monitors/access_logging/fixtures")
        .join(name);
    fs::read_to_string(path)
        .expect("shipped log")
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).expect("log line"))
        .filter(|line| line["end"] != true)
        .map(|line| line["observation"].clone())
        .collect()
}

#[test]
#[trace("FR-061-AC-4")]
fn an_event_carries_the_observation_of_the_access_log_unchanged() {
    let events = validator(EVENT);
    let window = first_window();
    let carried: Vec<Value> = window
        .iter()
        .map(|event| event["observation"].clone())
        .collect();
    assert_eq!(carried, log_observations("success.jsonl"));
    for event in &window {
        assert_accepted(&events, "an observation of the shipped log", event);
    }

    let unknown_kind = with(
        &window[0],
        "",
        "observation",
        log_observations("unknown-kind.jsonl").remove(0),
    );
    assert_refused(
        &events,
        "kind 3",
        &unknown_kind,
        "/observation/sample/kind/integer",
        "not valid under any",
    );
    assert_refused(
        &events,
        "category Health",
        &with(
            &window[0],
            "/observation/sample/classification",
            "text",
            json!("Health"),
        ),
        "/observation/sample/classification/text",
        "not valid under any",
    );
    for object in ["", "/observation", "/observation/sample"] {
        assert_refused(
            &events,
            "an unknown member",
            &with(&window[0], object, "device", json!("d1")),
            object,
            "'device' was unexpected",
        );
    }
}

#[test]
#[trace("FR-061-AC-4")]
fn the_observation_schema_has_the_members_of_the_rule_record() {
    let rule = fs::read_to_string(root().join("spec_objects_security/monitors/access_logging.fsl"))
        .expect("shipped rule");
    let (_, record) = rule
        .split_once("record AccessObservation {")
        .expect("the record of the rule");
    let (record, _) = record.split_once('}').expect("end of the record");
    let members: BTreeSet<&str> = record
        .lines()
        .filter_map(|line| Some(line.split_once(':')?.0.trim()))
        .collect();
    let schemas = schemas();
    let schema = &schemas[&format!("{BASE}AccessObservation.json")];
    let properties: BTreeSet<&str> = schema["properties"]
        .as_object()
        .expect("properties")
        .keys()
        .map(String::as_str)
        .collect();
    let required: BTreeSet<&str> = schema["required"]
        .as_array()
        .expect("required")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert_eq!(properties, members);
    assert_eq!(required, members);
}

#[test]
#[trace("FR-061-AC-5")]
fn a_time_sequence_or_source_outside_its_form_is_refused() {
    let events = validator(EVENT);
    let [access, ..] = first_window();
    let refused = [
        ("time", json!("2026-03-02T08:01:12"), "does not match"),
        ("time", json!("2026-03-02 08:01:12Z"), "does not match"),
        ("time", json!(1_772_434_872), "is not of type"),
        ("sequence", json!(0), "less than the minimum"),
        ("sequence", json!(-1), "less than the minimum"),
        ("sequence", json!(1.5), "is not of type"),
        ("sequence", json!("41"), "is not of type"),
        ("source", json!(""), "does not match"),
        ("source", json!("a".repeat(65)), "longer than 64"),
        ("source", json!("Ward-records"), "does not match"),
        ("source", json!("ward records"), "does not match"),
        ("source", json!("someone@example.org"), "does not match"),
    ];
    for (member, value, message) in refused {
        assert_refused(
            &events,
            &format!("{member} {value}"),
            &with(&access, "", member, value.clone()),
            &format!("/{member}"),
            message,
        );
    }
    for time in ["2026-03-02T08:01:12Z", "2026-03-02T08:01:12.5-05:00"] {
        assert_accepted(&events, time, &with(&access, "", "time", json!(time)));
    }
    assert_accepted(
        &events,
        "a source of 64 characters",
        &with(&access, "", "source", json!("a".repeat(64))),
    );
}

/// A session over one example stream, with its recorded verdicts. It needs each
/// of them, and no other.
fn example(events: &Validator, name: &str, asked: Option<(Time, Time)>) -> Session {
    let mut verdicts = recorded().remove(name).expect("a recorded stream");
    let found = session(&lines(events, name), asked, &ended(), |window| {
        let close = window.last().expect("the close").number;
        verdicts
            .remove(&close)
            .unwrap_or_else(|| panic!("{name}: no recorded verdict for window {close}"))
    });
    assert!(verdicts.is_empty(), "{name}: not run: {verdicts:?}");
    found
}

/// A time of the day of the example streams.
fn time(of_day: &str) -> Time {
    Time::parse(&format!("2026-03-02T{of_day}+01:00"))
}

/// What a session over one example stream has to report.
struct Expected {
    stream: &'static str,
    outcome: &'static str,
    reasons: &'static [&'static str],
    gaps: &'static [(u64, u64)],
    run: &'static [u64],
    violations: &'static [(u64, u64)],
    /// The expected and seen numbers.
    events: (u64, u64),
    subjects: (u64, u64),
    /// The time of day of `covered_until`.
    covered_until: &'static str,
}

const PASS: Expected = Expected {
    stream: "complete",
    outcome: "pass",
    reasons: &[],
    gaps: &[],
    run: &[43, 46],
    violations: &[],
    events: (4, 4),
    subjects: (2, 2),
    covered_until: "08:10:00",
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

const EXAMPLES: [Expected; 31] = [
    PASS,
    Expected {
        stream: "other-offset",
        ..PASS
    },
    Expected {
        stream: "duplicate",
        ..PASS
    },
    Expected {
        stream: "empty-window",
        run: &[43, 46, 47],
        covered_until: "08:15:00",
        ..PASS
    },
    Expected {
        stream: "confirmed-empty",
        outcome: "nothing_observed",
        reasons: &["no_subject_event"],
        run: &[46, 47],
        covered_until: "08:15:00",
        events: (0, 0),
        subjects: (0, 0),
        ..PASS
    },
    Expected {
        stream: "violation",
        reasons: &["rule_violated"],
        ..VIOLATION
    },
    Expected {
        stream: "silent",
        reasons: &["no_window"],
        run: &[],
        covered_until: "09:00:00",
        events: (0, 0),
        subjects: (0, 0),
        ..INCOMPLETE
    },
    Expected {
        stream: "lost-event",
        reasons: &["sequence_gap"],
        gaps: &[(45, 45)],
        run: &[43],
        covered_until: "08:05:00",
        events: (4, 3),
        subjects: (2, 2),
        ..INCOMPLETE
    },
    Expected {
        stream: "lost-first-event",
        reasons: &["sequence_gap"],
        gaps: &[(41, 41)],
        run: &[46],
        covered_until: "08:00:00",
        events: (4, 3),
        subjects: (2, 1),
        ..INCOMPLETE
    },
    Expected {
        stream: "lost-close",
        reasons: &["sequence_gap", "window_mismatch"],
        gaps: &[(43, 43)],
        run: &[46],
        events: (2, 2),
        subjects: (1, 1),
        ..INCOMPLETE
    },
    Expected {
        stream: "cut-window",
        reasons: &["stream_cut"],
        run: &[43],
        covered_until: "08:05:00",
        events: (2, 2),
        subjects: (1, 1),
        ..INCOMPLETE
    },
    Expected {
        stream: "no-close",
        reasons: &["no_window", "stream_cut"],
        run: &[],
        events: (0, 0),
        subjects: (0, 0),
        covered_until: "09:00:00",
        ..INCOMPLETE
    },
    Expected {
        stream: "refused-last-close",
        reasons: &["event_refused", "stream_cut"],
        run: &[43],
        events: (2, 2),
        subjects: (1, 1),
        covered_until: "08:05:00",
        ..INCOMPLETE
    },
    Expected {
        stream: "reordered-pair",
        reasons: &["sequence_conflict", "sequence_gap"],
        gaps: &[(44, 44)],
        run: &[43],
        covered_until: "08:05:00",
        events: (4, 3),
        subjects: (2, 1),
        ..INCOMPLETE
    },
    // The dropped event is the audit that would satisfy 41.
    Expected {
        stream: "number-used-twice",
        reasons: &["sequence_conflict"],
        run: &[46],
        covered_until: "08:00:00",
        ..INCOMPLETE
    },
    Expected {
        stream: "damaged-line",
        reasons: &["event_refused", "sequence_gap"],
        gaps: &[(42, 42)],
        run: &[46],
        covered_until: "08:00:00",
        events: (4, 3),
        subjects: (2, 2),
        ..INCOMPLETE
    },
    Expected {
        stream: "refused-close",
        reasons: &["event_refused", "sequence_gap", "window_mismatch"],
        gaps: &[(43, 43)],
        run: &[46],
        events: (2, 2),
        subjects: (1, 1),
        ..INCOMPLETE
    },
    Expected {
        stream: "other-source",
        reasons: &["event_refused", "sequence_gap"],
        gaps: &[(44, 44)],
        run: &[43],
        covered_until: "08:05:00",
        events: (4, 3),
        subjects: (2, 1),
        ..INCOMPLETE
    },
    Expected {
        stream: "wrong-access-count",
        reasons: &["window_mismatch"],
        run: &[43],
        covered_until: "08:05:00",
        events: (4, 4),
        subjects: (3, 2),
        ..INCOMPLETE
    },
    // The first event with the number stands, and its window was closed.
    Expected {
        stream: "conflict-after-close",
        reasons: &["sequence_conflict"],
        ..INCOMPLETE
    },
    Expected {
        stream: "skipped-number",
        reasons: &["sequence_gap", "window_mismatch"],
        gaps: &[(44, 44)],
        run: &[43, 47],
        covered_until: "08:05:00",
        ..INCOMPLETE
    },
    // One close, with the number 1, that counts an event before it.
    Expected {
        stream: "impossible-count",
        reasons: &["window_mismatch"],
        run: &[],
        events: (0, 0),
        subjects: (0, 0),
        covered_until: "08:00:00",
        ..INCOMPLETE
    },
    Expected {
        stream: "close-before-opened",
        reasons: &["window_mismatch"],
        covered_until: "08:05:00",
        ..INCOMPLETE
    },
    Expected {
        stream: "understated-count",
        reasons: &["window_mismatch"],
        run: &[],
        covered_until: "08:00:00",
        events: (1, 1),
        subjects: (0, 0),
        ..INCOMPLETE
    },
    Expected {
        stream: "oversized-count",
        reasons: &["window_mismatch"],
        run: &[],
        covered_until: "08:00:00",
        events: (0, 0),
        subjects: (0, 0),
        ..INCOMPLETE
    },
    Expected {
        stream: "count-over-earlier-close",
        reasons: &["window_mismatch"],
        run: &[43],
        covered_until: "08:05:00",
        events: (2, 2),
        subjects: (1, 1),
        ..INCOMPLETE
    },
    // The access 41 has no audit, and no close counts it.
    Expected {
        stream: "restart-inside-window",
        reasons: &["window_mismatch"],
        run: &[],
        covered_until: "08:03:00",
        events: (2, 2),
        subjects: (1, 1),
        ..INCOMPLETE
    },
    Expected {
        stream: "restart-between-windows",
        reasons: &["window_mismatch"],
        covered_until: "08:05:00",
        ..INCOMPLETE
    },
    Expected {
        stream: "restart-with-jump",
        reasons: &["sequence_gap", "window_mismatch"],
        gaps: &[(44, 1043)],
        run: &[43, 1046],
        covered_until: "08:05:00",
        ..INCOMPLETE
    },
    Expected {
        stream: "violation-after-lost-close",
        reasons: &["rule_violated", "sequence_gap", "window_mismatch"],
        gaps: &[(43, 43)],
        run: &[40, 46],
        covered_until: "08:00:00",
        events: (2, 2),
        subjects: (1, 1),
        ..VIOLATION
    },
    Expected {
        stream: "violation-after-restart",
        reasons: &["rule_violated", "window_mismatch"],
        covered_until: "08:05:00",
        ..VIOLATION
    },
];

#[test]
#[trace("FR-061-AC-6")]
fn each_example_stream_gives_the_expected_session() {
    let (events, results) = (validator(EVENT), validator(RESULT));
    let tested = BTreeSet::from(EXAMPLES.map(|example| example.stream.to_owned()));
    assert_eq!(streams(), tested);
    assert!(recorded().keys().eq(&tested));

    for expected in EXAMPLES {
        let name = expected.stream;
        let found = example(&events, name, None);
        assert_eq!(found.outcome, expected.outcome, "{name}: {found:#?}");
        assert!(
            found.reasons.iter().eq(expected.reasons),
            "{name}: {found:#?}"
        );
        assert_eq!(found.gaps, expected.gaps, "{name}");
        assert_eq!(found.run, expected.run, "{name}");
        assert_eq!(found.violations, expected.violations, "{name}");
        assert_eq!(found.events, expected.events, "{name}");
        assert_eq!(found.subjects, expected.subjects, "{name}");
        assert_eq!(found.covered_until, time(expected.covered_until), "{name}");
        assert_accepted(&results, name, &found.document(SOURCE));
    }
}

#[test]
#[trace("FR-061-AC-6")]
fn a_session_that_does_not_reach_the_period_asked_for_is_incomplete() {
    let events = validator(EVENT);
    for (start, end, outcome, covered_until) in [
        ("08:00:00", "08:10:00", "pass", "08:10:00"),
        ("08:01:00", "08:09:00", "pass", "08:10:00"),
        ("07:59:00", "08:10:00", "incomplete", "07:59:00"),
        ("08:00:00", "08:10:01", "incomplete", "08:10:00"),
        ("08:11:00", "08:20:00", "incomplete", "08:11:00"),
    ] {
        let asked = (time(start), time(end));
        let found = example(&events, "complete", Some(asked.clone()));
        assert_eq!(found.outcome, outcome, "{start} to {end}: {found:#?}");
        assert_eq!(found.reasons.contains("stream_cut"), outcome != "pass");
        assert_eq!(found.period, asked);
        assert_eq!(found.covered_until, time(covered_until), "{start} to {end}");
    }
}

#[test]
#[trace("FR-061-AC-6")]
fn a_session_without_a_period_asked_for_reports_what_it_saw() {
    let events = validator(EVENT);
    for (name, start, end) in [
        ("complete", "08:00:00", "08:10:00"),
        ("cut-window", "08:00:00", "08:06:31"),
        ("silent", "09:00:00", "09:00:00"),
        ("no-close", "09:00:00", "09:00:00"),
    ] {
        let found = example(&events, name, None);
        assert_eq!(found.period, (time(start), time(end)), "{name}");
    }
    // A first window that opens after every time in the stream.
    let mut lines = lines(&events, "complete");
    lines.truncate(3);
    if let Some(Line::Event(close)) = lines.last_mut() {
        close.window.as_mut().expect("a close").opened = time("08:06:00");
    }
    let found = session(&lines, None, &ended(), |_| Verdict::Holds);
    assert_eq!(found.period, (time("08:06:00"), time("08:06:00")));
}

#[test]
#[trace("FR-061-AC-6", "FR-061-AC-9")]
fn a_window_without_events_can_have_a_violation() {
    let lines = lines(&validator(EVENT), "confirmed-empty");
    let found = session(&lines, None, &ended(), |window| {
        assert_eq!(window.len(), 1);
        Verdict::Violated(window[0].number)
    });
    assert_eq!(found.outcome, "violation");
    assert_eq!(found.events, (0, 0));
    assert_eq!(found.violations, [(46, 46), (47, 47)]);
    let document = found.document(SOURCE);
    assert_accepted(&validator(RESULT), "an empty window", &document);
}

/// A window as a source sees it.
#[derive(Clone, Debug)]
struct Sent {
    events: &'static [Kind],
    /// The source did not record for a time before it.
    unrecorded: bool,
    /// The source stopped before it sent the close.
    abandoned: bool,
}

/// Every sequence of up to three windows of up to two events, with and without
/// restarts. A source that stopped inside a window did not record for a time.
/// A stop before the first event of a window is only time without a record.
fn sources() -> Vec<Vec<Sent>> {
    use Kind::{Access as A, Audit as U};
    const EVENTS: [&[Kind]; 7] = [&[], &[A], &[U], &[A, A], &[A, U], &[U, A], &[U, U]];
    let mut all: Vec<Vec<Sent>> = Vec::new();
    let mut open: Vec<Vec<Sent>> = vec![Vec::new()];
    for _ in 0..3 {
        let mut next = Vec::new();
        for windows in &open {
            for events in EVENTS {
                for (unrecorded, abandoned) in
                    [(false, false), (false, true), (true, false), (true, true)]
                {
                    if events.is_empty() && abandoned {
                        continue;
                    }
                    let after_a_stop = windows.last().is_some_and(|last| last.abandoned);
                    if unrecorded != after_a_stop && (windows.is_empty() || after_a_stop) {
                        continue;
                    }
                    let mut windows = windows.clone();
                    windows.push(Sent {
                        events,
                        unrecorded,
                        abandoned,
                    });
                    next.push(windows);
                }
            }
        }
        all.extend(next.iter().cloned());
        open = next;
    }
    all
}

/// The time `minute` minutes after a fixed one.
fn minute(minute: usize) -> Time {
    Time::parse(&format!(
        "2026-03-02T{:02}:{:02}:00Z",
        minute / 60,
        minute % 60
    ))
}

/// The events that the source sends, and the period from its first window to its
/// last close or event.
fn send(windows: &[Sent]) -> (Vec<Event>, (Time, Time)) {
    let mut events: Vec<Event> = Vec::new();
    let mut clock = 0;
    let mut opened = minute(clock);
    for window in windows {
        if window.unrecorded {
            clock += 5;
            opened = minute(clock);
        }
        let close = (!window.abandoned).then_some(Kind::Close);
        for kind in window.events.iter().copied().chain(close) {
            clock += 1;
            let accesses = window.events.iter().filter(|kind| **kind == Kind::Access);
            events.push(Event {
                number: events.len() as u64 + 1,
                time: minute(clock),
                kind,
                observation: Value::Null,
                window: (kind == Kind::Close).then(|| Window {
                    opened: opened.clone(),
                    events: window.events.len() as u64,
                    accesses: accesses.count() as u64,
                }),
            });
        }
        opened = minute(clock);
    }
    (events, (minute(0), minute(clock)))
}

/// A session over the events that are left of those `sent`, with one verdict
/// for every window it runs. Such a window holds what its source sent in it, so
/// the monitor would give the verdict that it gives without the loss.
fn read(
    sent: &[Event],
    left: &[Event],
    asked: Option<(Time, Time)>,
    verdict: fn(&Event) -> Verdict,
) -> Session {
    let lines: Vec<Line> = left.iter().cloned().map(Line::Event).collect();
    session(&lines, asked, &minute(600), |window| {
        let close = window.last().expect("the close");
        let events = close.window.as_ref().expect("a window").events;
        let own = sent
            .iter()
            .filter(|event| (close.number - events..=close.number).contains(&event.number));
        assert!(window.iter().copied().eq(own), "{sent:?}: {window:?}");
        verdict(close)
    })
}

#[test]
#[trace("FR-061-AC-13")]
fn losing_any_one_event_of_a_correct_source_never_reads_as_a_pass() {
    // Every window holds: no verdict hides a session that passes by mistake.
    let holds = |_: &Event| Verdict::Holds;
    let violated = |close: &Event| Verdict::Violated(close.number);
    let (mut streams, mut losses, mut excepted) = (0, 0, 0);
    for windows in sources() {
        let (events, period) = send(&windows);
        // The closes of the windows to run. Events that a stop left without a
        // close put the start of the next window in doubt.
        let (mut run, mut number, mut doubtful) = (Vec::new(), 0, false);
        for window in &windows {
            number += window.events.len() as u64 + u64::from(!window.abandoned);
            if !window.abandoned && !doubtful {
                run.push(number);
            }
            doubtful = window.abandoned;
        }
        let closed = events.iter().any(|event| event.kind == Kind::Close);
        let restarted = windows
            .iter()
            .any(|window| window.unrecorded || window.abandoned);
        let observed = events.iter().any(|event| event.kind == Kind::Access);
        let expected = match (!closed || restarted, observed) {
            (true, _) => "incomplete",
            (_, true) => "pass",
            (_, false) => "nothing_observed",
        };
        for asked in [Some(period.clone()), None] {
            let found = read(&events, &events, asked.clone(), holds);
            assert_eq!(found.outcome, expected, "{windows:?}: {found:#?}");
            assert_eq!(found.run, run, "{windows:?}: {found:#?}");
            let found = read(&events, &events, asked, violated);
            let shown = found.outcome == "violation";
            assert_eq!(shown, !run.is_empty(), "{windows:?}: {found:#?}");
        }
        streams += 1;

        for lost in 0..events.len() {
            let mut rest = events.clone();
            rest.remove(lost);
            // The losses that leave no trace when no period was asked for.
            let first = lost == 0
                && !events.iter().any(|close| {
                    close.window.as_ref().is_some_and(|window| {
                        (close.number - window.events..close.number).contains(&events[0].number)
                    })
                });
            let last = lost + 1 == events.len()
                && rest.last().is_some_and(|event| event.kind == Kind::Close);
            for asked in [Some(period.clone()), None] {
                if asked.is_none() && (first || last) {
                    excepted += 1;
                    continue;
                }
                let found = read(&events, &rest, asked, holds);
                assert!(
                    !matches!(found.outcome, "pass" | "nothing_observed"),
                    "{windows:?} without {}: {found:#?}",
                    lost + 1
                );
                losses += 1;
            }
        }
    }
    assert!(
        streams > 3_000 && losses > 20_000 && excepted > 0,
        "{streams} streams, {losses} losses, {excepted} excepted"
    );
}

#[test]
#[trace("FR-061-AC-7")]
fn a_result_without_any_one_member_is_refused_by_name() {
    let results = validator(RESULT);
    // The one fixture whose lists all have an entry, so it holds every object.
    let full = result("violation-with-gap");
    let members: BTreeMap<String, Vec<String>> = objects(&full).into_iter().collect();
    let expected: [(&str, &[&str]); 9] = [
        (
            "",
            &[
                "covered_until",
                "events",
                "fsl_version",
                "gaps",
                "outcome",
                "period",
                "reasons",
                "rule",
                "schema",
                "source",
                "subjects",
                "violations",
                "windows",
            ],
        ),
        ("/events", &["expected", "seen"]),
        ("/gaps", &["count", "ranges"]),
        ("/gaps/ranges/0", &["first", "last"]),
        ("/period", &["end", "start"]),
        (
            "/rule",
            &[
                "authority",
                "clause",
                "digest",
                "identity",
                "request_digest",
            ],
        ),
        ("/subjects", &["expected", "seen"]),
        ("/violations", &["count", "positions"]),
        (
            "/violations/positions/0",
            &["event_sequence", "window_sequence"],
        ),
    ];
    assert_eq!(members.len(), expected.len());
    for (object, expected) in expected {
        let mut found = members[object].clone();
        found.sort();
        assert_eq!(found, expected, "{object}");
        for member in expected {
            assert_refused(
                &results,
                &format!("{object}/{member}"),
                &without(&full, object, member),
                object,
                &format!("\"{member}\" is a required property"),
            );
        }
    }
}

#[test]
#[trace("FR-061-AC-8")]
fn a_result_with_a_person_or_item_is_refused_in_every_object() {
    let results = validator(RESULT);
    let full = result("violation-with-gap");
    let objects = objects(&full);
    assert_eq!(objects.len(), 9);
    for (object, _) in objects {
        for member in ["person", "actor", "item"] {
            assert_refused(
                &results,
                &format!("{object}/{member}"),
                &with(&full, &object, member, json!("x1")),
                &object,
                &format!("'{member}' was unexpected"),
            );
        }
    }
}

#[test]
#[trace("FR-061-AC-9")]
fn a_result_of_each_outcome_is_accepted() {
    let results = validator(RESULT);
    for (name, outcome) in [
        ("pass", "pass"),
        ("nothing-observed", "nothing_observed"),
        ("violation", "violation"),
        ("violation-with-gap", "violation"),
        ("violation-in-empty-window", "violation"),
        ("incomplete", "incomplete"),
        ("incomplete-no-window", "incomplete"),
    ] {
        let result = result(name);
        assert_eq!(result["outcome"], outcome, "{name}");
        assert_accepted(&results, name, &result);
    }
    let incomplete = result("incomplete");
    let whole = with(&incomplete, "", "gaps", json!({"count": 0, "ranges": []}));
    for reason in [
        "sequence_conflict",
        "event_refused",
        "window_mismatch",
        "stream_cut",
        "verdict_undecided",
        "monitor_failed",
        "rule_changed",
    ] {
        assert_accepted(
            &results,
            reason,
            &with(&whole, "", "reasons", json!([reason])),
        );
    }
}

#[test]
#[trace("FR-061-AC-10")]
fn a_result_that_contradicts_itself_is_refused() {
    let results = validator(RESULT);
    // Each file is a valid result with one change. The path is where the schema
    // must see the contradiction.
    let cases = [
        ("incomplete-with-gap-and-no-gap-reason", "/reasons"),
        ("incomplete-with-gap-reason-and-no-gap", "/reasons"),
        ("incomplete-with-no-window-and-another-reason", "/reasons"),
        ("incomplete-with-reason-of-nothing-observed", "/reasons/1"),
        ("incomplete-with-reason-of-violation", "/reasons/1"),
        ("incomplete-with-violation", "/violations/count"),
        ("incomplete-with-window-and-no-window-reason", "/reasons"),
        ("incomplete-without-gap-range", "/gaps/ranges"),
        ("incomplete-without-reason", "/reasons"),
        ("nothing-observed-with-gap", "/gaps/count"),
        ("nothing-observed-with-subject-event", "/subjects/seen"),
        ("nothing-observed-without-window", "/windows"),
        ("pass-with-gap", "/gaps/count"),
        ("pass-with-reason", "/reasons"),
        ("pass-with-violation", "/violations/count"),
        ("pass-without-event", "/events/seen"),
        ("pass-without-subject-event", "/subjects/seen"),
        ("pass-without-window", "/windows"),
        ("violation-without-count", "/violations/count"),
        ("violation-without-position", "/violations/positions"),
        ("violation-without-rule-violated", "/reasons"),
    ];
    let mut files: Vec<String> = fs::read_dir(monitoring("results/refused"))
        .expect("refused results")
        .map(|entry| entry.expect("entry").path())
        .map(|path| path.file_stem().unwrap().to_string_lossy().into_owned())
        .collect();
    files.sort();
    assert_eq!(files, cases.map(|(name, _)| name));
    for (name, path) in cases {
        let document = read_json(&monitoring(&format!("results/refused/{name}.json")));
        assert_refused(&results, name, &document, path, "");
    }
}

#[test]
#[trace("FR-061-AC-10")]
fn a_result_with_a_number_or_reason_of_another_outcome_is_refused() {
    let results = validator(RESULT);
    // Each case is a valid result with one member replaced.
    let gap = json!([{"first": 45, "last": 45}]);
    let position = json!([{"window_sequence": 43, "event_sequence": 41}]);
    let cases = [
        ("pass", "/events/expected", json!(0)),
        ("pass", "/events/seen", json!(0)),
        ("pass", "/subjects/expected", json!(0)),
        ("pass", "/subjects/seen", json!(0)),
        ("pass", "/gaps/ranges", gap),
        ("pass", "/violations/positions", position),
        ("nothing-observed", "/reasons", json!([])),
        ("nothing-observed", "/reasons/0", json!("verdict_undecided")),
        ("nothing-observed", "/subjects/expected", json!(1)),
        ("nothing-observed", "/subjects/seen", json!(1)),
        ("violation", "/windows", json!(0)),
        (
            "violation-with-gap",
            "/reasons/1",
            json!("no_subject_event"),
        ),
        ("incomplete-no-window", "/events/expected", json!(1)),
        ("incomplete-no-window", "/events/seen", json!(1)),
        ("incomplete-no-window", "/subjects/expected", json!(1)),
        ("incomplete-no-window", "/subjects/seen", json!(1)),
    ];
    for (name, path, value) in cases {
        let mut document = result(name);
        *document.pointer_mut(path).expect("a member") = value;
        assert_refused(&results, &format!("{name} {path}"), &document, path, "");
    }
}

#[test]
#[trace("FR-061-AC-14")]
fn a_result_takes_the_names_of_other_rules_and_a_release_of_fsl() {
    let results = validator(RESULT);
    let other = result("violation-of-another-rule");
    assert_eq!(other["rule"]["identity"], "demo:wind");
    assert_accepted(&results, "another rule", &other);
    for name in ["ix://acme/orders", "filament.temporal.timed/v1", "A_b"] {
        for member in ["authority", "identity"] {
            let document = with(&other, "/rule", member, json!(name));
            assert_accepted(&results, name, &document);
        }
    }
    let refused = [
        String::new(),
        "a b".into(),
        "a\n".into(),
        "a\nb".into(),
        "someone@example.org".into(),
        ":a".into(),
        "a".repeat(129),
    ];
    for name in refused {
        for member in ["authority", "identity"] {
            let document = with(&other, "/rule", member, json!(name));
            assert_refused(&results, &name, &document, &format!("/rule/{member}"), "");
        }
    }
    assert_accepted(
        &results,
        "12.0.34",
        &with(&other, "", "fsl_version", json!("12.0.34")),
    );
    for version in [
        "0.3",
        "0.3.1-rc.1",
        "0.3.1+build",
        "v0.3.1",
        "0.03.1",
        "0.3.123456",
    ] {
        let document = with(&other, "", "fsl_version", json!(version));
        assert_refused(
            &results,
            version,
            &document,
            "/fsl_version",
            "does not match",
        );
    }
}

/// Every member name and every text schema that the schema `id` reaches.
fn reach(schemas: &BTreeMap<String, Value>, id: &str) -> (BTreeSet<String>, Vec<Value>) {
    let mut names = BTreeSet::new();
    let mut texts = Vec::new();
    let mut seen = BTreeSet::new();
    let mut open = vec![json!({ "$ref": id })];
    while let Some(schema) = open.pop() {
        if let Some(target) = schema["$ref"].as_str() {
            // A bound beside the reference narrows what it points at.
            let mut resolved = schemas[target].clone();
            if let Some(bound) = schema.get("maxLength") {
                resolved["maxLength"] = bound.clone();
            }
            if seen.insert(resolved.to_string()) {
                open.push(resolved);
            }
            continue;
        }
        match schema["type"].as_str() {
            Some("object") => {
                assert_eq!(schema["unevaluatedProperties"], json!({"not": {}}));
                for (name, member) in schema["properties"].as_object().expect("properties") {
                    names.insert(name.clone());
                    open.push(member.clone());
                }
            }
            Some("array") => open.push(schema["items"].clone()),
            Some("integer") => {}
            Some("string") => texts.push(schema),
            other => panic!("a member of type {other:?}: {schema}"),
        }
    }
    (names, texts)
}

#[test]
#[trace("FR-061-AC-11")]
fn a_result_has_no_free_text_and_no_word_of_the_access_rule() {
    let schemas = schemas();
    let (mut words, texts) = reach(&schemas, &format!("{BASE}{RESULT}.json"));
    assert!(texts.len() >= 7, "{texts:#?}");
    for text in &texts {
        if let Some(constant) = text["const"].as_str() {
            words.insert(constant.to_owned());
        } else if let Some(values) = text["enum"].as_array() {
            words.extend(values.iter().filter_map(Value::as_str).map(str::to_owned));
        } else {
            let pattern = text["pattern"].as_str().unwrap_or_default();
            assert!(
                pattern.starts_with('^') && pattern.ends_with('$'),
                "an open text: {text}"
            );
            assert!(text["maxLength"].is_u64(), "an unbounded text: {text}");
        }
    }
    for word in &words {
        for foreign in ["access", "audit", "actor", "item"] {
            assert!(!word.contains(foreign), "{word} names {foreign}");
        }
    }
}
