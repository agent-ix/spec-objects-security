//! FR-062: the crate `agent-ix-monitoring-contracts` exports the files that the
//! module ships and tests, all of them and no other.

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use agent_ix_flow_monitor::MonitorRule;
use agent_ix_monitoring_contracts::{
    EVENT_SCHEMA_ID, EXAMPLES, EXTERNAL_SCHEMA_IDS, Example, REQUEST, RESULT_SCHEMA_ID,
    RESULTS_REFUSED, RESULTS_VALID, RULE, SCHEMAS, SINK_EVENT_SCHEMA_ID, SINK_EXAMPLES,
};
use ix_trace_rs::trace;
use serde_json::Value;
use support::flow::{RULES, committed};
use support::monitoring::{BASE, EVENT, SINK_EVENT, monitoring, schemas};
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
#[trace("FR-062-AC-1")]
fn each_schema_has_its_id_as_key_and_is_the_shipped_file() {
    assert_eq!(EVENT_SCHEMA_ID, format!("{BASE}{EVENT}.json"));
    assert_eq!(SINK_EVENT_SCHEMA_ID, format!("{BASE}{SINK_EVENT}.json"));
    assert_eq!(
        RESULT_SCHEMA_ID,
        format!("{BASE}MonitoringSessionResultV1.json")
    );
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
fn the_schemas_are_those_the_three_contracts_reach() {
    let held: BTreeMap<&str, Value> = SCHEMAS
        .iter()
        .map(|(id, text)| (*id, serde_json::from_str(text).expect("a JSON schema")))
        .collect();
    let mut open = vec![EVENT_SCHEMA_ID, SINK_EVENT_SCHEMA_ID, RESULT_SCHEMA_ID];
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
#[trace("FR-062-AC-3")]
fn every_example_file_is_exported_under_its_name() {
    assert_eq!(exported(RESULTS_VALID), files("results/valid"));
    assert_eq!(exported(RESULTS_REFUSED), files("results/refused"));

    let of_sinks = SINK_EXAMPLES.iter().map(|sink| &sink.example);
    let names: BTreeSet<&str> = EXAMPLES
        .iter()
        .chain(of_sinks.clone())
        .map(|example| example.name)
        .collect();
    let count = EXAMPLES.len() + SINK_EXAMPLES.len();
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

    let monitors = root().join("spec_objects_security/monitors");
    for (name, text) in [("access_logging.fsl", RULE), ("request.json", REQUEST)] {
        let shipped = fs::read_to_string(monitors.join(name)).expect("monitor file");
        assert_eq!(text, shipped, "{name}");
    }
}

/// The text of the shipped rule file for each value of `formal_revision`, as its
/// FNV-1a hash. Revision 1 stood for two texts. When the rule changes, raise
/// the revision in the request and add a line. Do not change one.
const REVISIONS: &[(u64, u64)] = &[(2, 0x3bf4_10a4_8404_1232)];

/// The 64-bit FNV-1a hash.
fn fnv1a(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

#[test]
#[trace("FR-055-AC-21")]
fn a_changed_rule_has_a_new_revision() {
    let request: Value = serde_json::from_str(REQUEST).expect("a JSON request");
    let revision = request["request"]["program"]["source"]["formal_revision"]
        .as_u64()
        .expect("a revision");
    assert!(REVISIONS.is_sorted_by(|left, right| left.0 < right.0));
    assert_eq!(
        REVISIONS.last(),
        Some(&(revision, fnv1a(RULE))),
        "the rule text changed: raise `formal_revision` and record the new text"
    );
}
