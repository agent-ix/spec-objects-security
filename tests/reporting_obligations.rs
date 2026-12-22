//! Versioned source-clause reporting obligation data (FR-051).

use std::collections::BTreeSet;

use ix_trace_rs::trace;
use serde_json::{Value, json};

fn pack(text: &str) -> Value {
    serde_json::from_str(text).expect("source clause set is valid JSON")
}

fn clause<'a>(set: &'a Value, id: &str) -> &'a Value {
    set["clauses"]
        .as_array()
        .expect("clause array")
        .iter()
        .find(|value| value["id"] == id)
        .unwrap_or_else(|| panic!("source clause {id} exists"))
}

fn obligations<'a>(clause: &'a Value) -> &'a [Value] {
    clause["reportingObligations"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

fn obligation<'a>(clause: &'a Value, regime: &str, stage: &str) -> &'a Value {
    obligations(clause)
        .iter()
        .find(|value| value["regime"] == regime && value["stage"] == stage)
        .unwrap_or_else(|| panic!("obligation {regime}/{stage} exists"))
}

fn all_reporting_sets() -> [Value; 3] {
    [
        pack(include_str!(
            "../spec_objects_security/clauses/eu-cra-2024-2847.json"
        )),
        pack(include_str!(
            "../spec_objects_security/clauses/nis2-2024-2690.json"
        )),
        pack(include_str!(
            "../spec_objects_security/clauses/nerc-cip-software-2026.json"
        )),
    ]
}

#[trace("FR-051-AC-1", "FR-051-AC-5")]
#[test]
fn every_current_reporting_item_has_required_versioned_fields_and_unique_rule_key() {
    let mut keys = BTreeSet::new();
    for set in all_reporting_sets() {
        assert_eq!(set["reportingObligationSchema"], "quoin.reporting-packs/v1");
        for source_clause in set["clauses"].as_array().expect("clauses") {
            for rule in obligations(source_clause) {
                assert!(
                    rule["regime"]
                        .as_str()
                        .is_some_and(|value| !value.is_empty())
                );
                assert!(
                    rule["stage"]
                        .as_str()
                        .is_some_and(|value| !value.is_empty())
                );
                assert!(
                    rule["recipient"]
                        .as_str()
                        .is_some_and(|value| !value.is_empty())
                );
                assert!(!rule["contents"].as_array().expect("contents").is_empty());
                assert!(rule["deadline"]["kind"].as_str().is_some());
                assert!(keys.insert((
                    rule["regime"].as_str().expect("regime").to_owned(),
                    rule["stage"].as_str().expect("stage").to_owned(),
                )));
            }
        }
    }
    assert!(!keys.is_empty());
}

#[trace("FR-051-AC-2")]
#[test]
fn cra_reporting_stages_are_attached_to_their_article_14_clauses() {
    let [set, _, _] = all_reporting_sets();
    assert_eq!(set["authority"], "eu");
    assert_eq!(set["id"], "cra-2024-2847");
    assert_eq!(set["version"], "2024-11-20");

    let exploited = "cra-exploited-vulnerability";
    let severe = "cra-severe-incident";
    assert_eq!(
        obligation(clause(&set, "Art14(2)(a)"), exploited, "CRA early warning")["deadline"],
        json!({"kind":"aware_hours","hours":24})
    );
    assert_eq!(
        obligation(clause(&set, "Art14(2)(b)"), exploited, "CRA notification")["conditions"],
        json!(["information_not_already_provided"])
    );
    assert_eq!(
        obligation(clause(&set, "Art14(2)(c)"), exploited, "CRA final report")["conditions"],
        json!([
            "information_not_already_provided",
            "fix_or_mitigation_available"
        ])
    );
    assert_eq!(
        obligation(clause(&set, "Art14(4)(c)"), severe, "CRA final report")["deadline"]["kind"],
        "after_notification_month"
    );
    assert_eq!(
        obligations(clause(&set, "Art14(6)")).len(),
        2,
        "the same source clause owns requested updates for both CRA regimes"
    );
    assert_eq!(
        obligation(clause(&set, "Art14(8)"), severe, "CRA user notice")["deadline"]["kind"],
        "no_deadline"
    );
}

