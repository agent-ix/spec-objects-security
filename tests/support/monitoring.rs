//! The shipped schemas of FR-061 and the example streams in
//! `tests/fixtures/monitoring/`, each with the recorded verdict of `fsl monitor`
//! on every window that a session over it runs.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use jsonschema::{Registry, Validator};
use serde_json::{Value, json};

use super::session::{Event, Line, Time, Verdict};
use super::{fixtures, root};

pub const BASE: &str = "https://schemas.agent-ix.org/agent-ix/spec-objects-security/";
pub const EVENT: &str = "NumberedMonitorEventV1";
pub const SOURCE: &str = "ward-records";

pub fn read_json(path: &Path) -> Value {
    let text = fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{}: {e}; run `make install`", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Every shipped schema and every semantic-core schema, by `$id`.
pub fn schemas() -> BTreeMap<String, Value> {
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

pub fn validator(model: &str) -> Validator {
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

pub fn monitoring(path: &str) -> PathBuf {
    fixtures().join("monitoring").join(path)
}

/// The names of the example streams.
pub fn streams() -> BTreeSet<String> {
    fs::read_dir(monitoring("streams"))
        .expect("streams")
        .map(|entry| entry.expect("entry").path())
        .map(|path| path.file_stem().unwrap().to_string_lossy().into_owned())
        .collect()
}

/// The lines of an example stream; `events` is the validator of the event.
pub fn lines(events: &Validator, name: &str) -> Vec<Line> {
    fs::read_to_string(monitoring(&format!("streams/{name}.jsonl")))
        .expect("stream fixture")
        .lines()
        .map(|line| {
            serde_json::from_str::<Value>(line)
                .ok()
                .filter(|event| events.is_valid(event) && event["source"] == SOURCE)
                .map_or(Line::Refused, |event| Line::Event(Event::read(&event)))
        })
        .collect()
}

/// The time at which the example sessions end.
pub fn ended() -> Time {
    Time::parse("2026-03-02T09:00:00+01:00")
}

/// The verdicts of `verdicts.json`: by stream, and in it by the number of the
/// window close. `make monitor-integration` compares them with `fsl monitor`.
pub fn recorded() -> BTreeMap<String, BTreeMap<u64, Verdict>> {
    let verdict = |verdict: &Value| match verdict["category"].as_str() {
        Some("success") => Verdict::Holds,
        Some("violation") => Verdict::Violated(verdict["event_sequence"].as_u64().expect("event")),
        _ => panic!("no verdict: {verdict}"),
    };
    read_json(&monitoring("verdicts.json"))
        .as_object()
        .expect("streams")
        .iter()
        .map(|(stream, windows)| {
            let windows = windows.as_object().expect("windows").iter();
            let windows =
                windows.map(|(close, it)| (close.parse().expect("a number"), verdict(it)));
            (stream.clone(), windows.collect())
        })
        .collect()
}
