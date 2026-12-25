//! FR-062: the crate `agent-ix-monitoring-contracts` exports the files that the
//! module ships and tests, all of them and no other.

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use agent_ix_flow_monitor::MonitorRule;
use agent_ix_monitoring_contracts::{
    EVENT_SCHEMA_ID, EXAMPLES, EXTERNAL_SCHEMA_IDS, Example, READING_EVENT_SCHEMA_ID,
    READING_EXAMPLES, READING_REQUEST, READING_RULE, REQUEST, RESULT_SCHEMA_ID,
    RESULT_V1_SCHEMA_ID, RESULTS_REFUSED, RESULTS_V1, RESULTS_VALID, RULE, SCHEMAS,
    SINK_EVENT_SCHEMA_ID, SINK_EXAMPLES,
};
use ix_trace_rs::trace;
use serde_json::Value;
use sha2::{Digest, Sha256};
use support::flow::{RULES, committed};
use support::monitoring::{BASE, EVENT, READING_EVENT, SINK_EVENT, monitoring, schemas};
use support::root;

/// Every `$ref` in a schema.
fn references<'a>(schema: &'a Value, found: &mut BTreeSet<&'a str>) {
    match schema {
        Value::Object(members) => {
            for (name, member) in members {
                match member.as_str() {
                    Some(target) if name == "$ref" => {
                        found.insert(target);
                    }
                    _ => references(member, found),
                }
            }
        }
        Value::Array(entries) => {
            for entry in entries {
                references(entry, found);
            }
        }
        _ => {}
    }
}

/// The text of each file in a directory of `tests/fixtures/monitoring/`, by name
/// without the extension.
fn files(directory: &str) -> BTreeMap<String, String> {
    fs::read_dir(monitoring(directory))
        .expect("fixtures")
        .map(|entry| entry.expect("entry").path())
        .map(|path| {
            let name = path.file_stem().expect("a name").to_string_lossy();
            (name.into_owned(), fs::read_to_string(&path).expect("text"))
        })
        .collect()
}

fn exported(entries: &[(&str, &str)]) -> BTreeMap<String, String> {
    let found: BTreeMap<String, String> = entries
        .iter()
        .map(|(name, text)| ((*name).to_owned(), (*text).to_owned()))
        .collect();
    assert_eq!(found.len(), entries.len(), "a name is there twice");
    found
}

#[test]
#[trace("FR-062-AC-1", "FR-067-AC-7")]
fn each_schema_has_its_id_as_key_and_is_the_shipped_file() {
    assert_eq!(EVENT_SCHEMA_ID, format!("{BASE}{EVENT}.json"));
    assert_eq!(SINK_EVENT_SCHEMA_ID, format!("{BASE}{SINK_EVENT}.json"));
    let of_readings = format!("{BASE}{READING_EVENT}.json");
    assert_eq!(READING_EVENT_SCHEMA_ID, of_readings);
    for (id, version) in [(RESULT_V1_SCHEMA_ID, 1), (RESULT_SCHEMA_ID, 2)] {
        assert_eq!(id, format!("{BASE}MonitoringSessionResultV{version}.json"));
    }
    for (id, text) in exported(SCHEMAS) {
        let schema: Value = serde_json::from_str(&text).expect("a JSON schema");
        assert_eq!(schema["$id"], id);
        let name = id.strip_prefix(BASE).expect("a schema of this module");
        let shipped = root().join("spec_objects_security/schemas").join(name);
        assert_eq!(text, fs::read_to_string(shipped).expect("shipped"), "{id}");
    }
}

#[test]
#[trace("FR-062-AC-2")]
fn the_schemas_are_those_the_contracts_reach() {
    let held: BTreeMap<&str, Value> = SCHEMAS
        .iter()
        .map(|(id, text)| (*id, serde_json::from_str(text).expect("a JSON schema")))
        .collect();
    let mut open = vec![
        EVENT_SCHEMA_ID,
        SINK_EVENT_SCHEMA_ID,
        READING_EVENT_SCHEMA_ID,
        RESULT_SCHEMA_ID,
        RESULT_V1_SCHEMA_ID,
    ];
    let (mut reached, mut external) = (BTreeSet::new(), BTreeSet::new());
    while let Some(id) = open.pop() {
        let Some(schema) = held.get(id) else {
            external.insert(id);
            continue;
        };
        if reached.insert(id) {
            let mut targets = BTreeSet::new();
            references(schema, &mut targets);
            open.extend(targets);
        }
    }
    assert!(reached.iter().eq(held.keys()), "{reached:#?}");
    let stated: BTreeSet<&str> = EXTERNAL_SCHEMA_IDS.iter().copied().collect();
    assert_eq!(external, stated);
    let installed = schemas();
    for id in EXTERNAL_SCHEMA_IDS {
        assert!(installed.contains_key(*id), "{id}");
        assert!(!id.starts_with(BASE), "{id}");
    }
}

