//! Records that contradict themselves, lack a member their requirement asks for
//! or use a word outside a closed list are refused, and the records next to
//! them are accepted. Every record is written by hand.

mod support;

use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::monitoring::validator;

const ASSET: &str = "ix://example-org/security-kb/ASSET-001";
const PERSON: &str = "ix://example-org/security-kb/SEC-OWNER-001";

/// `base` with each member of `patch` set; a `null` member is removed.
fn patched(base: &Value, patch: Value) -> Value {
    let mut record = base.clone();
    let members = record.as_object_mut().expect("a record");
    for (key, value) in patch.as_object().expect("a patch") {
        if value.is_null() {
            members.remove(key);
        } else {
            members.insert(key.clone(), value.clone());
        }
    }
    record
}

/// `model` accepts `base` patched by each of `accepted`, and refuses it patched
/// by each of `refused`.
fn check(model: &str, base: &Value, accepted: &[Value], refused: &[Value]) {
    let schema = validator(model);
    assert!(
        !schema.is_valid(&json!("not an object")),
        "{model} accepts a non-object record"
    );
    for patch in accepted {
        let record = patched(base, patch.clone());
        let errors: Vec<String> = schema
            .iter_errors(&record)
            .map(|error| format!("{}: {error}", error.instance_path()))
            .collect();
        assert!(
            errors.is_empty(),
            "{model} refuses a good record {record}: {errors:?}"
        );
    }
    for patch in refused {
        let record = patched(base, patch.clone());
        assert!(!schema.is_valid(&record), "{model} accepts {record}");
    }
}

fn record(object: &str) -> Value {
    json!({ "id": "REC-1", "title": "A record", "type": object })
}

fn row(name: &str) -> Value {
    json!({ "name": name, "type": { "target": { "kind": "KernelScalar", "value": "String" } } })
}

/// A table of rows: one identity row and the named ones.
fn rows(names: &[&str]) -> Value {
    let mut identity = row("id");
    identity["identity"] = json!(true);
    let fields: Vec<Value> = [identity]
        .into_iter()
        .chain(names.iter().map(|name| row(name)))
        .collect();
    json!({ "fields": fields })
}

fn relation(kind: &str) -> Value {
    json!({ "type": kind, "target": ASSET })
}

#[test]
#[trace("FR-074-AC-3")]
fn an_impact_rating_agrees_with_the_determination() {
    let base = patched(
        &record("asset_categorisation"),
        json!({ "asset": ASSET, "determination": "in_scope", "impact_rating": "high" }),
    );
    check(
        "AssetCategorisation",
        &base,
        &[
            json!({}),
            json!({ "determination": "out_of_scope", "impact_rating": "none" }),
            json!({ "determination": "unknown", "impact_rating": "unknown" }),
        ],
        &[
            json!({ "determination": "out_of_scope" }),
            json!({ "determination": "out_of_scope", "impact_rating": "unknown" }),
            json!({ "determination": "unknown" }),
            json!({ "determination": "unknown", "impact_rating": "none" }),
        ],
    );
}

#[test]
#[trace("FR-072-AC-4")]
fn a_finding_that_does_not_conform_states_what_is_missing() {
    let mut base = rows(&["status"]);
    base["evidence_read"] = json!([{ "file": "logs/access.md" }]);
    base["question"] = json!("Is access logged?");
    base["verdict"] = json!("conforms");
    check(
        "AuditFinding",
        &base,
        &[
            json!({}),
            json!({ "verdict": "minor", "missing": ["No log of reads"] }),
        ],
        &[
            json!({ "verdict": "minor" }),
            json!({ "verdict": "major" }),
            json!({ "verdict": "conforms_in_part" }),
        ],
    );
}

#[test]
#[trace("FR-054-AC-14")]
fn an_authorization_policy_relationship_governs_or_references() {
    check(
        "AuthorizationPolicyRelationship",
        &relation("governs"),
        &[json!({}), json!({ "type": "references" })],
        &[
            json!({ "type": "grants" }),
            json!({ "type": "" }),
            json!({ "type": null }),
        ],
    );
}

