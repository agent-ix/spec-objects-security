//! FR-061, FR-063 and FR-067: the shipped schemas of the three numbered events and of the
//! monitoring session result, applied to the fixtures in
//! `tests/fixtures/monitoring/`. The schemas of semantic-core come from the
//! package that `make install` installs.

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use agent_ix_flow_monitor::{CATEGORIES, KINDS, watches};
use agent_ix_monitoring_contracts::{
    Counts, ENDED, EXAMPLES, Example, READING_EXAMPLES, READING_REQUEST, READING_RULE, REQUEST,
    RULE, SINK_EXAMPLES, Verdict,
};
use ix_trace_rs::trace;
use jsonschema::Validator;
use serde_json::{Value, json};
use support::flow::{REGULATED, RULES, committed};
use support::monitoring::{
    BASE, EVENT, READING_EVENT, SINK_EVENT, example, lines, monitoring, read_json, reading_example,
    schemas, sink_contract, sink_example, validator,
};
use support::root;
use support::session::{
    Asked, Contract, Event, Kind, Line, Recorded, Session, Stated, Time, Window, session,
};

const RESULT: &str = "MonitoringSessionResultV2";
const RESULT_V1: &str = "MonitoringSessionResultV1";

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

/// The members that version 2 of the result adds.
const ADDED: [&str; 8] = [
    "criterion",
    "ended",
    "faults",
    "lines",
    "record",
    "replaces_rule",
    "span",
    "watched",
];

/// The result as a tool wrote it before version 2.
fn first_version(result: &Value) -> Value {
    let mut result = with(result, "", "schema", json!("monitoring-session-result/v1"));
    let members = result.as_object_mut().expect("an object");
    members.retain(|name, _| !ADDED.contains(&name.as_str()));
    result
}

/// Refuse the document as version 2, and as version 1 without what version 2 adds. The
/// rules between the outcome and the counts are the same in both, and each schema has a
/// copy of them.
#[track_caller]
fn assert_refused_by_both(
    [first, second]: &[Validator; 2],
    name: &str,
    document: &Value,
    path: &str,
) {
    assert_refused(second, name, document, path, "");
    let case = format!("{name}, version 1");
    assert_refused(first, &case, &first_version(document), path, "");
}

