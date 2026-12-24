//! FR-005: each flow rule and each required relation of the manifest has a case.
//!
//! The lists are read from the manifest, so a new rule without a case fails here. The
//! case of a rule that can deny something is an invalid case that names its check; the
//! `corpus` suite runs those. The fact rules deny nothing. Their case is what the flow
//! report of the valid corpus holds with the rule and not without it.

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use ix_trace_rs::trace;
use saphyr::{LoadableYamlNode, Yaml};
use serde_json::{Value, json};
use support::flow::{facts, flow_report, security};
use support::{copy_tree, fixtures, members, own_name, scratch};

fn manifest() -> String {
    fs::read_to_string(security().join("manifest.yaml")).expect("the manifest")
}

fn text<'a>(node: &'a Yaml<'_>, key: &str) -> &'a str {
    node.as_mapping_get(key)
        .and_then(Yaml::as_str)
        .unwrap_or_else(|| panic!("no {key} in {node:?}"))
}

/// Whether a flow rule can deny nothing: a condition of `unless_any` asks only for the
/// `id` of the subject, which each document has.
fn is_fact_rule(rule: &Yaml<'_>) -> bool {
    let exceptions = rule.as_mapping_get("unless_any").and_then(Yaml::as_vec);
    exceptions.is_some_and(|conditions| {
        conditions.iter().any(|condition| {
            let path = condition.as_mapping_get("path").and_then(Yaml::as_vec);
            let present = condition.as_mapping_get("present").and_then(Yaml::as_bool);
            path.is_some_and(Vec::is_empty)
                && condition.as_mapping_get("field").and_then(Yaml::as_str) == Some("id")
                && present == Some(true)
        })
    })
}

/// The checks of the rules that can deny something, and the names of the fact rules.
fn rules() -> (Vec<String>, BTreeSet<String>) {
    let manifest = manifest();
    let documents = Yaml::load_from_str(&manifest).expect("a YAML manifest");
    let list = |key: &str| documents[0]["traceability"][key].as_vec().expect("a list");
    let (facts, flow): (Vec<&Yaml>, Vec<&Yaml>) = list("flow_rules")
        .iter()
        .partition(|rule| is_fact_rule(rule));
    let checks = flow
        .into_iter()
        .chain(list("required_relations"))
        .map(|rule| text(rule, "check").to_owned())
        .collect();
    let facts = facts.into_iter().map(|rule| text(rule, "name").to_owned());
    (checks, facts.collect())
}

#[test]
#[trace("FR-005-AC-13")]
fn each_rule_that_can_deny_something_has_an_invalid_case() {
    let named: BTreeSet<String> = fs::read_dir(fixtures().join("invalid"))
        .expect("the invalid cases")
        .map(|case| case.expect("a case").path().join("expected-diagnostic.txt"))
        .flat_map(|path| {
            let text = fs::read_to_string(&path).expect("the expected diagnostic");
            text.lines()
                .map(|line| line.trim().to_owned())
                .collect::<Vec<String>>()
        })
        .collect();
    let (checks, _) = rules();
    assert!(checks.len() > 20, "{checks:?}");
    let without: Vec<&String> = checks
        .iter()
        .filter(|check| !named.contains(&format!("[{check}]")))
        .collect();
    assert!(without.is_empty(), "no invalid case names {without:?}");
    let once: BTreeSet<&String> = checks.iter().collect();
    assert_eq!(once.len(), checks.len(), "two rules share a check");
}

/// What a fact rule puts into the flow report.
struct Facts {
    rule: &'static str,
    archetype: &'static str,
    id: &'static str,
    fields: Value,
    /// An outgoing edge and its target.
    edge: Option<(&'static str, &'static str)>,
}

fn fields(rule: &'static str, archetype: &'static str, id: &'static str, fields: Value) -> Facts {
    Facts {
        rule,
        archetype,
        id,
        fields,
        edge: None,
    }
}

fn edge(
    rule: &'static str,
    archetype: &'static str,
    id: &'static str,
    edge: (&'static str, &'static str),
) -> Facts {
    Facts {
        edge: Some(edge),
        ..fields(rule, archetype, id, json!({}))
    }
}