#[test]
#[trace("FR-054-AC-12", "FR-054-AC-13")]
fn a_trace_binding_has_one_complete_key_form() {
    let role = json!({
        "trace_ids": ["TRACE-1"],
        "role_id": "operator",
        "asset_id": "pump",
        "verb": "read",
    });
    let request = json!({
        "role_id": null,
        "asset_id": null,
        "verb": null,
        "principal_type": "Ops::User",
        "action": "Ops::Action::\"read\"",
        "resource_type": "Ops::Pump",
    });
    let mut refused = vec![
        json!({ "role_id": null }),
        json!({ "asset_id": null }),
        json!({ "verb": null }),
        // The role form with a key of the request form.
        json!({ "principal_type": "Ops::User" }),
        json!({ "action": "Ops::Action::\"read\"" }),
        json!({ "resource_type": "Ops::Pump" }),
    ];
    for key in ["principal_type", "action", "resource_type"] {
        let mut incomplete = request.clone();
        incomplete[key] = Value::Null;
        refused.push(incomplete);
    }
    for (key, value) in [
        ("role_id", "operator"),
        ("asset_id", "pump"),
        ("verb", "read"),
    ] {
        let mut mixed = request.clone();
        mixed[key] = json!(value);
        refused.push(mixed);
    }
    check(
        "AuthorizationPolicyTraceBinding",
        &role,
        &[json!({}), request],
        &refused,
    );
}

#[test]
#[trace("FR-047-AC-2")]
fn an_approved_reclassification_carries_its_evidence() {
    let evidence = json!([{ "reference": "ix://example-org/kb/EV-1", "revision": "1" }]);
    check(
        "ClassReclassification",
        &json!({ "status": "approved", "owner": PERSON, "rationale": "Aggregated.", "evidence": evidence }),
        &[
            json!({}),
            json!({ "status": "proposed", "owner": null, "rationale": null, "evidence": null }),
        ],
        &[
            json!({ "evidence": null }),
            json!({ "owner": null }),
            json!({ "rationale": null }),
        ],
    );
}

#[test]
#[trace("FR-077-AC-2")]
fn a_control_with_one_owner_keeps_its_other_relationships() {
    let owner = relation("owned_by_unit");
    // A relationship that states no type is not counted as an owner.
    let untyped = json!({ "target": ASSET });
    check(
        "ControlFrontmatter",
        &json!({}),
        &[
            json!({ "relationships": [owner, relation("mitigates")] }),
            json!({ "relationships": [relation("mitigates"), relation("references")] }),
            json!({ "relationships": [untyped] }),
            json!({ "relationships": [owner, untyped] }),
        ],
        &[json!({ "relationships": [owner, owner] })],
    );
}

#[test]
#[trace("FR-047-AC-1", "FR-047-AC-3")]
fn a_reclassification_names_each_endpoint_once() {
    let from = relation("reclassifies_from");
    let to = relation("reclassifies_to");
    // A relationship that states no type is not counted as an endpoint.
    let untyped = json!({ "target": ASSET });
    check(
        "ClassReclassificationFrontmatter",
        &json!({ "status": "proposed" }),
        &[
            json!({ "relationships": [from, to] }),
            json!({ "relationships": [untyped] }),
            json!({ "relationships": [from, untyped] }),
            json!({ "relationships": [to, untyped] }),
        ],
        &[
            json!({ "status": null }),
            json!({ "relationships": [from, from] }),
            json!({ "relationships": [to, to] }),
        ],
    );
}

#[test]
#[trace("FR-023-AC-14")]
fn a_classification_does_not_both_name_and_deny_a_regulated_category() {
    let mut record = rows(&["level"]);
    record["regulatedCategories"] = json!(["health"]);
    check(
        "DataClassification",
        &record,
        &[
            json!({}),
            json!({ "regulatedCategories": null, "noRegulatedCategories": true }),
        ],
        &[json!({ "noRegulatedCategories": true })],
    );
    check(
        "DataClassificationFrontmatter",
        &json!({ "title": "A class", "regulated_categories": ["health"] }),
        &[
            json!({}),
            json!({ "regulated_categories": null, "no_regulated_categories": true }),
        ],
        &[json!({ "no_regulated_categories": true })],
    );
}

/// Frontmatter of `object` whose only relationship is each of the given ones.
fn check_relationships(model: &str, base: &Value, accepted: &[Value], refused: &[Value]) {
    let patches = |items: &[Value]| -> Vec<Value> {
        items
            .iter()
            .map(|item| json!({ "relationships": [item] }))
            .collect()
    };
    check(model, base, &patches(accepted), &patches(refused));
}

#[test]
#[trace("FR-048-AC-7")]
fn a_dpia_relationship_assesses_or_scopes_and_is_closed() {
    let mut base = record("dpia");
    for key in ["risks", "measures", "dpo_advice", "sign_off"] {
        base[key] = json!("Stated.");
    }
    let mut extra = relation("assesses");
    extra["approved"] = json!(true);
    let mut with_cardinality = relation("scopes");
    with_cardinality["cardinality"] = json!("1");
    check_relationships(
        "DpiaFrontmatter",
        &base,
        &[relation("assesses"), relation("scopes"), with_cardinality],
        &[relation("references"), relation(""), extra],
    );
}