/// What FR-061 calls on a reader to check, for the members of version 2.
#[track_caller]
fn assert_reader_rules(name: &str, document: &Value) {
    let number = |path: &str| -> u64 {
        let value = document.pointer(path);
        let value = value.unwrap_or_else(|| panic!("{name}: no {path}"));
        value.as_u64().expect("a number")
    };
    let time = |path: &str| -> Time {
        let value = document.pointer(path).and_then(Value::as_str);
        Time::parse(value.unwrap_or_else(|| panic!("{name}: no {path}")))
    };
    for member in ["faults", "replaces_rule"] {
        let entries = document[member].as_array().expect("a list");
        let texts: Vec<_> = entries.iter().map(Value::as_str).collect();
        assert!(texts.is_sorted(), "{name}: {member}");
    }
    let (windows, seen) = (number("/windows"), number("/events/seen"));
    assert!(number("/lines/count") >= windows + seen, "{name}");
    // Every event seen in a window is a reading, and each cause took a line of its own.
    if document["record"] == "numbered-reading-event/v1" {
        assert_eq!(number("/subjects/seen"), number("/events/seen"), "{name}");
        let causes = document["faults"].as_array().expect("a list").len() as u64;
        assert!(number("/lines/count") >= windows + seen + causes, "{name}");
    }
    for path in ["/watched/count", "/watched/unclassified"] {
        assert!(number(path) <= number("/subjects/seen"), "{name}: {path}");
    }
    if number("/watched/count") > 0 {
        assert!(time("/watched/first") <= time("/watched/last"), "{name}");
    }
    if windows == 0 {
        return;
    }
    let span = number("/span/first_sequence")..=number("/span/last_sequence");
    assert!(!span.is_empty(), "{name}: {span:?}");
    let positions = document["violations"]["positions"].as_array();
    for position in positions.expect("a list") {
        for member in ["window_sequence", "event_sequence"] {
            let position = position[member].as_u64().expect("a number");
            assert!(span.contains(&position), "{name}: {position}");
        }
    }
    if ["pass", "nothing_observed"]
        .map(Value::from)
        .contains(&document["outcome"])
    {
        let numbers = span.end() - span.start() + 1;
        assert_eq!(numbers, windows + seen, "{name}");
        assert!(time("/span/opened") <= time("/period/start"), "{name}");
        assert!(time("/span/closed") >= time("/period/end"), "{name}");
    }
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

#[track_caller]
fn asked(start: Time, end: Time) -> Asked {
    Asked::new(start, end).expect("a period that a tool accepts")
}

/// A session over one example, with its recorded verdicts. It needs each of them,
/// in their order, and no other.
fn replay(events: &Validator, example: &Example, contract: &Contract) -> Session {
    let name = example.name;
    let asked = example
        .asked
        .map(|(start, end)| asked(Time::parse(start), Time::parse(end)));
    let mut recorded = example.verdicts.iter();
    let lines = lines(events, example, contract);
    let found = session(&lines, asked, &Time::parse(ENDED), |window| {
        let close = window.last().expect("the close").number;
        let next = recorded.next();
        let next = next.unwrap_or_else(|| panic!("{name}: no recorded verdict for window {close}"));
        assert_eq!(next.window_sequence, close, "{name}");
        next.verdict
    });
    let unused: Vec<_> = recorded.collect();
    assert!(unused.is_empty(), "{name}: not run: {unused:?}");
    found
}

/// The session over one example is the expected one, and its result is accepted, also
/// by a reader of version 1 when it is written as that.
fn assert_session(
    events: &Validator,
    example: &Example,
    contract: &Contract,
    (rule, request): (&str, &str),
) {
    let (name, expected) = (example.name, &example.expected);
    let counts = |(expected, seen)| Counts { expected, seen };
    let found = replay(events, example, contract);
    assert_eq!(found.outcome, expected.outcome, "{name}: {found:#?}");
    let reasons: BTreeSet<&str> = expected.reasons.iter().copied().collect();
    assert_eq!(found.reasons, reasons, "{name}: {found:#?}");
    let (start, end) = expected.period;
    let period = (Time::parse(start), Time::parse(end));
    assert_eq!(found.period, period, "{name}");
    let covered_until = Time::parse(expected.covered_until);
    assert_eq!(found.covered_until, covered_until, "{name}");
    let first_sequence = found.span.as_ref().map(|((first, _), _)| *first);
    assert_eq!(first_sequence, expected.first_sequence, "{name}");
    assert_eq!(found.windows as u64, expected.windows, "{name}");
    assert_eq!(counts(found.events), expected.events, "{name}");
    assert_eq!(counts(found.subjects), expected.subjects, "{name}");
    assert_eq!(found.gaps, expected.gaps, "{name}");
    assert_eq!(found.violations, expected.violations, "{name}");
    let faults: Vec<&str> = found.faults.iter().map(String::as_str).collect();
    assert_eq!(faults, expected.faults, "{name}");
    let document = found.document(Recorded {
        source: example.source,
        contract,
        rule,
        request,
    });
    assert_accepted(&validator(RESULT), name, &document);
    assert_reader_rules(name, &document);
    assert_accepted(&validator(RESULT_V1), name, &first_version(&document));
}

/// The result of a session over accesses, under the shipped rule.
fn of_access(found: &Session, source: &str) -> Value {
    found.document(Recorded {
        source,
        contract: &Contract::Access,
        rule: RULE,
        request: REQUEST,
    })
}

#[test]
#[trace("FR-061-AC-6", "FR-061-AC-15", "FR-061-AC-16")]
fn each_example_gives_the_expected_session() {
    let events = validator(EVENT);
    for example in EXAMPLES {
        assert_session(&events, example, &Contract::Access, (RULE, REQUEST));
    }
}

#[test]
#[trace("FR-061-AC-17")]
fn each_example_of_sink_events_gives_the_expected_session() {
    let events = validator(SINK_EVENT);
    for sink in SINK_EXAMPLES {
        let contract = sink_contract(sink.request);
        assert_session(&events, &sink.example, &contract, (sink.rule, sink.request));
    }
    // What each stream that the requirement names has to give.
    let outcome = |name: &str| sink_example(name).example.expected;
    assert_eq!(outcome("covered-write").outcome, "pass");
    let uncovered = outcome("uncovered-write");
    assert_eq!(uncovered.outcome, "violation");
    assert_eq!(uncovered.violations, [(15, 14)]);
    assert_eq!(outcome("other-kinds").outcome, "nothing_observed");
    for name in ["unknown-kind", "no-categories", "no-provider"] {
        let refused = sink_example(name).example;
        assert_eq!(refused.expected.outcome, "incomplete", "{name}");
        assert!(refused.expected.reasons.contains(&"event_refused"));
        // The window of the refused event 14 has the close 15.
        assert!(refused.verdicts.iter().all(|it| it.window_sequence != 15));
    }
    assert_eq!(outcome("write-without-close").outcome, "incomplete");
}

/// What the result says of each stream: the first number of the session and the last
/// window close, the watched and the unclassified events, and the lines taken.
#[test]
#[trace("FR-061-AC-22")]
fn a_result_says_what_the_session_followed_and_what_the_rule_had_to_check() {
    let events = validator(EVENT);
    let document = |name: &str, change: fn(&mut Line)| {
        let example = example(name);
        let mut lines = lines(&events, example, &Contract::Access);
        lines.iter_mut().for_each(change);
        let found = session(&lines, None, &Time::parse(ENDED), |_| Verdict::Holds);
        of_access(&found, example.source)
    };
    let as_read = |_: &mut Line| {};
    let time = |of_day: &str| format!("2026-03-02T{of_day}+01:00");
    let complete = document("complete", as_read);
    let span = json!({
        "first_sequence": 41, "last_sequence": 46,
        "opened": time("08:00:00"), "closed": time("08:10:00"),
    });
    let watched = json!({
        "count": 2, "unclassified": 0,
        "first": time("08:01:12.250"), "last": time("08:06:30"),
    });
    assert_eq!(complete["span"], span);
    assert_eq!(complete["watched"], watched);
    assert_eq!(complete["lines"]["count"], 6);
    assert_eq!(complete["record"], "numbered-monitor-event/v1");

    // A repeated line is taken and changes nothing else.
    let duplicate = document("duplicate", as_read);
    assert_eq!(duplicate["lines"]["count"], 7);
    assert_eq!(duplicate["span"], span);
    // The first window begins with an event that was not received.
    let lost = document("lost-first-event", as_read);
    assert_eq!(lost["span"], span);
    assert_eq!(lost["lines"]["count"], 5);
    let silent = document("silent", as_read);
    assert_eq!(silent.get("span"), None);
    assert_eq!(silent["watched"], json!({"count": 0, "unclassified": 0}));

    // Another category, and none.
    let of_personal: fn(&mut Line) = |line| set_categories(line, &["personal"]);
    let of_none: fn(&mut Line) = |line| set_categories(line, &[]);
    for (change, unclassified) in [(of_personal, 0), (of_none, 2)] {
        let found = document("complete", change);
        assert_eq!(found["outcome"], "pass", "{unclassified}");
        let watched = json!({"count": 0, "unclassified": unclassified});
        assert_eq!(found["watched"], watched);
        assert_accepted(&validator(RESULT), "nothing watched", &found);
    }
}

fn set_categories(line: &mut Line, categories: &[&'static str]) {
    if let Line::Event(event) = line
        && event.kind == Kind::Subject(0)
    {
        event.stated = Some(Stated::Categories(categories.to_vec()));
    }
}

#[test]
#[trace("FR-061-AC-18")]
fn only_the_counts_of_the_kinds_of_the_rule_are_compared() {
    let events = validator(SINK_EVENT);
    let covered = sink_example("covered-write");
    let contract = sink_contract(covered.request);
    assert!(matches!(&contract, Contract::Sink(kinds) if *kinds == [5, 6]));
    let run = |stream: &[Value]| {
        let lines: Vec<Line> = stream
            .iter()
            .map(|event| {
                assert_accepted(&events, "a close with another count", event);
                let text = event.to_string();
                Line::read(
                    text.as_bytes(),
                    covered.example.source,
                    &contract,
                    |event| events.is_valid(event),
                )
            })
            .collect();
        session(&lines, None, &Time::parse(ENDED), |_| Verdict::Holds)
    };
    let stream: Vec<Value> = covered
        .example
        .stream
        .lines()
        .map(|line| serde_json::from_str(line).expect("event line"))
        .collect();
    let correct = run(&stream);
    assert_eq!(correct.outcome, "pass");
    assert_eq!(correct.run, [13, 15]);
    let (mut of_rule, mut of_others) = (0, 0);
    for close in [2, 4] {
        for (number, kind) in (1..).zip(KINDS) {
            let stated = stream[close]["window"]["writes"][kind].as_u64();
            let stated = stated.expect("a count");
            for wrong in [stated.checked_sub(1), Some(stated + 1)] {
                let Some(wrong) = wrong else { continue };
                let mut stream = stream.clone();
                stream[close] = with(&stream[close], "/window/writes", kind, json!(wrong));
                let found = run(&stream);
                if [5, 6].contains(&number) {
                    of_rule += 1;
                    assert_eq!(found.outcome, "incomplete", "{kind} {wrong}");
                    assert_eq!(found.reasons, BTreeSet::from(["window_mismatch"]));
                    let other_close = if close == 2 { 15 } else { 13 };
                    assert_eq!(found.run, [other_close], "{kind} {wrong}");
                } else {
                    of_others += 1;
                    assert_eq!(found, correct, "{kind} {wrong}");
                }
            }
        }
    }
    // One write less of one kind of the rule, and one more of the other.
    let mut swapped = stream;
    for (kind, stated) in [("llm_prompt", 0), ("tool_call", 1)] {
        swapped[2] = with(&swapped[2], "/window/writes", kind, json!(stated));
    }
    let found = run(&swapped);
    assert_eq!(found.outcome, "incomplete");
    assert_eq!(found.reasons, BTreeSet::from(["window_mismatch"]));
    assert_eq!(found.run, [15]);
    assert_eq!(found.subjects, (2, 2));
    assert_eq!(
        sink_example("swapped-kinds").example.expected.outcome,
        "incomplete"
    );
    // Too many of both kinds at both closes, and too few of the one that each had.
    assert_eq!((of_rule, of_others), (6, 13));
}

#[test]
#[trace("FR-061-AC-19")]
fn a_session_reads_the_events_of_one_contract() {
    let covered = sink_example("covered-write");
    let sinks = sink_contract(covered.request);
    for (events, contract, example) in [
        (validator(SINK_EVENT), sinks, example("complete")),
        (validator(EVENT), Contract::Access, &covered.example),
    ] {
        let lines = lines(&events, example, &contract);
        assert!(lines.iter().all(|line| matches!(line, Line::Refused)));
        let found = session(&lines, None, &Time::parse(ENDED), |_| {
            panic!("no window can be run")
        });
        assert_eq!(found.outcome, "incomplete");
        assert_eq!(
            found.reasons,
            BTreeSet::from(["event_refused", "no_window"])
        );
    }
    let request: Value = serde_json::from_str(REQUEST).expect("a request");
    let clause = request["request"]["clauses"][0]["name"].as_str();
    for clause in [
        clause.expect("a clause"),
        "HealthInLog",
        "HealthInLog_kinds_",
    ] {
        assert!(Contract::of_sink_clause(clause).is_none(), "{clause}");
    }
}

/// The write to a prompt, the write to a screen and the first window close.
fn sink_window() -> [Value; 3] {
    let stream = sink_example("covered-write").example.stream;
    let events: Vec<Value> = stream
        .lines()
        .take(3)
        .map(|line| serde_json::from_str(line).expect("event line"))
        .collect();
    events.try_into().expect("three events")
}

const SINK_MEMBERS: [&str; 7] = [
    "kind",
    "sink",
    "categories",
    "actor_role",
    "purpose",
    "provider",
    "region",
];

#[test]
#[trace("FR-063-AC-1")]
fn a_sink_event_without_a_required_member_is_refused_by_name() {
    let events = validator(SINK_EVENT);
    let [write, _, close] = sink_window();
    for event in [write, close] {
        assert_accepted(&events, "every member", &event);
        let of_event = ["schema", "source", "sequence", "time", "observation"];
        let of_sample = SINK_MEMBERS.map(|member| ("/observation/sample", member));
        for (object, member) in of_event
            .map(|member| ("", member))
            .into_iter()
            .chain(of_sample)
        {
            assert_refused(
                &events,
                member,
                &without(&event, object, member),
                object,
                &format!("\"{member}\" is a required property"),
            );
        }
    }
}

#[test]
#[trace("FR-063-AC-2")]
fn a_sink_window_close_without_a_count_is_refused_by_name() {
    let events = validator(SINK_EVENT);
    let [_, _, close] = sink_window();
    let of_close = [
        ("", "window"),
        ("/window", "opened"),
        ("/window", "events"),
        ("/window", "writes"),
    ];
    let of_kinds = KINDS.map(|kind| ("/window/writes", kind));
    for (object, member) in of_close.into_iter().chain(of_kinds) {
        assert_refused(
            &events,
            member,
            &without(&close, object, member),
            object,
            &format!("\"{member}\" is a required property"),
        );
    }
    assert_accepted(&events, "a confirmed count of zero", &empty_close());
}

/// The first window close, of a window without writes.
fn empty_close() -> Value {
    let [_, _, close] = sink_window();
    let none: serde_json::Map<String, Value> = KINDS
        .iter()
        .map(|kind| ((*kind).to_owned(), json!(0)))
        .collect();
    let close = with(&close, "/window", "events", json!(0));
    with(&close, "/window", "writes", Value::Object(none))
}

#[test]
#[trace("FR-063-AC-3")]
fn only_a_sink_window_close_has_a_window_and_it_holds_no_value() {
    let events = validator(SINK_EVENT);
    let [write, _, close] = sink_window();
    assert_refused(
        &events,
        "a window on a write",
        &with(&write, "", "window", close["window"].clone()),
        "/window",
        "not allowed",
    );
    assert_refused(
        &events,
        "a write to no sink",
        &with(&write, "/observation/sample/sink", "text", json!("")),
        "/observation/sample/sink/text",
        "shorter than 1",
    );
    for member in ["sink", "actor_role", "purpose", "provider", "region"] {
        let object = format!("/observation/sample/{member}");
        assert_refused(
            &events,
            member,
            &with(&close, &object, "text", json!("a")),
            &format!("{object}/text"),
            "\"\" was expected",
        );
    }
    let categories = "/observation/sample/categories";
    assert_refused(
        &events,
        "categories",
        &with(&close, categories, "set", json!([{"integer": "0"}])),
        &format!("{categories}/set"),
        "more than 0 items",
    );
    for kind in KINDS {
        assert_refused(
            &events,
            kind,
            &with(&empty_close(), "/window/writes", kind, json!(1)),
            &format!("/window/writes/{kind}"),
            "0 was expected",
        );
    }
}

#[test]
#[trace("FR-063-AC-4")]
fn a_sink_event_has_a_listed_kind_and_listed_categories() {
    let events = validator(SINK_EVENT);
    let [write, _, close] = sink_window();
    let kind = |kind: &str| with(&write, "/observation/sample/kind", "integer", json!(kind));
    let categories = |entries: &[&str]| {
        let entries: Vec<Value> = entries.iter().map(|it| json!({"integer": it})).collect();
        with(
            &write,
            "/observation/sample/categories",
            "set",
            json!(entries),
        )
    };
    for number in 1..=8 {
        assert_accepted(&events, "a kind", &kind(&number.to_string()));
    }
    for entries in [
        &["0"][..],
        &["1"],
        &["2"],
        &["3"],
        &["0", "1", "2", "3"],
        &[],
    ] {
        assert_accepted(&events, "categories", &categories(entries));
    }
    for name in ["9", "llm_prompt"] {
        let at = "/observation/sample/kind/integer";
        assert_refused(&events, name, &kind(name), at, "not valid under any");
    }
    for name in ["4", "health"] {
        let at = "/observation/sample/categories/set/0/integer";
        assert_refused(
            &events,
            name,
            &categories(&[name]),
            at,
            "not valid under any",
        );
    }
    assert_refused(
        &events,
        "a category without its number",
        &with(&write, "/observation/sample/categories", "set", json!([{}])),
        "/observation/sample/categories/set/0",
        "\"integer\" is a required property",
    );
    assert_refused(
        &events,
        "a repeated category",
        &categories(&["0", "0"]),
        "/observation/sample/categories/set",
        "non-unique",
    );
    for event in [write, close] {
        for (object, _) in objects(&event) {
            assert_refused(
                &events,
                &object,
                &with(&event, &object, "person", json!("x1")),
                &object,
                "'person' was unexpected",
            );
        }
    }
}

#[test]
#[trace("FR-063-AC-6", "FR-067-AC-2")]
fn no_event_schema_accepts_another_event() {
    let schemas = [EVENT, SINK_EVENT, READING_EVENT];
    let events = [first_window(), sink_window(), reading_events()];
    for (of, events) in schemas.into_iter().zip(events) {
        for event in events {
            assert_accepted(&validator(of), of, &event);
            for other in schemas.into_iter().filter(|other| *other != of) {
                let refused = validator(other);
                assert_refused(&refused, of, &event, "/schema", "was expected");
            }
        }
    }
}

/// The reading, the window close and the fault that FR-067 has as examples.
fn reading_events() -> [Value; 3] {
    let path = root().join("spec/functional/FR-067-numbered-reading-event.md");
    let events: Vec<Value> = fs::read_to_string(path)
        .expect("the requirement")
        .lines()
        .filter(|line| line.starts_with(r#"{"schema":"#))
        .map(|line| serde_json::from_str(line).expect("event line"))
        .collect();
    events.try_into().expect("three events")
}

const SAMPLE: &str = "/observation/sample";

#[test]
#[trace("FR-067-AC-1")]
fn a_reading_event_has_named_integers_and_booleans_and_nothing_else() {
    let events = validator(READING_EVENT);
    let [reading, close, fault] = reading_events();
    for event in [&reading, &close, &fault] {
        assert_accepted(&events, "an example of the requirement", event);
    }
    let of_reading = |name: &str, value: Value| with(&reading, SAMPLE, name, value);
    let of_close = |name: &str, value: Value| with(&close, SAMPLE, name, value);
    let bare = |event: &Value| {
        let event = without(event, SAMPLE, "alarm");
        without(&event, SAMPLE, "temperature_c")
    };
    let window = || close["window"].clone();
    let cause = || fault["fault"].clone();
    // Each case is an accepted event with one change.
    for (name, event, at) in [
        (
            "a text",
            of_reading("note", json!({"kind": "string", "text": "a"})),
            SAMPLE,
        ),
        ("a reading without a value", bare(&reading), SAMPLE),
        (
            "a capital letter",
            of_reading("Kind", json!({"integer": "1"})),
            SAMPLE,
        ),
        (
            "a name of 65 characters",
            of_reading(&"a".repeat(65), json!({"integer": "1"})),
            SAMPLE,
        ),
        (
            "a kind of 3",
            of_reading("kind", json!({"integer": "3"})),
            "/observation/sample/kind/integer",
        ),
        (
            "an unknown cause",
            with(&fault, "/fault", "cause", json!("asleep")),
            "/fault/cause",
        ),
        (
            "a window on a reading",
            with(&reading, "", "window", window()),
            "/window",
        ),
        (
            "a window on a fault",
            with(&fault, "", "window", window()),
            "/window",
        ),
        (
            "a fault on a reading",
            with(&reading, "", "fault", cause()),
            "/fault",
        ),
        (
            "a fault on a window close",
            with(&close, "", "fault", cause()),
            "/fault",
        ),
        (
            "a value on a fault",
            with(&fault, SAMPLE, "temperature_c", json!({"integer": "0"})),
            SAMPLE,
        ),
        ("a window close without a value", bare(&close), SAMPLE),
        ("an emptied value", of_reading("alarm", json!({})), SAMPLE),
        (
            "a window close with a number",
            of_close("temperature_c", json!({"integer": "9"})),
            "/observation/sample/temperature_c/integer",
        ),
        (
            "a window close with true",
            of_close("alarm", json!({"boolean": true})),
            "/observation/sample/alarm/boolean",
        ),
        (
            "a reading in no event",
            with(&close, "/window", "events", json!(0)),
            "/window/readings",
        ),
        (
            "a value of two forms",
            of_reading("alarm", json!({"boolean": true, "integer": "1"})),
            SAMPLE,
        ),
    ] {
        let found = refusals(&events, &event);
        assert!(
            found.iter().any(|line| line.starts_with(at)),
            "{name}: no refusal at {at:?} in {found:#?}"
        );
    }
    for (event, object, member) in [
        (&close, "", "window"),
        (&close, "/window", "opened"),
        (&close, "/window", "events"),
        (&close, "/window", "readings"),
        (&fault, "", "fault"),
        (&fault, "/fault", "cause"),
        (&reading, "", "schema"),
        (&reading, "", "source"),
        (&reading, "", "sequence"),
        (&reading, "", "time"),
        (&reading, "", "observation"),
        (&reading, "/observation", "sample"),
        (&reading, SAMPLE, "kind"),
        (&reading, "/observation/sample/kind", "integer"),
    ] {
        let message = format!("\"{member}\" is a required property");
        let event = without(event, object, member);
        assert_refused(&events, member, &event, object, &message);
    }
    for event in [&reading, &close, &fault] {
        for (object, _) in objects(event) {
            let event = with(event, &object, "person", json!("x1"));
            let found = refusals(&events, &event);
            assert!(!found.is_empty(), "an unknown member at {object:?}");
        }
    }
    let empty = with(&close, "/window", "events", json!(0));
    let empty = with(&empty, "/window", "readings", json!(0));
    assert_accepted(&events, "a window without a reading", &empty);
    assert_accepted(
        &events,
        "a name of 64 characters",
        &of_reading(&"a".repeat(64), json!({"integer": "1"})),
    );
}

#[test]
#[trace("FR-067-AC-1")]
fn an_integer_of_a_reading_has_one_spelling_and_a_range() {
    const LARGEST: i64 = 9_007_199_254_740_991;
    let events = validator(READING_EVENT);
    let [reading, ..] = reading_events();
    let is_accepted = |integer: &str| {
        let value = json!({"integer": integer});
        events.is_valid(&with(&reading, SAMPLE, "temperature_c", value))
    };
    // Up to each length and around the largest one, digit by digit.
    let mut near = vec![0, 1, LARGEST - 1, LARGEST, LARGEST + 1];
    for power in 1..=16 {
        let ten = 10_i64.pow(power);
        near.extend([
            ten - 1,
            ten,
            LARGEST - ten,
            LARGEST + ten,
            LARGEST / ten * ten,
        ]);
    }
    for number in near {
        for number in [number, -number] {
            let is_in_range = (-LARGEST..=LARGEST).contains(&number);
            assert_eq!(is_accepted(&number.to_string()), is_in_range, "{number}");
        }
    }
    for text in [
        "", "-", "-0", "00", "09", "-09", "+9", "9.0", "9e0", " 9", "9\n", "x",
    ] {
        assert!(!is_accepted(text), "{text:?}");
    }
}

#[test]
#[trace("FR-067-AC-3", "FR-067-AC-4", "FR-067-AC-5")]
fn each_example_of_readings_gives_the_expected_session() {
    let events = validator(READING_EVENT);
    let files = (READING_RULE, READING_REQUEST);
    for example in READING_EXAMPLES {
        assert_session(&events, example, &Contract::Reading, files);
    }
    // What each stream that the requirement names has to give.
    let expected: [(&str, &str, &[&str]); 12] = [
        ("alarm-when-warm", "pass", &[]),
        ("no-alarm", "violation", &["rule_violated"]),
        ("no-reading", "nothing_observed", &["no_subject_event"]),
        ("lost-reading", "incomplete", &["sequence_gap"]),
        ("late-reading", "incomplete", &["window_mismatch"]),
        ("missing-value", "incomplete", &["monitor_failed"]),
        ("cancelled", "incomplete", &["stream_cut"]),
        ("killed-before-reading", "incomplete", &["stream_cut"]),
        ("late-last-reading", "incomplete", &["window_mismatch"]),
        ("fault-in-window", "incomplete", &["window_mismatch"]),
        ("only-fault", "incomplete", &["no_window", "stream_cut"]),
        (
            "no-alarm-after-fault",
            "violation",
            &["rule_violated", "window_mismatch"],
        ),
    ];
    for (name, outcome, reasons) in expected {
        let found = reading_example(name).expected;
        assert_eq!((found.outcome, found.reasons), (outcome, reasons), "{name}");
    }
    // The window of the fault 8 has the close 9.
    let run = reading_example("fault-in-window").verdicts;
    assert!(run.iter().all(|it| it.window_sequence != 9));
}

#[test]
#[trace("FR-067-AC-3")]
fn a_result_counts_the_readings_that_the_rule_had_to_check() {
    let events = validator(READING_EVENT);
    let document = |name: &str| {
        let example = reading_example(name);
        let found = replay(&events, example, &Contract::Reading);
        found.document(Recorded {
            source: example.source,
            contract: &Contract::Reading,
            rule: READING_RULE,
            request: READING_REQUEST,
        })
    };
    let warm = document("alarm-when-warm");
    assert_eq!(warm["record"], "numbered-reading-event/v1");
    let watched = json!({
        "count": 2, "unclassified": 0,
        "first": "2026-03-02T08:02:00+01:00", "last": "2026-03-02T08:06:00+01:00",
    });
    assert_eq!(warm["watched"], watched);
    let cold = document("never-warm");
    assert_eq!(cold["outcome"], "pass");
    assert_eq!(cold["watched"], json!({"count": 0, "unclassified": 0}));
    let several = document("several-faults");
    let faults = json!(["limit", "no_end", "out_of_order"]);
    assert_eq!(several["faults"], faults);
}

/// The events with a fault before the one at `place`, numbered again.
fn with_fault(stream: &[Value], place: usize, cause: &str) -> Vec<Value> {
    let [_, _, fault] = reading_events();
    let mut fault = with(&fault, "/fault", "cause", json!(cause));
    let beside = stream.get(place).or(stream.last()).expect("an event");
    fault["time"] = beside["time"].clone();
    let mut stream = stream.to_vec();
    stream.insert(place, fault);
    for (number, event) in (7..).zip(&mut stream) {
        event["sequence"] = json!(number);
    }
    stream
}

#[test]
#[trace("FR-067-AC-4")]
fn a_fault_with_any_cause_at_any_place_gives_no_pass() {
    let events = validator(READING_EVENT);
    let clean = reading_example("alarm-when-warm");
    let read = |stream: &[Value]| {
        let lines: Vec<Line> = stream
            .iter()
            .map(|event| {
                let text = event.to_string();
                Line::read(text.as_bytes(), clean.source, &Contract::Reading, |event| {
                    events.is_valid(event)
                })
            })
            .collect();
        assert!(lines.iter().all(|line| matches!(line, Line::Event(_))));
        session(&lines, None, &Time::parse(ENDED), |_| Verdict::Holds)
    };
    let stream: Vec<Value> = clean
        .stream
        .lines()
        .map(|line| serde_json::from_str(line).expect("event line"))
        .collect();
    assert_eq!(read(&stream).outcome, "pass");
    // After the window close 9, and after the last event.
    let (between, end) = (3, stream.len());
    for cause in [
        "cancelled",
        "killed",
        "late",
        "limit",
        "monitor_stopped",
        "no_end",
        "out_of_order",
        "refused",
        "repeated",
        "unclear",
    ] {
        for place in 0..=end {
            let found = read(&with_fault(&stream, place, cause));
            let name = format!("{cause} at {place}: {found:#?}");
            assert_eq!(found.outcome, "incomplete", "{name}");
            assert_eq!(found.faults, BTreeSet::from([cause.to_owned()]), "{name}");
            if place < end {
                assert_eq!(found.reasons, BTreeSet::from(["window_mismatch"]), "{name}");
            } else {
                assert_eq!(found.reasons, BTreeSet::from(["stream_cut"]), "{name}");
            }
            // Between two windows, or after them, it keeps no window from being run.
            if place == between || place == end {
                assert_eq!(found.run.len(), 2, "{name}");
            }
        }
    }
}

#[test]
#[trace("FR-067-AC-4")]
fn a_fault_after_the_window_close_that_ends_a_period_is_part_of_the_session() {
    let events = validator(READING_EVENT);
    let clean = reading_example("alarm-when-warm");
    let stream: Vec<Value> = clean
        .stream
        .lines()
        .map(|line| serde_json::from_str(line).expect("event line"))
        .collect();
    let start = Time::parse("2026-03-02T08:00:00+01:00");
    let read = |stream: &[Value], end: &str| {
        let lines: Vec<Line> = stream
            .iter()
            .map(|event| {
                let text = event.to_string();
                Line::read(text.as_bytes(), clean.source, &Contract::Reading, |event| {
                    events.is_valid(event)
                })
            })
            .collect();
        let period = asked(start.clone(), Time::parse(end));
        session(&lines, Some(period), &Time::parse(ENDED), |_| {
            Verdict::Holds
        })
    };
    let (first, last) = ("2026-03-02T08:05:00+01:00", "2026-03-02T08:10:00+01:00");
    assert_eq!(read(&stream, first).outcome, "pass");
    for cause in ["late", "repeated", "out_of_order", "refused", "killed"] {
        for (place, end) in [(3, first), (stream.len(), last)] {
            let found = read(&with_fault(&stream, place, cause), end);
            let name = format!("{cause} at {place}: {found:#?}");
            assert_eq!(found.outcome, "incomplete", "{name}");
            assert_eq!(found.reasons, BTreeSet::from(["stream_cut"]), "{name}");
            assert_eq!(found.faults, BTreeSet::from([cause.to_owned()]), "{name}");
        }
    }
    // The fault about the last reading of the first window is lost.
    let mut lost = with_fault(&stream, 3, "late");
    lost.remove(3);
    let found = read(&lost, first);
    assert_eq!(found.outcome, "incomplete", "{found:#?}");
    assert_eq!(
        found.reasons,
        BTreeSet::from(["sequence_gap"]),
        "{found:#?}"
    );
    assert_eq!(found.gaps, vec![(10, 10)], "{found:#?}");
    assert_eq!(found.covered_until, start, "{found:#?}");
}

/// The members of a record in a rule file.
fn members_of_record<'a>(rule: &'a str, record: &str) -> BTreeSet<&'a str> {
    let (_, members) = rule
        .split_once(&format!("record {record} {{"))
        .expect("the record of the rule");
    let (members, _) = members.split_once('}').expect("end of the record");
    members
        .lines()
        .filter_map(|line| Some(line.split_once(':')?.0.trim()))
        .collect()
}

/// The schema of an observation has these members, all of them required.
#[track_caller]
fn assert_members(observation: &str, members: &BTreeSet<&str>) {
    let schemas = schemas();
    let schema = &schemas[&format!("{BASE}{observation}.json")];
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
    assert_eq!(properties, *members);
    assert_eq!(required, *members);
}

#[test]
#[trace("FR-061-AC-4")]
fn the_observation_schema_has_the_members_of_the_rule_record() {
    let rule = fs::read_to_string(root().join("spec_objects_security/monitors/access_logging.fsl"))
        .expect("shipped rule");
    assert_members(
        "AccessObservation",
        &members_of_record(&rule, "AccessObservation"),
    );
}

#[test]
#[trace("FR-063-AC-7")]
fn the_sink_observation_schema_has_the_members_of_each_generated_record() {
    for name in RULES {
        let rule = committed(name).rule;
        let members = members_of_record(&rule, "SinkObservation");
        assert_eq!(members, BTreeSet::from(SINK_MEMBERS), "{name}");
        assert_members("SinkObservation", &members);
    }
}

#[test]
#[trace("FR-061-AC-6")]
fn a_period_ends_no_earlier_than_it_starts() {
    // A first window that opens after every time in the stream.
    let opened = Time::parse("2026-03-02T08:06:00+01:00");
    let mut lines = lines(&validator(EVENT), example("complete"), &Contract::Access);
    lines.truncate(3);
    if let Some(Line::Event(close)) = lines.last_mut() {
        close.window.as_mut().expect("a close").opened = opened.clone();
    }
    let found = session(&lines, None, &Time::parse(ENDED), |_| Verdict::Holds);
    assert_eq!(found.period, (opened.clone(), opened));
}

#[test]
#[trace("FR-061-AC-6")]
fn a_window_without_a_verdict_is_not_covered() {
    let complete = example("complete");
    let lines = lines(&validator(EVENT), complete, &Contract::Access);
    for (undecided, covered_until) in [
        (43, "2026-03-02T08:00:00+01:00"),
        (46, "2026-03-02T08:05:00+01:00"),
    ] {
        let found = session(&lines, None, &Time::parse(ENDED), |window| {
            if window.last().expect("the close").number == undecided {
                Verdict::Undecided
            } else {
                Verdict::Holds
            }
        });
        assert_eq!(found.outcome, "incomplete", "{undecided}");
        assert_eq!(found.reasons, BTreeSet::from(["verdict_undecided"]));
        assert_eq!(found.covered_until, Time::parse(covered_until));
        let document = of_access(&found, complete.source);
        assert_accepted(&validator(RESULT), "an undecided window", &document);
    }
}

#[test]
#[trace("FR-061-AC-6", "FR-061-AC-9")]
fn a_window_without_events_can_have_a_violation() {
    let empty = example("confirmed-empty");
    let lines = lines(&validator(EVENT), empty, &Contract::Access);
    // The monitor may name the close as the event, or name none.
    for named in [true, false] {
        let found = session(&lines, None, &Time::parse(ENDED), |window| {
            assert_eq!(window.len(), 1);
            Verdict::Violated {
                event_sequence: named.then_some(window[0].number),
            }
        });
        assert_eq!(found.outcome, "violation");
        assert_eq!(found.events, (0, 0));
        assert_eq!(found.violations, [(46, 46), (47, 47)]);
        let document = of_access(&found, empty.source);
        assert_accepted(&validator(RESULT), "an empty window", &document);
    }
}

/// A session over the period from 08:00 to `end`, with the verdicts of a rule that
/// holds up to the window close 43 and in no window after it.
fn holds_until_43(lines: &[Line], end: &str) -> Session {
    let time = |of_day: &str| Time::parse(&format!("2026-03-02T{of_day}+01:00"));
    let asked = Some(asked(time("08:00:00"), time(end)));
    session(lines, asked, &Time::parse(ENDED), |window| {
        let close = window.last().expect("the close").number;
        if close <= 43 {
            Verdict::Holds
        } else {
            Verdict::Violated {
                event_sequence: Some(close),
            }
        }
    })
}

#[test]
#[trace("FR-061-AC-15")]
fn a_session_ends_at_the_first_window_close_that_reaches_the_period_end() {
    let events = validator(EVENT);
    let complete = lines(&events, example("complete"), &Contract::Access);
    let (first, second) = complete.split_at(3);
    let alone = holds_until_43(first, "08:05:00");
    assert_eq!(alone.outcome, "pass");

    // After the close: a violation, a gap, a line of another source.
    for name in ["violation", "lost-event", "other-source"] {
        let lines = lines(&events, example(name), &Contract::Access);
        assert_eq!(holds_until_43(&lines, "08:05:00"), alone, "{name}");
        let later = holds_until_43(&lines, "08:05:01");
        assert_ne!(later.outcome, "pass", "{name}: {later:#?}");
    }
    let damaged = [first, &[Line::Refused], second].concat();
    assert_eq!(holds_until_43(&damaged, "08:05:00"), alone);

    // An access or audit after the end is no window close.
    let found = holds_until_43(&complete, "08:06:00");
    assert_eq!(found.run, [43, 46]);

    // A close that is not received does not end the session.
    let mut other = first[2].clone();
    if let Line::Event(close) = &mut other {
        close.time = Time::parse("2026-03-02T08:10:00+01:00");
    }
    let conflict = [first, &[other], second].concat();
    let found = holds_until_43(&conflict, "08:10:00");
    assert_eq!(found.run, [43, 46]);
    assert!(found.reasons.contains("sequence_conflict"), "{found:#?}");

    // No close reaches the end.
    let found = holds_until_43(first, "08:05:01");
    assert_eq!(found.outcome, "incomplete");
    assert_eq!(found.reasons, BTreeSet::from(["stream_cut"]));
}

/// What a tool writes for a session that has not ended is no invention: it is what a
/// session that was asked to end there would have found.
#[test]
#[trace("FR-061-AC-21")]
fn a_session_up_to_a_window_close_is_the_one_asked_to_end_there() {
    let access = EXAMPLES.iter().map(|it| (it, Contract::Access, EVENT));
    let sinks = SINK_EXAMPLES
        .iter()
        .map(|it| (&it.example, sink_contract(it.request), SINK_EVENT));
    let readings = READING_EXAMPLES
        .iter()
        .map(|it| (it, Contract::Reading, READING_EVENT));
    let mut compared = 0;
    for (example, contract, schema) in access.chain(sinks).chain(readings) {
        let lines = lines(&validator(schema), example, &contract);
        // The closes that are received, and the start of the first window.
        let (mut newest, mut start, mut latest) = (0, None::<Time>, None::<Time>);
        for (index, line) in lines.iter().enumerate() {
            let Line::Event(event) = line else { continue };
            if event.number <= newest {
                continue;
            }
            newest = event.number;
            let Some(window) = &event.window else {
                continue;
            };
            let start = start.get_or_insert_with(|| window.opened.clone()).clone();
            let is_later = latest.as_ref().is_none_or(|latest| event.time > *latest);
            if !is_later || event.time < start {
                continue;
            }
            latest = Some(event.time.clone());
            let read = |lines: &[Line]| {
                let period = asked(start.clone(), event.time.clone());
                session(lines, Some(period), &Time::parse(ENDED), |window| {
                    let close = window.last().expect("the close").number;
                    if close.is_multiple_of(2) {
                        Verdict::Violated {
                            event_sequence: None,
                        }
                    } else {
                        Verdict::Holds
                    }
                })
            };
            // The session also takes the faults that directly follow the close.
            let after = lines[index + 1..].iter();
            let faults =
                after.take_while(|line| matches!(line, Line::Event(next) if next.fault.is_some()));
            let so_far = read(&lines[..=index + faults.count()]);
            assert_eq!(so_far, read(&lines), "{} {newest}", example.name);
            assert_eq!(so_far.period.1, event.time, "{} {newest}", example.name);
            compared += 1;
        }
    }
    assert!(compared > EXAMPLES.len(), "{compared}");
}

#[test]
#[trace("FR-061-AC-20")]
fn a_rule_says_what_it_watches_in_its_watches_line_alone() {
    let (health, regulated): (&[&str], &[&str]) = (&["health"], &["health", "personal"]);
    let mut rules = vec![(RULE.to_owned(), REQUEST.to_owned(), health)];
    for name in RULES {
        let files = committed(name);
        let watched = if name == REGULATED { regulated } else { health };
        rules.push((files.rule, files.request, watched));
    }
    for (rule, request, watched) in rules {
        let request: Value = serde_json::from_str(&request).expect("a request");
        let clause = request["request"]["clauses"][0]["name"].as_str();
        let clause = clause.expect("a clause");
        let stated = watches(&rule, clause).expect("a well-formed line");
        let stated = stated.expect("a line");
        for category in CATEGORIES {
            let is_watched = stated.is_watched(&[category]);
            assert_eq!(
                is_watched,
                watched.contains(&category),
                "{clause}: {category}"
            );
        }
        assert!(!stated.is_watched(&[]), "{clause}: no category");
        let without: String = rule
            .lines()
            .filter(|line| !line.starts_with("// watches "))
            .flat_map(|line| [line, "\n"])
            .collect();
        assert_ne!(without, rule, "{clause}");
        assert_eq!(watches(&without, clause), Ok(None), "{clause}");
    }
}

#[test]
#[trace("FR-061-AC-15")]
fn a_period_that_ends_before_it_starts_is_refused() {
    let time = |text: &str| Time::parse(&format!("2026-03-02T{text}"));
    for (start, end) in [
        ("08:10:00+01:00", "08:05:00+01:00"),
        ("08:00:00+01:00", "06:59:59.9Z"),
    ] {
        let refused = Asked::new(time(start), time(end));
        assert!(refused.is_none(), "{start} to {end}");
    }
    // The text of the end is lower, but not its instant.
    asked(time("08:00:00+01:00"), time("07:10:00Z"));

    let lines = lines(&validator(EVENT), example("complete"), &Contract::Access);
    let instant = time("08:05:00+01:00");
    let period = asked(instant.clone(), instant.clone());
    let found = session(&lines, Some(period), &Time::parse(ENDED), |_| {
        Verdict::Holds
    });
    assert_eq!(found.outcome, "pass");
    assert_eq!(found.run, [43]);
    assert_eq!(found.period, (instant.clone(), instant.clone()));
    assert_eq!(found.covered_until, instant);
}

#[test]
#[trace("FR-061-AC-16")]
fn a_line_that_is_not_one_json_object_in_utf_8_is_refused() {
    let events = validator(EVENT);
    let complete = example("complete");
    let read = |text: &[u8]| {
        Line::read(text, complete.source, &Contract::Access, |event| {
            events.is_valid(event)
        })
    };
    let texts: Vec<&str> = complete.stream.lines().collect();
    let [first, second] = [texts[0], texts[1]];
    let actor = |text: &str| first.replace(r#""text":"u1""#, &format!(r#""text":"{text}""#));
    for text in [
        String::new(),
        " ".into(),
        first[..first.len() / 2].into(),
        format!("{first} {second}"),
        format!("[{first}]"),
        actor(r"\ud800"),
        actor(r"\udc00"),
        actor(r"\ud800\ud800"),
    ] {
        assert!(matches!(read(text.as_bytes()), Line::Refused), "{text}");
    }
    let pair = actor(r"\ud83d\ude00");
    assert!(matches!(read(pair.as_bytes()), Line::Event(_)), "{pair}");

    let at = first.find("u1").expect("the actor");
    let mut bytes = first.as_bytes().to_vec();
    bytes[at] = 0xff;
    assert!(matches!(read(&bytes), Line::Refused));
}

#[test]
#[trace("FR-061-AC-16")]
fn a_line_that_readers_could_read_differently_is_refused() {
    let events = validator(EVENT);
    let complete = example("complete");
    let texts: Vec<&str> = complete.stream.lines().collect();
    let read = |text: &str| {
        Line::read(
            text.as_bytes(),
            complete.source,
            &Contract::Access,
            |event| events.is_valid(event),
        )
    };
    let edit = |line: usize, from: &str, to: &str| {
        assert_eq!(texts[line].matches(from).count(), 1, "{from}");
        let text = texts[line].replace(from, to);
        // The schema sees the parsed line, in which nothing is wrong.
        let event: Value = serde_json::from_str(&text).expect("JSON");
        assert_accepted(&events, to, &event);
        text
    };
    for (line, from, to) in [
        (0, r#""sequence":41"#, r#""sequence":41,"sequence":41"#),
        (0, r#""sequence":41"#, r#""sequence":41,"\u0073equence":41"#),
        (0, r#""text":"u1""#, r#""text":"u2","text":"u1""#),
        (0, "2026-03-02T", "2026-02-30T"),
        (0, "2026-03-02T", "2026-02-29T"),
        (0, "2026-03-02T", "2100-02-29T"),
        (0, "2026-03-02T", "2026-04-31T"),
        (2, r#""opened":"2026-03-02T"#, r#""opened":"2026-02-30T"#),
        (0, "T08:01:12.250", "T08:01:60"),
        (0, "T08:01:12.250", "T23:59:60"),
        (0, r#""sequence":41"#, r#""sequence":41.0"#),
        (0, r#""sequence":41"#, r#""sequence":4.1e1"#),
        (2, r#""events":2"#, r#""events":2.0"#),
        (2, r#""accesses":1"#, r#""accesses":1E0"#),
        (2, r#""accesses":1"#, r#""accesses":-0"#),
    ] {
        assert!(matches!(read(&edit(line, from, to)), Line::Refused), "{to}");
    }
    for (line, from, to) in [
        (0, "2026-03-02T", "2024-02-29T"),
        (0, "2026-03-02T", "2000-02-29T"),
        (0, "2026-03-02T", "2026-03-31T"),
        (0, r#""text":"u1""#, r#""text":"u:1 \"a:1\" \\""#),
    ] {
        assert!(
            matches!(read(&edit(line, from, to)), Line::Event(_)),
            "{to}"
        );
    }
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
    const A: Kind = Kind::Subject(0);
    const U: Kind = Kind::Other;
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
fn send(windows: &[Sent]) -> (Vec<Event>, Asked) {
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
            let subjects = window.events.iter().filter(|kind| **kind != Kind::Other);
            events.push(Event {
                number: events.len() as u64 + 1,
                time: minute(clock),
                kind,
                stated: matches!(kind, Kind::Subject(_)).then(|| Stated::Categories(Vec::new())),
                fault: None,
                is_reading: false,
                observation: Value::Null,
                window: (kind == Kind::Close).then(|| Window {
                    opened: opened.clone(),
                    events: window.events.len() as u64,
                    subjects: BTreeMap::from([(0, subjects.count() as u64)]),
                    writes: Value::Null,
                }),
            });
        }
        opened = minute(clock);
    }
    (events, asked(minute(0), minute(clock)))
}

/// A session over the events that are left of those `sent`, with one verdict
/// for every window it runs. Such a window holds what its source sent in it, so
/// the monitor would give the verdict that it gives without the loss.
fn read(
    sent: &[Event],
    left: &[Event],
    asked: Option<Asked>,
    verdict: fn(&Event) -> Verdict,
) -> Session {
    let lines: Vec<Line> = left
        .iter()
        .cloned()
        .map(|event| Line::Event(Box::new(event)))
        .collect();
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
    let violated = |close: &Event| Verdict::Violated {
        event_sequence: Some(close.number),
    };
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
        let observed = events.iter().any(|event| event.kind == Kind::Subject(0));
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
    let expected: [(&str, &[&str]); 12] = [
        (
            "",
            &[
                "covered_until",
                "criterion",
                "ended",
                "events",
                "faults",
                "fsl_version",
                "gaps",
                "lines",
                "outcome",
                "period",
                "reasons",
                "record",
                "replaces_rule",
                "rule",
                "schema",
                "source",
                "span",
                "subjects",
                "violations",
                "watched",
                "windows",
            ],
        ),
        ("/events", &["expected", "seen"]),
        ("/gaps", &["count", "ranges"]),
        ("/gaps/ranges/0", &["first", "last"]),
        ("/lines", &["count", "digest"]),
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
        (
            "/span",
            &["closed", "first_sequence", "last_sequence", "opened"],
        ),
        ("/subjects", &["expected", "seen"]),
        ("/violations", &["count", "positions"]),
        (
            "/violations/positions/0",
            &["event_sequence", "window_sequence"],
        ),
        ("/watched", &["count", "first", "last", "unclassified"]),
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
    assert_eq!(objects.len(), 12);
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
        ("violation-not-ended", "violation"),
        ("incomplete", "incomplete"),
        ("incomplete-readings", "incomplete"),
        ("incomplete-no-window", "incomplete"),
    ] {
        let result = result(name);
        assert_eq!(result["outcome"], outcome, "{name}");
        assert_accepted(&results, name, &result);
        assert_reader_rules(name, &result);
    }
    // The source of this one counted its windows as FR-067 says.
    let readings = result("incomplete-readings");
    assert_eq!(readings["subjects"], readings["events"]);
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
    let versions = [RESULT_V1, RESULT].map(validator);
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
        assert_refused_by_both(&versions, name, &document, path);
    }
}

#[test]
#[trace("FR-061-AC-10")]
fn a_result_with_a_number_or_reason_of_another_outcome_is_refused() {
    let versions = [RESULT_V1, RESULT].map(validator);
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
        assert_refused_by_both(&versions, &format!("{name} {path}"), &document, path);
    }
}

#[test]
fn version_1_requires_a_list_of_reasons() {
    // FR-061 (Outputs): reasons are a closed list, including in version 1.
    let results = validator(RESULT_V1);
    let mut incomplete = read_json(&monitoring("results/v1/incomplete-no-window.json"));
    // With a gap and no window, both related rules require a reason instead
    // of ruling one out. That lets this case isolate the list type check.
    incomplete["gaps"] = json!({"count": 1, "ranges": [{"first": 45, "last": 45}]});
    incomplete["reasons"] = json!(["no_window", "sequence_gap"]);
    assert_accepted(&results, "version 1 gap without a window", &incomplete);
    assert_refused(
        &results,
        "a reason supplied as a string",
        &with(&incomplete, "", "reasons", json!("sequence_gap")),
        "/reasons",
        "",
    );
}

#[test]
fn version_2_refuses_faults_when_no_reading_was_observed() {
    // FR-061 (The tool that writes the result): faults are empty for
    // nothing_observed, even though reading sessions can report faults.
    let results = validator(RESULT);
    let reading = with(
        &result("nothing-observed"),
        "",
        "record",
        json!("numbered-reading-event/v1"),
    );
    assert_accepted(&results, "nothing observed in a reading session", &reading);
    assert_refused(
        &results,
        "nothing observed with a reading fault",
        &with(&reading, "", "faults", json!(["late"])),
        "/faults",
        "",
    );
}

/// Each case is a valid result with one member of version 2 replaced.
#[test]
#[trace("FR-061-AC-23")]
fn a_result_whose_new_members_contradict_it_is_refused() {
    let results = validator(RESULT);
    let digest = |digit: &str| json!(format!("sha256:{}", digit.repeat(64)));
    let span = result("pass")["span"].clone();
    let time = json!("2026-03-02T08:01:00+01:00");
    let readings = json!("numbered-reading-event/v1");
    let refused = [
        ("pass", "", "criterion", json!("")),
        ("pass", "", "criterion", json!("one two")),
        ("pass", "", "record", json!("numbered-monitor-event/v2")),
        ("pass", "", "faults", json!(["late"])),
        ("nothing-observed", "", "faults", json!(["late"])),
        ("incomplete", "", "faults", json!(["late"])),
        ("incomplete-readings", "", "faults", json!(["asleep"])),
        ("incomplete-readings", "", "faults", json!(["late", "late"])),
        ("incomplete-readings", "/watched", "unclassified", json!(1)),
        ("incomplete-no-window", "", "span", span),
        ("incomplete-no-window", "/watched", "first", time.clone()),
        ("incomplete-no-window", "/watched", "last", time),
        ("pass", "/span", "first_sequence", json!(0)),
        ("pass", "/lines", "digest", json!("3333")),
        ("pass", "", "ended", json!(false)),
        ("incomplete", "", "ended", json!(false)),
        ("nothing-observed", "", "ended", json!(false)),
        ("violation", "", "ended", json!("no")),
        (
            "pass",
            "",
            "replaces_rule",
            json!([digest("4"), digest("4")]),
        ),
        ("pass", "", "replaces_rule", json!(["4444"])),
    ];
    for (name, object, member, value) in refused {
        let document = with(&result(name), object, member, value.clone());
        let found = refusals(&results, &document);
        let case = format!("{name} {object}/{member} {value}");
        assert!(!found.is_empty(), "{case}");
    }
    // A session over readings can state a fault, but not beside a `pass`.
    let mut passed = with(&result("pass"), "", "record", readings);
    assert_accepted(&results, "readings", &passed);
    passed["faults"] = json!(["late"]);
    assert_refused(&results, "a pass with a fault", &passed, "/faults", "");
    for fault in [
        "cancelled",
        "killed",
        "late",
        "limit",
        "monitor_stopped",
        "no_end",
        "out_of_order",
        "refused",
        "repeated",
        "unclear",
    ] {
        let stated = with(&result("incomplete-readings"), "", "faults", json!([fault]));
        assert_accepted(&results, fault, &stated);
    }
}

#[test]
#[trace("FR-061-AC-24")]
fn a_result_of_version_1_stays_readable_and_is_not_read_as_version_2() {
    let (first, second) = (validator(RESULT_V1), validator(RESULT));
    for name in [
        "pass",
        "nothing-observed",
        "violation",
        "incomplete",
        "incomplete-no-window",
    ] {
        let new = result(name);
        let old = read_json(&monitoring(&format!("results/v1/{name}.json")));
        assert_eq!(old, first_version(&new), "{name}");
        assert_eq!(old.as_object().map(serde_json::Map::len), Some(13));
        assert_accepted(&first, name, &old);
        assert!(!second.is_valid(&old), "{name}");
        assert!(!first.is_valid(&new), "{name}");
        // The name of the version decides, not the members.
        let named = with(&old, "", "schema", json!("monitoring-session-result/v2"));
        assert_refused(
            &second,
            name,
            &named,
            "",
            "\"criterion\" is a required property",
        );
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
            Some("integer" | "boolean") => {}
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

/// The members of two observations that differ.
fn different_members(one: &Value, other: &Value) -> Vec<String> {
    let [one, other] = [one, other].map(|event| {
        let sample = &event["observation"]["sample"];
        sample.as_object().expect("a sample").clone()
    });
    assert_eq!(one.len(), other.len());
    one.into_iter()
        .filter(|(member, value)| other[member] != *value)
        .map(|(member, _)| member)
        .collect()
}

#[test]
#[trace("FR-062-AC-6")]
fn each_unaudited_access_differs_from_a_sound_one_in_one_member() {
    let sound = stream("complete");
    let (access, audit) = (&sound[3], &sound[4]);
    for member in ["actor", "item", "action"] {
        let name = format!("audit-of-other-{member}");
        let events = stream(&name);
        assert_eq!(events.len(), sound.len(), "{name}");
        assert_eq!(events[3], *access, "{name}");
        assert_eq!(different_members(&events[4], audit), [member], "{name}");
        assert_eq!(example(&name).expected.outcome, "violation", "{name}");
    }

    // The unaudited accesses, between the first window and the last close.
    let name = "unwatched-categories";
    let events = stream(name);
    let accesses = &events[3..events.len() - 1];
    let mut classes = BTreeSet::new();
    for event in accesses {
        assert_eq!(different_members(event, access), ["classification"]);
        let class = &event["observation"]["sample"]["classification"]["text"];
        classes.insert(class.as_str().expect("a category"));
    }
    let unwatched = CATEGORIES.iter().copied().chain([""]);
    assert_eq!(
        classes,
        unwatched.filter(|class| *class != "health").collect()
    );
    assert_eq!(example(name).expected.outcome, "pass");
}

#[test]
#[trace("FR-061-AC-3")]
fn a_window_with_a_further_member_is_refused() {
    let events = validator(EVENT);
    let [_, _, close] = first_window();
    for member in ["actor", "item", "writes"] {
        assert_refused(
            &events,
            member,
            &with(&close, "/window", member, json!("u1")),
            "/window",
            &format!("'{member}' was unexpected"),
        );
    }
}

#[test]
#[trace("FR-061-AC-10")]
fn a_result_lists_at_most_100_gaps_and_violations() {
    let versions = [RESULT_V1, RESULT].map(validator);
    let full = result("violation-with-gap");
    for (object, member) in [("/gaps", "ranges"), ("/violations", "positions")] {
        let path = format!("{object}/{member}");
        let entry = full.pointer(&path).expect("a list")[0].clone();
        let listed = |length: usize| {
            let document = with(&full, object, "count", json!(length));
            with(
                &document,
                object,
                member,
                json!(vec![entry.clone(); length]),
            )
        };
        assert_accepted(&versions[1], &path, &listed(100));
        assert_refused_by_both(&versions, &path, &listed(101), &path);
    }
}

#[test]
#[trace("FR-061-AC-23")]
fn a_result_with_an_unknown_outcome_or_reason_is_refused() {
    let versions = [RESULT_V1, RESULT].map(validator);
    let incomplete = result("incomplete");
    for (path, value) in [("/outcome", json!("zz")), ("/reasons/0", json!("zz"))] {
        let mut document = incomplete.clone();
        *document.pointer_mut(path).expect("a member") = value;
        assert_refused_by_both(&versions, path, &document, path);
    }
    // A schema that adds one name must be refused whatever the name is.
    let schemas = schemas();
    let listed = |model: &str| -> BTreeSet<String> {
        let names = schemas[&format!("{BASE}{model}.json")]["enum"].as_array();
        let names = names.expect("a closed list").iter();
        names
            .map(|name| name.as_str().unwrap().to_owned())
            .collect()
    };
    let set = |names: &str| -> BTreeSet<String> { names.split(' ').map(str::to_owned).collect() };
    assert_eq!(
        listed("MonitoringOutcomeV1"),
        set("pass nothing_observed violation incomplete")
    );
    assert_eq!(
        listed("MonitoringRecordV1"),
        set("numbered-monitor-event/v1 numbered-sink-event/v1 numbered-reading-event/v1")
    );
    assert_eq!(
        listed("MonitoringFaultV1"),
        set(
            "cancelled killed late limit monitor_stopped no_end out_of_order refused repeated unclear"
        )
    );
    assert_eq!(
        listed("MonitoringReasonV1"),
        set(
            "rule_violated no_subject_event sequence_gap sequence_conflict event_refused \
             window_mismatch stream_cut no_window verdict_undecided monitor_failed rule_changed"
        )
    );
}

/// Each count at `paths` of the valid `document` takes 0 to 9007199254740991.
#[track_caller]
fn assert_counts_are_bounded(schema: &Validator, document: &Value, paths: &[String]) {
    let largest = 9_007_199_254_740_991_u64;
    for path in paths {
        let (object, member) = path.rsplit_once('/').expect("a path");
        let set = |count: Value| with(document, object, member, count);
        assert!(document.pointer(path).is_some(), "{path} exists");
        assert!(
            !schema.is_valid(&set(json!("0"))),
            "{path} accepts a string count"
        );
        assert_accepted(schema, path, &set(json!(largest)));
        for (count, bound) in [
            (json!(largest + 1), "greater than the maximum of"),
            (json!(-1), "less than the minimum of 0"),
        ] {
            assert_refused(schema, path, &set(count), path, bound);
        }
    }
}

#[test]
#[trace("FR-061-AC-23")]
fn every_count_of_a_result_and_a_window_close_is_bounded() {
    let owned = |paths: &str| -> Vec<String> { paths.split(' ').map(str::to_owned).collect() };
    let both = "/windows /events/expected /events/seen /subjects/expected /subjects/seen \
                /gaps/count /violations/count";
    let full = result("violation-with-gap");
    assert_counts_are_bounded(&validator(RESULT_V1), &first_version(&full), &owned(both));
    let added = format!("{both} /watched/count /watched/unclassified /lines/count");
    assert_counts_are_bounded(&validator(RESULT), &full, &owned(&added));

    let [_, _, access] = first_window();
    let [_, _, sink] = sink_window();
    let [_, reading, _] = reading_events();
    let writes: Vec<String> = sink["window"]["writes"]
        .as_object()
        .expect("the writes")
        .keys()
        .map(|kind| format!("/window/writes/{kind}"))
        .collect();
    assert_eq!(writes.len(), 8, "a count for each kind of sink");
    for (model, close, paths) in [
        (EVENT, access, owned("/window/events /window/accesses")),
        (SINK_EVENT, sink, [owned("/window/events"), writes].concat()),
        (
            READING_EVENT,
            reading,
            owned("/window/events /window/readings"),
        ),
    ] {
        assert_counts_are_bounded(&validator(model), &close, &paths);
    }
}

#[test]
#[trace("FR-061-AC-4")]
fn a_member_of_an_observation_has_its_type_its_value_and_nothing_else() {
    for (model, [first, ..]) in [(EVENT, first_window()), (SINK_EVENT, sink_window())] {
        let events = validator(model);
        assert_accepted(&events, model, &first);
        let refused = |name: &str, document: &Value| {
            assert!(!events.is_valid(document), "{model}: {name}");
        };
        refused("no sample", &without(&first, "/observation", "sample"));
        refused(
            "beside the sample",
            &with(&first, "/observation", "zz", json!("u1")),
        );
        let sample = first["observation"]["sample"].as_object().expect("sample");
        for (name, member) in sample {
            let object = format!("/observation/sample/{name}");
            for key in member.as_object().expect("an object").keys() {
                refused(
                    &format!("{name} without {key}"),
                    &without(&first, &object, key),
                );
            }
            refused(
                &format!("{name} with a further member"),
                &with(&first, &object, "zz", json!("u1")),
            );
            if member.get("kind").is_some() {
                let other = with(&first, &object, "kind", json!("zz"));
                refused(&format!("{name} of another kind"), &other);
            }
        }
    }
}

#[test]
#[trace("FR-061-AC-7", "FR-061-AC-8", "FR-061-AC-24")]
fn a_result_of_version_1_without_any_one_member_is_refused_by_name() {
    let first = validator(RESULT_V1);
    let full = first_version(&result("violation-with-gap"));
    assert_accepted(&first, "version 1", &full);
    for (object, members) in objects(&full) {
        for member in members {
            assert_refused(
                &first,
                &format!("{object}/{member}"),
                &without(&full, &object, &member),
                &object,
                &format!("\"{member}\" is a required property"),
            );
        }
    }
    let other = with(&full, "", "schema", json!("monitoring-session-result/v2"));
    assert_refused(&first, "another version", &other, "/schema", "");
    for (object, _) in objects(&full) {
        let added = with(&full, &object, "actor", json!("x1"));
        assert_refused(&first, &object, &added, &object, "'actor' was unexpected");
    }
    // Every reason stays listed, so only the repeat can refuse it.
    let versions = [RESULT_V1, RESULT].map(validator);
    let mut twice = result("violation-with-gap");
    let reasons = twice["reasons"].as_array_mut().expect("a list");
    reasons.push(reasons[0].clone());
    assert_refused_by_both(&versions, "a reason twice", &twice, "/reasons");
}

/// Values that a hand edit can leave behind: none of them is a member's value.
fn blanks(found: &Value) -> Vec<Value> {
    let other = |value: Value| (value.is_object() != found.is_object()).then_some(value);
    let mut blanks = vec![Value::Null, json!(""), json!(-1)];
    blanks.extend(other(json!({})));
    blanks
}

#[test]
#[trace("FR-061-AC-4", "FR-061-AC-23")]
fn an_emptied_or_mistyped_member_is_refused() {
    let versions = [RESULT_V1, RESULT].map(validator);
    let full = result("violation-with-gap");
    for (member, found) in full.as_object().expect("an object") {
        for blank in blanks(found) {
            let document = with(&full, "", member, blank.clone());
            let name = format!("{member} {blank}");
            assert!(!versions[1].is_valid(&document), "{name}");
            if !ADDED.contains(&member.as_str()) {
                // `first_version` writes its own `schema`, so blank that one again.
                let mut old = first_version(&document);
                if member == "schema" {
                    old = with(&old, "", member, blank);
                }
                assert!(!versions[0].is_valid(&old), "{name}");
            }
        }
    }
    for wrong in [Value::Null, json!([]), json!("not a result"), json!(0)] {
        for (version, schema) in versions.iter().enumerate() {
            assert_refused(
                schema,
                &format!("non-object version {}", version + 1),
                &wrong,
                "",
                "",
            );
        }
    }
    let passed = result("pass");
    for wrong in [Value::Null, json!("not a list"), json!(-1), json!({})] {
        let document = with(&passed, "", "reasons", wrong.clone());
        assert_refused_by_both(
            &versions,
            &format!("pass with mistyped reasons {wrong}"),
            &document,
            "/reasons",
        );
    }
    for (model, [first, ..]) in [(EVENT, first_window()), (SINK_EVENT, sink_window())] {
        let events = validator(model);
        let sample = &first["observation"]["sample"];
        for blank in [Value::Null, json!({}), json!([]), json!("u1")] {
            let document = with(&first, "/observation", "sample", blank.clone());
            assert!(!events.is_valid(&document), "{model}: sample {blank}");
            for member in sample.as_object().expect("sample").keys() {
                let document = with(&first, "/observation/sample", member, blank.clone());
                assert!(!events.is_valid(&document), "{model}: {member} {blank}");
            }
        }
    }
}
