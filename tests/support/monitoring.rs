//! The shipped schemas of FR-061, FR-063 and FR-067, and the lines of the example streams that the
//! crate `agent-ix-monitoring-contracts` exports.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use agent_ix_monitoring_contracts::{
    EXAMPLES, Example, READING_EXAMPLES, SINK_EXAMPLES, SinkExample,
};
use jsonschema::{Registry, Validator};
use serde_json::{Value, json};

use super::session::{Contract, Line};
use super::{fixtures, root};

pub const BASE: &str = "https://schemas.agent-ix.org/agent-ix/spec-objects-security/";
pub const EVENT: &str = "NumberedMonitorEventV1";
pub const SINK_EVENT: &str = "NumberedSinkEventV1";
pub const READING_EVENT: &str = "NumberedReadingEventV1";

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

pub fn example(name: &str) -> &'static Example {
    EXAMPLES
        .iter()
        .find(|example| example.name == name)
        .unwrap_or_else(|| panic!("no example {name}"))
}

/// The lines of an example stream; `events` is the validator of the event of
/// `contract`.
pub fn lines(events: &Validator, example: &Example, contract: &Contract) -> Vec<Line> {
    example
        .stream
        .lines()
        .map(|line| {
            Line::read(line.as_bytes(), example.source, contract, |event| {
                events.is_valid(event)
            })
        })
        .collect()
}

pub fn sink_example(name: &str) -> &'static SinkExample {
    SINK_EXAMPLES
        .iter()
        .find(|sink| sink.example.name == name)
        .unwrap_or_else(|| panic!("no example {name}"))
}

pub fn reading_example(name: &str) -> &'static Example {
    READING_EXAMPLES
        .iter()
        .find(|example| example.name == name)
        .unwrap_or_else(|| panic!("no example {name}"))
}

/// The contract of a session for a monitor request over sink events.
pub fn sink_contract(request: &str) -> Contract {
    let request: Value = serde_json::from_str(request).expect("a monitor request");
    let clause = request["request"]["clauses"][0]["name"]
        .as_str()
        .expect("a clause name");
    Contract::of_sink_clause(clause).expect("a clause name with kinds")
}
