//! Versioned source-clause reporting obligation data (FR-051).

mod support;

use std::collections::BTreeSet;

use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::monitoring::validator;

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

fn obligations(clause: &Value) -> &[Value] {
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
    let mut source_clauses = BTreeSet::new();
    for set in all_reporting_sets() {
        assert_eq!(set["reportingObligationSchema"], "reporting-packs/v1");
        for field in ["authority", "id", "version"] {
            assert!(set[field].as_str().is_some_and(|value| !value.is_empty()));
        }
        for source_clause in set["clauses"].as_array().expect("clauses") {
            let clause_id = source_clause["id"].as_str().expect("source clause id");
            assert!(!clause_id.trim().is_empty());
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
                let contents = rule["contents"].as_array().expect("contents");
                assert!(!contents.is_empty());
                assert!(
                    contents
                        .iter()
                        .all(|item| item.as_str().is_some_and(|text| !text.trim().is_empty()))
                );
                let source_reference = format!(
                    "{}/{}/{}#{}",
                    set["authority"].as_str().unwrap(),
                    set["id"].as_str().unwrap(),
                    set["version"].as_str().unwrap(),
                    clause_id
                );
                source_clauses.insert(source_reference);
                assert!(rule["deadline"]["kind"].as_str().is_some());
                assert!(keys.insert((
                    rule["regime"].as_str().expect("regime").to_owned(),
                    rule["stage"].as_str().expect("stage").to_owned(),
                )));
            }
        }
    }
    assert!(!keys.is_empty());
    assert_eq!(
        source_clauses,
        [
            "eu/cra-2024-2847/2024-11-20-data2#Art14(2)(a)",
            "eu/cra-2024-2847/2024-11-20-data2#Art14(2)(b)",
            "eu/cra-2024-2847/2024-11-20-data2#Art14(2)(c)",
            "eu/cra-2024-2847/2024-11-20-data2#Art14(4)(a)",
            "eu/cra-2024-2847/2024-11-20-data2#Art14(4)(b)",
            "eu/cra-2024-2847/2024-11-20-data2#Art14(4)(c)",
            "eu/cra-2024-2847/2024-11-20-data2#Art14(6)",
            "eu/cra-2024-2847/2024-11-20-data2#Art14(8)",
            "eu/nis2-2024-2690/2024-10-17-data2#23.1",
            "eu/nis2-2024-2690/2024-10-17-data2#23.4(a)",
            "eu/nis2-2024-2690/2024-10-17-data2#23.4(b)",
            "eu/nis2-2024-2690/2024-10-17-data2#23.4(c)",
            "eu/nis2-2024-2690/2024-10-17-data2#23.4(d)",
            "eu/nis2-2024-2690/2024-10-17-data2#23.4(e)",
            "nerc/cip-software/2026-12-23-data2#CIP-008-6-R4",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect()
    );
}

#[trace("FR-051-AC-2")]
#[test]
fn cra_reporting_stages_are_attached_to_their_article_14_clauses() {
    let [set, _, _] = all_reporting_sets();
    assert_eq!(set["authority"], "eu");
    assert_eq!(set["id"], "cra-2024-2847");
    assert_eq!(set["version"], "2024-11-20-data2");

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
        "after_report_months"
    );
    assert_eq!(
        obligations(clause(&set, "Art14(6)")).len(),
        2,
        "the same source clause owns requested updates for both CRA regimes"
    );
    for item in obligations(clause(&set, "Art14(6)")) {
        assert!(
            item["recipient"]
                .as_str()
                .unwrap()
                .contains("initially received")
        );
        assert_eq!(item["deadline"]["kind"], "on_request");
    }
    assert!(
        obligation(clause(&set, "Art14(2)(a)"), exploited, "CRA early warning")["note"]
            .as_str()
            .unwrap()
            .contains("without undue delay")
    );
    assert!(
        obligation(clause(&set, "Art14(4)(b)"), severe, "CRA notification")["note"]
            .as_str()
            .unwrap()
            .contains("without undue delay")
    );
    assert_eq!(
        obligation(clause(&set, "Art14(8)"), severe, "CRA user notice")["deadline"]["kind"],
        "no_deadline"
    );
    let user_notice = obligation(clause(&set, "Art14(8)"), severe, "CRA user notice");
    assert!(
        user_notice["note"]
            .as_str()
            .unwrap()
            .contains("impacted users without undue delay")
    );
    assert!(
        user_notice["note"]
            .as_str()
            .unwrap()
            .contains("all users is conditional")
    );
}