#[trace("FR-051-AC-3")]
#[test]
fn nis2_final_report_branches_are_mutually_exclusive_at_the_regular_due_time() {
    let [_, set, _] = all_reporting_sets();
    assert_eq!(set["authority"], "eu");
    assert_eq!(set["id"], "nis2-2024-2690");
    assert_eq!(set["version"], "2024-10-17");
    let regime = "nis2-significant-incident";

    assert_eq!(
        obligation(clause(&set, "23.4(b)"), regime, "NIS2 notification")["deadline"],
        json!({"kind":"trust_aware_hours","ordinaryHours":72,"trustHours":24})
    );
    assert_eq!(
        obligation(clause(&set, "23.4(d)"), regime, "NIS2 final report")["conditions"],
        json!(["incident_not_ongoing_at_regular_final_due"])
    );
    assert_eq!(
        obligation(clause(&set, "23.4(e)"), regime, "NIS2 progress report")["deadline"]["kind"],
        "after_notification_month"
    );
    assert_eq!(
        obligation(
            clause(&set, "23.4(e)"),
            regime,
            "NIS2 final report after handling"
        )["deadline"]["kind"],
        "handled_month"
    );
    for rule in obligations(clause(&set, "23.4(e)")) {
        assert_eq!(
            rule["conditions"],
            json!(["incident_ongoing_at_regular_final_due"])
        );
    }
}

#[trace("FR-051-AC-4")]
#[test]
fn cip008_uses_the_determined_at_trigger_and_cites_r4_parts() {
    let [_, _, set] = all_reporting_sets();
    assert_eq!(set["authority"], "nerc");
    assert_eq!(set["id"], "cip-software");
    assert_eq!(set["version"], "2026-12-21");
    let source_clause = clause(&set, "CIP-008-6-R4");
    assert_eq!(obligations(source_clause).len(), 4);

    let reportable = obligation(
        source_clause,
        "cip008-reportable",
        "CIP-008 initial notification",
    );
    let attempt = obligation(
        source_clause,
        "cip008-attempt",
        "CIP-008 initial notification",
    );
    assert_eq!(
        reportable["deadline"],
        json!({"kind":"determination_hours","hours":1})
    );
    assert_eq!(attempt["deadline"]["kind"], "cip_attempt_next_day");
    assert_eq!(
        reportable["citations"],
        json!(["R4 Part 4.1", "R4 Part 4.2"])
    );
    assert_eq!(attempt["citations"], json!(["R4 Part 4.1", "R4 Part 4.2"]));
    for regime in ["cip008-reportable", "cip008-attempt"] {
        let update = obligation(source_clause, regime, "CIP-008 update");
        assert_eq!(
            update["deadline"],
            json!({"kind":"information_days","days":7})
        );
        assert_eq!(
            update["conditions"],
            json!(["new_or_changed_attribute_determined"])
        );
        assert_eq!(update["citations"], json!(["R4 Part 4.1", "R4 Part 4.3"]));
    }
}

#[trace("FR-051-AC-1")]
#[test]
fn emitted_reporting_schemas_are_sealed_and_cover_the_deadline_union() {
    let obligation_schema: Value = serde_json::from_str(include_str!(
        "../spec_objects_security/schemas/ReportingObligationV1.json"
    ))
    .expect("reporting obligation schema");
    let deadline_schema: Value = serde_json::from_str(include_str!(
        "../spec_objects_security/schemas/ReportingDeadlineV1.json"
    ))
    .expect("reporting deadline schema");
    for field in ["regime", "stage", "deadline", "recipient", "contents"] {
        assert!(
            obligation_schema["required"]
                .as_array()
                .unwrap()
                .contains(&json!(field))
        );
        assert!(obligation_schema["properties"].get(field).is_some());
    }
    assert_eq!(
        obligation_schema["properties"]["deadline"]["$ref"],
        "https://schemas.agent-ix.org/agent-ix/spec-objects-security/ReportingDeadlineV1.json"
    );
    let variants = deadline_schema["anyOf"]
        .as_array()
        .expect("tagged deadline variants");
    assert_eq!(variants.len(), 10);
    assert!(obligation_schema["unevaluatedProperties"].is_object());
    for variant in variants {
        let schema_path = variant["$ref"].as_str().expect("deadline schema ref");
        let schema_name = schema_path.rsplit('/').next().expect("schema filename");
        let schema: Value = serde_json::from_str(
            &std::fs::read_to_string(format!("spec_objects_security/schemas/{schema_name}"))
                .expect("deadline variant schema exists"),
        )
        .expect("deadline variant schema parses");
        assert_eq!(schema["unevaluatedProperties"]["not"], json!({}));
        assert_eq!(
            schema["required"].as_array().unwrap().first(),
            Some(&json!("kind"))
        );
        assert!(schema["properties"]["kind"]["const"].is_string());
    }
}