fn expected_facts() -> Vec<Facts> {
    let activity = |rule, id, of| fields(rule, "processing_activity", id, of);
    vec![
        edge(
            "dossier-processing-activity-scope-facts",
            "processing_activity",
            "PA-001",
            ("scopes", "CONN-001"),
        ),
        activity(
            "dossier-processing-activity-core-facts",
            "PA-001",
            json!({
                "role": "controller",
                "controller": "Example Services Ltd; privacy@example.invalid",
                "home_regions": ["eu"],
            }),
        ),
        activity(
            "dossier-processing-activity-processor-facts",
            "PA-002",
            json!({"processor": "Example Model Provider; privacy@example.invalid"}),
        ),
        activity(
            "dossier-processing-activity-joint-controller-facts",
            "PA-003",
            json!({"joint_controllers": ["Example Partner Ltd; privacy@partner.example.invalid"]}),
        ),
        activity(
            "dossier-processing-activity-representative-facts",
            "PA-003",
            json!({"representative": "Example EU Representative; eu@example.invalid"}),
        ),
        activity(
            "dossier-processing-activity-dpo-facts",
            "PA-003",
            json!({"dpo_contact": "dpo@example.invalid"}),
        ),
        activity(
            "dossier-processing-activity-purpose-facts",
            "PA-001",
            json!({"purposes": ["Respond to customer support requests"]}),
        ),
        activity(
            "dossier-processing-activity-data-subject-facts",
            "PA-001",
            json!({"data_subject_categories": ["Customers"]}),
        ),
        activity(
            "dossier-processing-activity-retention-facts",
            "PA-001",
            json!({"retention": "Support records are retained for the documented support period."}),
        ),
        fields(
            "dossier-data-sink-facts",
            "data_sink",
            "SINK-LLM-COVERED",
            json!({
                "processor": "part_api",
                "audience_roles": ["support_agent"],
                "region": ["eu"],
                "purpose": ["answer-support-requests"],
            }),
        ),
        fields(
            "dossier-classification-title-facts",
            "data_classification",
            "CLASS-001",
            json!({"title": "DataRestricted"}),
        ),
        edge(
            "dossier-part-delivery-facts",
            "part",
            "part_api",
            ("delivers_to", "SINK-LLM-COVERED"),
        ),
    ]
}

/// The flow report of the valid corpus, with this module read from `module`.
fn report_with(module: &Path) -> Value {
    let valid = fixtures().join("valid");
    let repos: Vec<_> = members()
        .into_iter()
        .map(|(repo, dir)| (repo, valid.join(dir)))
        .collect();
    let (_, report) = flow_report(module, &[], &repos, false);
    serde_json::from_str(&report).expect("a JSON report")
}

/// The manifest without one flow rule.
fn without(manifest: &str, rule: &str) -> String {
    let start = manifest
        .find(&format!("  - name: {rule}\n"))
        .expect("the rule");
    let rest = &manifest[start..];
    // The next item or key at the depth of the rule or above.
    let end = rest
        .match_indices('\n')
        .map(|(at, _)| at + 1)
        .find(|at| {
            let line = &rest[*at..];
            line.starts_with("  ") && !line.starts_with("    ")
        })
        .expect("a rule or key after it");
    format!("{}{}", &manifest[..start], &rest[end..])
}

/// The facts of one document, or null.
fn facts_of(report: &mut Value, of: &Facts) -> Value {
    let listed = report["facts"][of.archetype]
        .as_array()
        .is_some_and(|documents| documents.iter().any(|document| document["id"] == of.id));
    if listed {
        facts(report, of.archetype, of.id).clone()
    } else {
        Value::Null
    }
}

fn has_edge(found: &Value, (edge, target): (&str, &str)) -> bool {
    found["edges"].as_array().is_some_and(|edges| {
        edges.iter().any(|found| {
            found["edge"] == edge
                && found["direction"] == "outgoing"
                && found["target"]["id"] == target
        })
    })
}

#[test]
#[trace("FR-005-AC-14", "FR-028-AC-9")]
fn each_fact_rule_puts_its_facts_into_the_flow_report() {
    let (_, names) = rules();
    let expected: BTreeMap<&str, Facts> = expected_facts()
        .into_iter()
        .map(|facts| (facts.rule, facts))
        .collect();
    let with_a_case: BTreeSet<String> = expected.keys().map(|rule| (*rule).to_owned()).collect();
    assert_eq!(names, with_a_case, "the fact rules and the cases differ");

    let manifest = manifest();
    let mut intact = report_with(&security());
    let module = scratch("fact-rules").join(own_name().replace('-', "_"));
    copy_tree(&security(), &module);
    for (rule, case) in &expected {
        let found = facts_of(&mut intact, case);
        fs::write(module.join("manifest.yaml"), without(&manifest, rule)).expect("a manifest");
        let mut report = report_with(&module);
        let left = report["rules"].as_array().expect("rules").len();
        assert_eq!(left + 1, intact["rules"].as_array().expect("rules").len());
        let gone = facts_of(&mut report, case);
        for (field, value) in case.fields.as_object().expect("fields") {
            assert_eq!(found["fields"][field], *value, "{rule}: {field}");
            assert!(gone["fields"][field].is_null(), "{rule}: {field} is there");
        }
        if let Some(edge) = case.edge {
            assert!(has_edge(&found, edge), "{rule}: {found}");
            assert!(!has_edge(&gone, edge), "{rule}: {gone}");
        }
        let denials = intact["denials"].as_array().expect("denials");
        assert!(denials.iter().all(|denial| denial["rule"] != *rule));
    }
}