#[trace("FR-051-AC-3")]
#[test]
fn nis2_final_report_branches_are_mutually_exclusive_at_the_regular_due_time() {
    let [_, set, _] = all_reporting_sets();
    assert_eq!(set["authority"], "eu");
    assert_eq!(set["id"], "nis2-2024-2690");
    assert_eq!(set["version"], "2024-10-17-data2");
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
        "after_report_months"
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
    let handled = obligation(
        clause(&set, "23.4(e)"),
        regime,
        "NIS2 final report after handling",
    );
    assert_eq!(handled["contents"].as_array().unwrap().len(), 4);
    assert!(
        obligation(clause(&set, "23.4(b)"), regime, "NIS2 notification")["note"]
            .as_str()
            .unwrap()
            .contains("impacts provision of its trust services")
    );
}

#[trace("FR-051-AC-3")]
#[test]
fn nis2_asks_for_a_notice_to_service_recipients_without_a_fixed_period() {
    let [_, set, _] = all_reporting_sets();
    let rule = obligation(
        clause(&set, "23.1"),
        "nis2-significant-incident",
        "NIS2 recipient notice",
    );
    assert_eq!(rule["deadline"], json!({"kind":"no_deadline"}));
    assert_eq!(rule["recipientKinds"], json!(["customer"]));
    let note = rule["note"].as_str().unwrap();
    assert!(note.contains("Where appropriate"));
    assert!(note.contains("without undue delay"));
}