#[test]
#[trace("FR-062-AC-3", "FR-067-AC-7")]
fn every_example_file_is_exported_under_its_name() {
    assert_eq!(exported(RESULTS_VALID), files("results/valid"));
    assert_eq!(exported(RESULTS_REFUSED), files("results/refused"));
    assert_eq!(exported(RESULTS_V1), files("results/v1"));

    let of_sinks = SINK_EXAMPLES.iter().map(|sink| &sink.example);
    let names: BTreeSet<&str> = EXAMPLES
        .iter()
        .chain(of_sinks.clone())
        .chain(READING_EXAMPLES)
        .map(|example| example.name)
        .collect();
    let count = EXAMPLES.len() + SINK_EXAMPLES.len() + READING_EXAMPLES.len();
    assert_eq!(names.len(), count, "a name is there twice");
    let (asked, plain): (Vec<&Example>, Vec<&Example>) =
        EXAMPLES.iter().partition(|example| example.asked.is_some());
    let plain: Vec<(&str, &str)> = plain.iter().map(|it| (it.name, it.stream)).collect();
    let streams = files("streams");
    assert_eq!(exported(&plain), streams);
    for example in asked {
        assert!(
            streams.values().any(|stream| stream == example.stream),
            "{}",
            example.name
        );
    }

    assert!(of_sinks.clone().all(|example| example.asked.is_none()));
    let of_sinks: Vec<(&str, &str)> = of_sinks.map(|it| (it.name, it.stream)).collect();
    assert_eq!(exported(&of_sinks), files("sink-streams"));
    let generated = RULES.map(committed);
    for sink in SINK_EXAMPLES {
        let is_pair =
            |files: &MonitorRule| files.rule == sink.rule && files.request == sink.request;
        assert!(generated.iter().any(is_pair), "{}", sink.example.name);
    }

    let of_readings = READING_EXAMPLES.iter();
    assert!(of_readings.clone().all(|example| example.asked.is_none()));
    let of_readings: Vec<(&str, &str)> = of_readings.map(|it| (it.name, it.stream)).collect();
    assert_eq!(exported(&of_readings), files("reading-streams"));

    let monitors = root().join("spec_objects_security/monitors");
    let of_readings = monitoring("reading-rule");
    for (directory, name, text) in [
        (&monitors, "access_logging.fsl", RULE),
        (&monitors, "request.json", REQUEST),
        (&of_readings, "rule.fsl", READING_RULE),
        (&of_readings, "request.json", READING_REQUEST),
    ] {
        let file = fs::read_to_string(directory.join(name)).expect("monitor file");
        assert_eq!(text, file, "{name}");
    }
}

/// The SHA-256 of the rule file of each `formal_revision`, from 2 on. A change of the
/// rule file adds a row with the next revision and leaves the earlier rows.
const RULE_REVISIONS: &[(u64, &str)] = &[(
    2,
    "b470a10f7595e5c84c7f172b672e739ffd47f2b29dd5223594e7b80ae765ce60",
)];

/// True when `rule` is the text kept for `revision`, and no later revision is kept.
fn is_the_kept_rule(revision: u64, rule: &str) -> bool {
    let digest: String = Sha256::digest(rule.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    RULE_REVISIONS.last() == Some(&(revision, digest.as_str()))
}

#[test]
#[trace("FR-055-AC-21")]
fn a_changed_rule_file_needs_a_new_formal_revision() {
    let request: Value = serde_json::from_str(REQUEST).expect("request");
    let revision = request["request"]["program"]["source"]["formal_revision"]
        .as_u64()
        .expect("formal_revision");
    assert!(
        is_the_kept_rule(revision, RULE),
        "monitors/access_logging.fsl or its formal_revision {revision} changed. Raise \
         formal_revision in monitors/request.json and add its digest to RULE_REVISIONS"
    );

    let weakened = RULE.replace(r#"classification = "health""#, "false");
    assert_ne!(weakened, RULE);
    assert!(!is_the_kept_rule(revision, &weakened));
    assert!(!is_the_kept_rule(revision + 1, RULE));
}

#[test]
#[trace("FR-055-AC-22")]
fn the_shipped_request_is_the_one_the_requirement_shows() {
    let mut request: Value = serde_json::from_str(REQUEST).expect("request");
    request["request"]["program"]["source"]["formal_revision"] = Value::Null;
    assert_eq!(
        request,
        serde_json::json!({"format": "native-monitor/1", "request": {
            "models": [],
            "program": {"source": {"file": "access_logging.fsl", "authority": "agent-ix",
                "identity": "access-logging", "document": "AccessLogging",
                "formal_revision": null}},
            "clocks": {"observations": {"kind": "timed", "unit": "position"}},
            "clauses": [{"name": "AccessIsAudited"}],
            "trace": {"kind": "timed"}}})
    );
}
