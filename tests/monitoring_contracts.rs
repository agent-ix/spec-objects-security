//! FR-061: the shipped schemas of the numbered monitor event and of the
//! monitoring session result, applied to the fixtures in
//! `tests/fixtures/monitoring/`. The schemas of semantic-core come from the
//! package that `make install` installs.

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use ix_trace_rs::trace;
use jsonschema::{Registry, Validator};
use serde_json::{Value, json};
use support::{fixtures, root};

const BASE: &str = "https://schemas.agent-ix.org/agent-ix/spec-objects-security/";
const EVENT: &str = "NumberedMonitorEventV1";
const RESULT: &str = "MonitoringSessionResultV1";

fn read_json(path: &Path) -> Value {
    let text = fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{}: {e}; run `make install`", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Every shipped schema and every semantic-core schema, by `$id`.
fn schemas() -> BTreeMap<String, Value> {
    [
        "spec_objects_security/schemas",
        "node_modules/@agent-ix/semantic-core/generated/json-schema",
    ]
    .iter()
    .flat_map(|dir| {
        let dir = root().join(dir);
        fs::read_dir(&dir)
            .unwrap_or_else(|e| panic!("{}: {e}; run `make install`", dir.display()))
            .map(|entry| entry.expect("schema entry").path())
    })
    .filter(|path| path.extension().is_some_and(|it| it == "json"))
    .map(|path| read_json(&path))
    .filter_map(|schema| Some((schema["$id"].as_str()?.to_owned(), schema)))
    .collect()
}

fn validator(model: &str) -> Validator {
    let registry = Registry::new()
        .extend(schemas())
        .expect("schema ids")
        .prepare()
        .expect("every $ref resolves offline");
    jsonschema::options()
        .with_registry(&registry)
        .build(&json!({ "$ref": format!("{BASE}{model}.json") }))
        .expect("compile the schema")
}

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

fn monitoring(path: &str) -> PathBuf {
    fixtures().join("monitoring").join(path)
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

/// What the numbers and counts of a stream show, by the FR-061 definitions of
/// a duplicate, a gap and a window.
#[derive(Debug, Default, PartialEq, Eq)]
struct Shown {
    missing: Vec<u64>,
    duplicates: Vec<u64>,
    /// The closes whose window is confirmed empty.
    empty: Vec<u64>,
    /// The closes whose access count differs from the accesses received.
    miscounted: Vec<u64>,
    /// The events end inside a window.
    cut: bool,
}

fn number(value: &Value) -> u64 {
    value.as_u64().expect("a number")
}

fn shown(events: &[Value]) -> Shown {
    let mut shown = Shown::default();
    let mut received: BTreeMap<u64, &Value> = BTreeMap::new();
    for event in events {
        let sequence = number(&event["sequence"]);
        if let Some(earlier) = received.insert(sequence, event) {
            assert_eq!(earlier, event, "a duplicate is equal");
            shown.duplicates.push(sequence);
        }
    }
    let closes: Vec<(u64, &Value)> = received
        .iter()
        .filter_map(|(sequence, event)| Some((*sequence, event.get("window")?)))
        .collect();
    let opening = |sequence: u64, window: &Value| sequence - number(&window["events"]);
    let (first, _) = received.first_key_value().expect("an event");
    let (last, _) = received.last_key_value().expect("an event");
    let first = closes
        .first()
        .map_or(*first, |(sequence, window)| opening(*sequence, window))
        .min(*first);
    shown.missing = (first..*last)
        .filter(|sequence| !received.contains_key(sequence))
        .collect();
    for (sequence, window) in &closes {
        let accesses = received
            .range(opening(*sequence, window)..*sequence)
            .filter(|(_, event)| event["observation"]["sample"]["kind"]["integer"] == "0")
            .count();
        if number(&window["events"]) == 0 {
            shown.empty.push(*sequence);
        }
        // A window that lost an event is a gap, whatever its count of accesses.
        let whole = (opening(*sequence, window)..*sequence).all(|it| received.contains_key(&it));
        if whole && number(&window["accesses"]) != accesses as u64 {
            shown.miscounted.push(*sequence);
        }
    }
    shown.cut = closes.last().is_none_or(|(sequence, _)| sequence != last);
    shown
}

#[test]
#[trace("FR-061-AC-6")]
fn the_numbers_and_counts_show_a_loss_a_duplicate_a_cut_and_an_empty_window() {
    let events = validator(EVENT);
    let none = Shown::default;
    let cases = [
        ("complete", none()),
        (
            "lost-event",
            Shown {
                missing: vec![45],
                ..none()
            },
        ),
        (
            "lost-first-event",
            Shown {
                missing: vec![41],
                ..none()
            },
        ),
        (
            "lost-close",
            Shown {
                missing: vec![43],
                ..none()
            },
        ),
        (
            "duplicate",
            Shown {
                duplicates: vec![42],
                ..none()
            },
        ),
        (
            "cut-window",
            Shown {
                cut: true,
                ..none()
            },
        ),
        (
            "empty-window",
            Shown {
                empty: vec![47],
                ..none()
            },
        ),
        (
            "wrong-access-count",
            Shown {
                miscounted: vec![46],
                ..none()
            },
        ),
    ];
    for (name, expected) in cases {
        let stream = stream(name);
        for event in &stream {
            assert_accepted(&events, name, event);
        }
        assert_eq!(shown(&stream), expected, "{name}");
    }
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
        ("violation-without-event", "/events/seen"),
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