#[trace("FR-051-AC-4")]
#[test]
fn cip008_uses_the_determined_at_trigger_and_cites_r4_parts() {
    let [_, _, set] = all_reporting_sets();
    assert_eq!(set["authority"], "nerc");
    assert_eq!(set["id"], "cip-software");
    assert_eq!(set["version"], "2026-12-23-data2");
    let source_clause = clause(&set, "CIP-008-6-R4");
    assert_eq!(obligations(source_clause).len(), 8);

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
    // Each recipient is owed its own notice, so each has its own stage.
    for regime in ["cip008-reportable", "cip008-attempt"] {
        for (stage, nccic_stage) in [
            (
                "CIP-008 initial notification",
                "CIP-008 NCCIC initial notification",
            ),
            ("CIP-008 update", "CIP-008 NCCIC update"),
        ] {
            let eisac = obligation(source_clause, regime, stage);
            let nccic = obligation(source_clause, regime, nccic_stage);
            for member in ["deadline", "contents", "citations", "conditions"] {
                assert_eq!(eisac[member], nccic[member], "{regime}/{stage} {member}");
            }
            assert_eq!(eisac["recipient"], "E-ISAC or its successors");
            assert_eq!(nccic["recipient"], "NCCIC or its successors");
            let note = nccic["note"].as_str().unwrap();
            assert!(note.contains("only to an entity subject to United States jurisdiction"));
        }
    }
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
        assert_eq!(update["contents"].as_array().unwrap().len(), 3);
        assert!(update["recipient"].as_str().unwrap().contains("successors"));
        assert!(
            update["note"]
                .as_str()
                .unwrap()
                .contains("unless prohibited by law")
        );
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
    for field in [
        "regime",
        "stage",
        "deadline",
        "recipient",
        "recipientKinds",
        "contents",
    ] {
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
    let mut tags = BTreeSet::new();
    for variant in variants {
        let schema_path = variant["$ref"].as_str().expect("deadline schema ref");
        let schema_name = schema_path.rsplit('/').next().expect("schema filename");
        let schema: Value = serde_json::from_str(
            &std::fs::read_to_string(format!("spec_objects_security/schemas/{schema_name}"))
                .expect("deadline variant schema exists"),
        )
        .expect("deadline variant schema parses");
        assert_eq!(schema["unevaluatedProperties"]["not"], json!({}));
        let tag = schema["properties"]["kind"]["const"]
            .as_str()
            .expect("exact deadline tag");
        assert!(tags.insert(tag.to_owned()), "duplicate tag {tag}");
        let required: BTreeSet<_> = schema["required"]
            .as_array()
            .unwrap()
            .iter()
            .map(|field| field.as_str().unwrap().to_owned())
            .collect();
        let (numbers, names): (&[&str], &[&str]) = match tag {
            "aware_hours" | "determination_hours" => (&["hours"], &[]),
            "aware_days" | "fix_days" | "information_days" => (&["days"], &[]),
            "trust_aware_hours" => (&["ordinaryHours", "trustHours"], &[]),
            "determination_hours_within_awareness" => (&["hours", "awareHours"], &[]),
            "after_report_hours" => (&["hours"], &["stage", "occurrence"]),
            "after_report_months" => (&["months"], &["stage", "occurrence"]),
            "handled_month" | "on_request" | "no_deadline" | "cip_attempt_next_day" => (&[], &[]),
            other => panic!("unsupported deadline tag {other}"),
        };
        let expected_required: BTreeSet<_> = std::iter::once("kind".to_owned())
            .chain(numbers.iter().chain(names).map(|field| (*field).to_owned()))
            .collect();
        assert_eq!(required, expected_required);
        for parameter in numbers {
            assert_eq!(schema["properties"][parameter]["type"], "integer");
            assert_eq!(schema["properties"][parameter]["minimum"], 1);
        }
    }
    assert_eq!(
        tags,
        [
            "aware_hours",
            "aware_days",
            "determination_hours",
            "determination_hours_within_awareness",
            "after_report_hours",
            "after_report_months",
            "fix_days",
            "information_days",
            "trust_aware_hours",
            "handled_month",
            "on_request",
            "no_deadline",
            "cip_attempt_next_day",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect()
    );
    assert_eq!(obligation_schema["unevaluatedProperties"]["not"], json!({}));
}

/// `base` with one member set to `value`, or removed when `value` is null.
fn changed(base: &Value, member: &str, value: Value) -> Value {
    let mut record = base.clone();
    let members = record.as_object_mut().expect("deadline object");
    if value.is_null() {
        members.remove(member);
    } else {
        members.insert(member.to_owned(), value);
    }
    record
}

#[trace("FR-051-AC-7")]
#[test]
fn deadlines_after_awareness_and_after_an_earlier_report_have_closed_forms() {
    let schema = validator("ReportingDeadlineV1");
    let forms = [
        (json!({"kind": "aware_days", "days": 15}), vec!["days"]),
        (
            json!({"kind": "determination_hours_within_awareness", "hours": 4, "awareHours": 24}),
            vec!["hours", "awareHours"],
        ),
        (
            json!({"kind": "after_report_hours", "stage": "First report",
                   "occurrence": "first", "hours": 72}),
            vec!["hours"],
        ),
        (
            json!({"kind": "after_report_months", "stage": "Second report",
                   "occurrence": "latest", "months": 1}),
            vec!["months"],
        ),
    ];
    for (form, numbers) in &forms {
        assert!(schema.is_valid(form), "{form}");
        for member in form.as_object().expect("deadline object").keys() {
            let missing = changed(form, member, Value::Null);
            assert!(!schema.is_valid(&missing), "{missing}");
        }
        for number in numbers {
            for value in [json!(0), json!(-1), json!("4")] {
                let wrong = changed(form, number, value);
                assert!(!schema.is_valid(&wrong), "{wrong}");
            }
        }
        let extra = changed(form, "warningHours", json!(1));
        assert!(!schema.is_valid(&extra), "{extra}");
    }
    for (form, _) in forms.iter().filter(|(form, _)| form.get("stage").is_some()) {
        for (member, value) in [("occurrence", "any"), ("occurrence", ""), ("stage", " ")] {
            let wrong = changed(form, member, json!(value));
            assert!(!schema.is_valid(&wrong), "{wrong}");
        }
    }
}

#[trace("FR-051-AC-8")]
#[test]
fn a_rule_names_the_kinds_of_notice_that_answer_it() {
    let schema = validator("ReportingObligationV1");
    let base = json!({"regime": "r", "stage": "s", "deadline": {"kind": "no_deadline"},
        "recipient": "An authority", "recipientKinds": ["authority"], "contents": ["facts"]});
    assert!(schema.is_valid(&base));
    let all = json!(["authority", "regulator", "customer", "supplier", "other"]);
    assert!(schema.is_valid(&changed(&base, "recipientKinds", all)));
    for wrong in [
        Value::Null,
        json!([]),
        json!(["authority", "authority"]),
        json!(["internal"]),
        json!(["csirt"]),
        json!("authority"),
    ] {
        let record = changed(&base, "recipientKinds", wrong);
        assert!(!schema.is_valid(&record), "{record}");
    }
    let mut to_customers = 0;
    for set in all_reporting_sets() {
        for clause in set["clauses"].as_array().expect("clauses") {
            for rule in obligations(clause) {
                assert!(schema.is_valid(rule), "{rule}");
                let expected = if rule["stage"] == "CRA user notice"
                    || rule["stage"] == "NIS2 recipient notice"
                {
                    to_customers += 1;
                    json!(["customer"])
                } else {
                    json!(["authority", "regulator"])
                };
                assert_eq!(rule["recipientKinds"], expected, "{rule}");
            }
        }
    }
    assert_eq!(to_customers, 3);
}

#[trace("FR-051-AC-9")]
#[test]
fn a_month_after_the_notification_counts_from_the_report_that_was_sent() {
    let [cra, nis2, _] = all_reporting_sets();
    for (set, clause_id, regime, stage, start) in [
        (
            &cra,
            "Art14(4)(c)",
            "cra-severe-incident",
            "CRA final report",
            "CRA notification",
        ),
        (
            &nis2,
            "23.4(d)",
            "nis2-significant-incident",
            "NIS2 final report",
            "NIS2 notification",
        ),
        (
            &nis2,
            "23.4(e)",
            "nis2-significant-incident",
            "NIS2 progress report",
            "NIS2 notification",
        ),
    ] {
        assert_eq!(
            obligation(clause(set, clause_id), regime, stage)["deadline"],
            json!({"kind": "after_report_months", "stage": start, "occurrence": "first",
                "months": 1}),
            "{stage}"
        );
    }
    for set in all_reporting_sets() {
        assert!(!set.to_string().contains("after_notification_month"));
    }
}

#[trace("FR-051-AC-4", "FR-051-AC-8")]
#[test]
fn each_cip008_notice_goes_to_its_named_recipient() {
    let [_, _, set] = all_reporting_sets();
    let notices: Vec<_> = obligations(clause(&set, "CIP-008-6-R4"))
        .iter()
        .map(|notice| {
            json!([
                notice["regime"],
                notice["stage"],
                notice["recipient"],
                notice["recipientKinds"],
            ])
        })
        .collect();
    let eisac = "E-ISAC or its successors";
    let nccic = "NCCIC or its successors";
    let kinds = ["authority", "regulator"];
    let expected: Vec<_> = [
        ("cip008-reportable", "CIP-008 initial notification", eisac),
        (
            "cip008-reportable",
            "CIP-008 NCCIC initial notification",
            nccic,
        ),
        ("cip008-attempt", "CIP-008 initial notification", eisac),
        (
            "cip008-attempt",
            "CIP-008 NCCIC initial notification",
            nccic,
        ),
        ("cip008-reportable", "CIP-008 update", eisac),
        ("cip008-reportable", "CIP-008 NCCIC update", nccic),
        ("cip008-attempt", "CIP-008 update", eisac),
        ("cip008-attempt", "CIP-008 NCCIC update", nccic),
    ]
    .iter()
    .map(|(regime, stage, recipient)| json!([regime, stage, recipient, kinds]))
    .collect();
    assert_eq!(notices, expected);
}