#[test]
#[trace("FR-031-AC-8")]
fn a_plan_relationship_is_closed() {
    let mut extra = relation("references");
    extra["approved"] = json!(true);
    let mut with_cardinality = relation("references");
    with_cardinality["cardinality"] = json!("1");
    check_relationships(
        "VulnerabilityManagementPlanFrontmatter",
        &record("vulnerability_management_plan"),
        &[relation("references"), with_cardinality],
        &[extra],
    );
}

#[test]
#[trace("FR-053-AC-2")]
fn an_integrity_check_takes_only_the_listed_methods_and_outcomes() {
    let digest = "a".repeat(64);
    let published = json!({
        "change_ref": "PR-1",
        "method": "published_sha256",
        "source_ref": "https://example.invalid/sums",
        "observed_digest": digest,
        "expected_digest": digest,
        "outcome": "matched",
    });
    let signature = |key: &str| {
        json!({
            "signer": "Supplier",
            "key_fingerprint": key,
            "signature_digest": "b".repeat(64),
            "digest_algorithm": "sha256",
        })
    };
    let signed = |method: &str, key: &str| json!({ "method": method, "expected_digest": null, "signature": signature(key) });
    let ssh = format!("SHA256:{}", "A".repeat(43));
    let pgp = "A".repeat(40);
    check(
        "IntegrityCheck",
        &published,
        &[
            json!({}),
            json!({ "outcome": "mismatched" }),
            signed("openpgp_signature", &pgp),
            signed("ssh_signature", &ssh),
        ],
        &[
            signed("md5", &pgp),
            signed("", &pgp),
            json!({ "outcome": "unknown" }),
            json!({ "outcome": "" }),
        ],
    );
}

#[test]
#[trace("FR-075-AC-3")]
fn an_applicable_patch_decision_states_its_action() {
    let base = patched(
        &record("patch_decision"),
        json!({ "patch": "KB-1", "unit": ASSET, "applicability": "applicable", "action": "install" }),
    );
    check(
        "PatchDecision",
        &base,
        &[
            json!({}),
            json!({ "applicability": "unknown", "action": null }),
        ],
        &[json!({ "action": null })],
    );
}

#[test]
#[trace("FR-075-AC-4")]
fn a_finding_and_its_denial_do_not_stand_together() {
    let evaluation = patched(
        &record("patch_evaluation"),
        json!({ "source": ASSET, "evaluated_on": "2026-03-05", "evaluated_by": "A. Person" }),
    );
    check(
        "PatchEvaluation",
        &evaluation,
        &[
            json!({ "nothing_found": true }),
            json!({ "found": ["KB-1"] }),
        ],
        &[
            json!({}),
            json!({ "found": ["KB-1"], "nothing_found": true }),
        ],
    );
    let assessment = patched(
        &record("vulnerability_assessment"),
        json!({
            "assessed_on": "2026-03-10",
            "assessed_by": "A. Person",
            "method": "Review against advisories.",
            "assets": [ASSET],
        }),
    );
    check(
        "VulnerabilityAssessment",
        &assessment,
        &[
            json!({ "no_findings": true }),
            json!({ "findings": ["A weak password"] }),
            json!({ "vulnerabilities": [ASSET] }),
        ],
        &[
            json!({}),
            json!({ "no_findings": true, "findings": ["A weak password"] }),
            json!({ "no_findings": true, "vulnerabilities": [ASSET] }),
        ],
    );
}

#[test]
#[trace("FR-045-AC-2")]
fn a_typed_permission_names_its_verb_and_one_asset_target() {
    let acts_on = relation("acts_on");
    let base = patched(
        &rows(&[]),
        json!({ "tenant": "plant", "verb": "read", "relationships": [acts_on] }),
    );
    let targetless = json!({ "type": "acts_on" });
    check(
        "Permission",
        &base,
        &[
            json!({}),
            // Another relationship beside the one asset is not a second asset.
            json!({ "relationships": [acts_on, relation("references")] }),
        ],
        &[
            json!({ "verb": null }),
            json!({ "relationships": [targetless] }),
            json!({ "relationships": [targetless, { "target": ASSET }] }),
            json!({ "relationships": [targetless, relation("references")] }),
        ],
    );
}

#[test]
#[trace("FR-045-AC-4")]
fn a_permission_states_its_resource_in_one_of_two_forms() {
    check(
        "PermissionFrontmatter",
        &json!({ "verb": "read" }),
        &[
            json!({ "resource": ASSET }),
            json!({ "relationships": [relation("acts_on")] }),
        ],
        &[
            json!({}),
            json!({ "relationships": [] }),
            json!({ "relationships": [relation("references")] }),
            json!({ "relationships": [{ "target": ASSET }] }),
        ],
    );
}

