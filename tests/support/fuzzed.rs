//! What has to be true for every input of the fuzz targets. `fuzz/` calls these
//! functions with random inputs, and `tests/fuzz_regressions.rs` with stored ones.

#![allow(dead_code)]

use std::fs;
use std::path::Path;

use agent_ix_flow_monitor::{REQUEST_FILE, RULE_FILE, check, generate, kinds};
use agent_ix_monitoring_contracts::{
    ENDED, EVENT_SCHEMA_ID, EXTERNAL_SCHEMA_IDS, SCHEMAS, SINK_EVENT_SCHEMA_ID, Verdict,
};
use jsonschema::{Registry, Validator};
use serde_json::{Value, json};

use crate::compare::same_session;
use crate::support::session::{Contract, Line, Time};

/// The schemas of the two events.
pub struct Readers {
    access: Validator,
    sink: Validator,
}

impl Readers {
    /// `root` is the repository, with semantic-core installed.
    pub fn new(root: &Path) -> Self {
        let mut schemas: Vec<(String, Value)> = SCHEMAS
            .iter()
            .map(|(id, text)| {
                let schema = serde_json::from_str(text).expect("a schema");
                ((*id).to_owned(), schema)
            })
            .collect();
        let core = root.join("node_modules/@agent-ix/semantic-core/generated/json-schema");
        for id in EXTERNAL_SCHEMA_IDS {
            let name = id.rsplit('/').next().expect("a file name");
            let text = fs::read_to_string(core.join(name)).expect("run `make install`");
            schemas.push((
                (*id).to_owned(),
                serde_json::from_str(&text).expect("a schema"),
            ));
        }
        let registry = Registry::new()
            .extend(schemas)
            .expect("schema ids")
            .prepare()
            .expect("every $ref resolves offline");
        let validator = |id: &str| {
            jsonschema::options()
                .with_registry(&registry)
                .build(&json!({ "$ref": id }))
                .expect("compile the schema")
        };
        Self {
            access: validator(EVENT_SCHEMA_ID),
            sink: validator(SINK_EVENT_SCHEMA_ID),
        }
    }

    /// Reads the stream in each contract, with and without a period.
    pub fn stream(&self, data: &[u8]) {
        let source = data
            .split(|byte| *byte == b'\n')
            .find_map(|line| serde_json::from_slice::<Value>(line).ok())
            .and_then(|event| event["source"].as_str().map(str::to_owned))
            .unwrap_or_else(|| "ward-records".to_owned());
        let ended = Time::parse(ENDED);
        let sinks = [vec![5, 6], (1..=8).collect()].map(Contract::Sink);
        for contract in [Contract::Access].into_iter().chain(sinks) {
            let is_access = matches!(contract, Contract::Access);
            let schema = if is_access { &self.access } else { &self.sink };
            let read =
                |text: &[u8]| Line::read(text, &source, &contract, |event| schema.is_valid(event));
            // A line break after the last line does not make an empty line.
            let text = data.strip_suffix(b"\n").unwrap_or(data);
            let lines: Vec<Line> = if data.is_empty() {
                Vec::new()
            } else {
                text.split(|byte| *byte == b'\n').map(read).collect()
            };
            for (line, text) in lines.iter().zip(text.split(|byte| *byte == b'\n')) {
                if let Line::Event(event) = line {
                    accepted_line(text, event.number, &read);
                }
            }
            let mut times: Vec<&Time> = lines
                .iter()
                .filter_map(|line| match line {
                    Line::Event(event) => event.window.as_ref().map(|it| [&it.opened, &event.time]),
                    Line::Refused => None,
                })
                .flatten()
                .collect();
            times.sort();
            let whole = times.first().zip(times.last());
            let whole = whole.map(|(start, end)| ((*start).clone(), (*end).clone()));
            for asked in [None, whole] {
                let verdict = |window: &[u64]| match window {
                    [first, _, ..] if first % 3 == 0 => Verdict::Violated {
                        event_sequence: Some(*first),
                    },
                    [.., close] if close % 7 == 0 => Verdict::Undecided,
                    _ => Verdict::Holds,
                };
                same_session(&lines, &contract, asked, &ended, false, verdict)
                    .unwrap_or_else(|why| panic!("{why}"));
            }
        }
        // FR-063: no event is one of both contracts, so a session of the one
        // contract refuses each line that the other one accepts.
        for line in data.split(|byte| *byte == b'\n') {
            if let Ok(event) = serde_json::from_slice::<Value>(line) {
                assert!(!(self.access.is_valid(&event) && self.sink.is_valid(&event)));
            }
        }
    }
}

/// FR-061: a line that is read is exactly one object without a repeated member.
fn accepted_line(text: &[u8], number: u64, read: &impl Fn(&[u8]) -> Line) {
    let event: Value = serde_json::from_slice(text).expect("an accepted line is JSON");
    assert_eq!(event["sequence"].as_u64(), Some(number));
    let start = text.iter().position(|byte| *byte == b'{');
    let rest = &text[start.expect("an object") + 1..];
    let repeated = [format!("{{\"sequence\":{number},").as_bytes(), rest].concat();
    for damaged in [repeated, [text, text].concat(), [text, b"}"].concat()] {
        assert!(
            matches!(read(&damaged), Line::Refused),
            "accepted: {}",
            String::from_utf8_lossy(&damaged)
        );
    }
}

/// Generates each rule of the report. What is generated is one request for the
/// clause of the rule, and no name of the report leaves its string or comment.
pub fn flow_report(data: &[u8]) {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    let names: Vec<String> = serde_json::from_str::<Value>(text)
        .ok()
        .and_then(|report| {
            let rules = report["rules"].as_array()?.iter();
            Some(
                rules
                    .filter_map(|rule| rule["name"].as_str().map(str::to_owned))
                    .collect(),
            )
        })
        .unwrap_or_else(|| vec!["health-in-log".to_owned()]);
    for name in names.iter().take(8) {
        let Ok(files) = generate(text, name) else {
            continue;
        };
        let request: Value = serde_json::from_str(&files.request).expect("a JSON request");
        let request = &request["request"];
        assert_eq!(request["program"]["source"]["identity"], **name);
        let clause = request["clauses"][0]["name"].as_str().expect("a clause");
        assert!(kinds(clause).is_some(), "{clause}");
        assert!(files.rule.is_ascii(), "{}", files.rule);
        for word in ["temporal ", "function Denied ", "record "] {
            let found = files.rule.lines().filter(|line| line.starts_with(word));
            assert_eq!(found.count(), 1, "{word}: {}", files.rule);
        }
        assert!(files.rule.contains(&format!("temporal {clause} using t ")));
        for line in files.rule.lines() {
            assert!(line.matches('"').count().is_multiple_of(2), "{line}");
        }
        let same = check(
            text,
            name,
            Some(files.rule.as_bytes()),
            Some(files.request.as_bytes()),
        );
        assert_eq!(same.expect("a rule"), Vec::<&str>::new());
        let changed = check(text, name, Some(b""), None).expect("a rule");
        assert_eq!(changed, [RULE_FILE, REQUEST_FILE]);
    }
}