/// The two processing activity schemas: the record and the frontmatter.
fn check_activity(accepted: &[Value], refused: &[Value], base: &Value) {
    for model in ["ProcessingActivity", "ProcessingActivityFrontmatter"] {
        check(model, base, accepted, refused);
    }
}

#[test]
#[trace("FR-028-AC-3")]
fn an_activity_states_what_its_role_asks_for() {
    let controller = json!({
        "role": "controller",
        "controller": "A company, a@example.invalid",
        "home_regions": ["eu"],
        "purposes": ["Billing"],
        "data_subject_categories": ["customers"],
        "retention": "1 year",
    });
    check_activity(
        &[json!({})],
        &[
            json!({ "purposes": null }),
            json!({ "data_subject_categories": null }),
            json!({ "retention": null }),
        ],
        &controller,
    );
    check_activity(
        &[json!({})],
        &[json!({ "processor": null })],
        &json!({
            "role": "processor",
            "controller": ["A company, a@example.invalid"],
            "home_regions": ["eu"],
            "processor": "A host, h@example.invalid",
        }),
    );
}

#[test]
#[trace("FR-028-AC-10")]
fn a_processor_activity_has_no_joint_controllers() {
    let joint = json!({ "joint_controllers": ["B company, b@example.invalid"] });
    check_activity(
        &[json!({})],
        std::slice::from_ref(&joint),
        &json!({
            "role": "processor",
            "controller": ["A company, a@example.invalid"],
            "home_regions": ["eu"],
            "processor": "A host, h@example.invalid",
        }),
    );
    check_activity(
        &[joint],
        &[],
        &json!({
            "role": "controller",
            "controller": "A company, a@example.invalid",
            "home_regions": ["eu"],
            "purposes": ["Billing"],
            "data_subject_categories": ["customers"],
            "retention": "1 year",
        }),
    );
}

#[test]
#[trace("FR-027-AC-6")]
fn a_risk_names_a_person_exactly_when_it_is_decided() {
    let mut risk = rows(&["likelihood", "impact"]);
    risk["decision"] = json!("undecided");
    check(
        "Risk",
        &risk,
        &[
            json!({}),
            json!({ "decision": "accepted", "decided_by": "A. Person" }),
            json!({ "decision": "not_accepted", "decided_by": "A. Person" }),
        ],
        &[
            json!({ "decision": "accepted" }),
            json!({ "decision": "not_accepted" }),
            json!({ "decided_by": "A. Person" }),
        ],
    );
}

#[test]
#[trace("FR-016-AC-3")]
fn only_a_temporary_exception_expires_and_it_always_does() {
    let base = json!({
        "set": "example.invalid/std@1",
        "clause": "EX-1",
        "responsible": ASSET,
        "rationale": "The platform owns this clause.",
        "decision": "delegated",
        "decision_owner": PERSON,
        "approval_ref": "APPROVAL-001",
    });
    let expiry = "2027-01-01T00:00:00Z";
    let mut refused = vec![json!({ "decision": "temporary_exception" })];
    for decision in ["delegated", "accepted_risk", "not_applicable"] {
        refused.push(json!({ "decision": decision, "expires_at": expiry }));
    }
    check(
        "ScopeExclusion",
        &base,
        &[
            json!({}),
            json!({ "decision": "temporary_exception", "expires_at": expiry }),
        ],
        &refused,
    );
}

#[test]
#[trace("FR-009-AC-2", "FR-009-AC-6")]
fn a_soup_record_has_a_purl_row_and_one_license_form() {
    let license = json!({ "license": "MIT" });
    let fact = json!({ "license_fact_ref": "ix://example-org/security-kb/FACT-001" });
    let mut both = license.clone();
    both["license_fact_ref"] = fact["license_fact_ref"].clone();
    let mut without_purl = rows(&["name"]);
    without_purl["license"] = json!("MIT");
    check(
        "SoupRecord",
        &rows(&["purl"]),
        &[json!({}), license, fact],
        &[both, without_purl],
    );
}

#[test]
#[trace("FR-022-AC-3", "FR-022-AC-4")]
fn a_vex_status_brings_its_statement() {
    let base = json!({
        "advisory": "CVE-2026-12345",
        "status": "fixed",
        "assessed_by": "Ada Example",
        "assessed_at": "2026-11-25",
    });
    check(
        "VexStatement",
        &base,
        &[
            json!({}),
            json!({ "status": "not_affected", "justification": "component_not_present" }),
            json!({ "status": "affected", "action_statement": "Upgrade." }),
        ],
        &[
            json!({ "status": "not_affected" }),
            json!({ "status": "affected" }),
        ],
    );
}
