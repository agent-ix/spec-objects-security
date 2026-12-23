//! Quire loads the shipped manifest and refuses a copy with an unknown key,
//! naming it. The module-manifest schema is owned upstream; the gate is the
//! engine applying it as it loads the module.

mod support;

use std::fs;
use std::process::Command;

use ix_trace_rs::trace;
use saphyr::{LoadableYamlNode, Yaml};
use serde_json::{Value, json};
use support::{copy_tree, corpus_findings, fixtures, quire, root, scratch, validate};

/// `quire validate` of one corpus document against a copy of this module
/// whose manifest `edit` rewrites. Returns (success, stdout + stderr).
fn validate_with_manifest(name: &str, edit: impl Fn(&str) -> String) -> (bool, String) {
    let dir = scratch(name);
    let module = dir.join("spec_objects_security");
    copy_tree(&root().join("spec_objects_security"), &module);
    let manifest = fs::read_to_string(module.join("manifest.yaml")).expect("manifest");
    fs::write(module.join("manifest.yaml"), edit(&manifest)).expect("write manifest");
    let output = Command::new(quire())
        .arg("validate")
        .arg("--module")
        .arg(&module)
        .arg(fixtures().join("valid/security/spec/control.md"))
        .output()
        .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", quire().display()));
    let _ = fs::remove_dir_all(&dir);
    (
        output.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ),
    )
}

/// Implements: FR-003-AC-7.
#[test]
#[trace("FR-003-CON-1")]
fn the_shipped_manifest_loads() {
    let (success, text) = validate_with_manifest("manifest-shipped", str::to_string);
    assert!(success, "{text}");
}

/// Implements: FR-003-AC-1.
#[trace("FR-003-AC-1", "FR-016-AC-1")]
#[test]
fn the_export_list_matches_the_semantic_contract() {
    let manifest = fs::read_to_string(root().join("spec_objects_security/manifest.yaml"))
        .expect("read manifest");
    let documents = Yaml::load_from_str(&manifest).expect("parse manifest");
    let exports = documents[0]["semantic"]["exports"]
        .as_vec()
        .expect("semantic exports")
        .iter()
        .map(|name| name.as_str().expect("export name"))
        .collect::<Vec<_>>();
    assert_eq!(
        exports,
        [
            "auth_flow",
            "authorization_policy",
            "permission",
            "scope",
            "role",
            "secret",
            "encryption_key",
            "session_config",
            "data_classification",
            "class_reclassification",
            "trust_boundary",
            "audit_event",
            "csrf_token",
            "cors_policy",
            "password_policy",
            "mfa_method",
            "jwt_claim",
            "threat",
            "control",
            "risk",
            "vulnerability",
            "anomaly",
            "asset",
            "attack_surface",
            "policy",
            "audit_finding",
            "soup_record",
            "scope_exclusion",
            "threat_model",
            "processing_activity",
            "dpia",
        ]
    );
}

#[test]
#[trace("FR-054-AC-7", "FR-054-AC-8")]
fn authorization_policy_relationship_targets_are_closed_and_allowlisted() {
    let manifest = fs::read_to_string(root().join("spec_objects_security/manifest.yaml"))
        .expect("read manifest");
    let documents = Yaml::load_from_str(&manifest).expect("parse manifest");
    let archetype = documents[0]["object_types"]
        .as_vec()
        .expect("object types")
        .iter()
        .find(|object| object["name"].as_str() == Some("authorization_policy"))
        .expect("authorization_policy object type");
    assert_eq!(
        archetype["allowed_links"]["governs"].as_vec(),
        Some(&vec![
            Yaml::value_from_str("role"),
            Yaml::value_from_str("permission"),
            Yaml::value_from_str("data_classification")
        ])
    );
    assert_eq!(
        archetype["allowed_links"]["references"].as_vec(),
        Some(&vec![
            Yaml::value_from_str("authorization_policy"),
            Yaml::value_from_str("policy")
        ])
    );

    let schema: Value = serde_json::from_str(include_str!(
        "../spec_objects_security/schemas/AuthorizationPolicyRelationship.json"
    ))
    .expect("parse relationship schema");
    assert_eq!(schema["required"], json!(["type", "target"]));
    assert_eq!(schema["unevaluatedProperties"]["not"], json!({}));
    assert_eq!(schema["properties"]["type"]["anyOf"][0]["const"], "governs");
    assert_eq!(
        schema["properties"]["type"]["anyOf"][1]["const"],
        "references"
    );
}

#[test]
#[trace("FR-054-AC-11")]
fn authorization_policy_mapping_schema_has_typed_closed_maps() {
    let schema: Value = serde_json::from_str(include_str!(
        "../spec_objects_security/schemas/CedarEntityMapping.json"
    ))
    .expect("parse Cedar entity mapping schema");
    assert_eq!(
        schema["required"],
        json!(["principal_type", "roles", "resources", "actions"])
    );
    assert_eq!(schema["unevaluatedProperties"]["not"], json!({}));
    for (map, value) in [
        ("roles", "CedarEntityUid"),
        ("resources", "CedarEntityTypeName"),
        ("actions", "CedarEntityUid"),
    ] {
        assert_eq!(schema["properties"][map]["type"], "object", "{map}");
        assert_eq!(
            schema["properties"][map]["additionalProperties"],
            json!({
                "$ref": format!(
                    "https://schemas.agent-ix.org/agent-ix/spec-objects-security/{value}.json"
                )
            }),
            "{map}"
        );
    }
}

#[test]
#[trace("FR-004-AC-18")]
fn authorization_policy_schema_admits_optional_fields_and_refuses_undeclared_keys() {
    let schema: Value = serde_json::from_str(include_str!(
        "../spec_objects_security/schemas/AuthorizationPolicy.json"
    ))
    .expect("parse authorization policy schema");
    assert_eq!(schema["properties"]["policy_language"]["const"], "cedar");
    assert_eq!(
        schema["properties"]["policy_file"]["$ref"],
        "https://schemas.agent-ix.org/agent-ix/spec-objects-security/RelativePolicySourcePath.json"
    );
    assert_eq!(
        schema["properties"]["schema_file"]["$ref"],
        "https://schemas.agent-ix.org/agent-ix/spec-objects-security/RelativeSchemaSourcePath.json"
    );
    for scalar in [
        include_str!("../spec_objects_security/schemas/RelativePolicySourcePath.json"),
        include_str!("../spec_objects_security/schemas/RelativeSchemaSourcePath.json"),
    ] {
        let scalar: Value = serde_json::from_str(scalar).expect("parse path scalar schema");
        assert_eq!(scalar["type"], "string");
    }
    assert!(schema["properties"].get("cedar_entities").is_some());
    assert!(
        schema["properties"]
            .get("question_trace_bindings")
            .is_some()
    );
    assert!(
        !schema["required"]
            .as_array()
            .expect("required keys")
            .iter()
            .any(|key| matches!(
                key.as_str(),
                Some("cedar_entities" | "question_trace_bindings")
            ))
    );

    let corpus = scratch("authorization-policy-undeclared-field");
    copy_tree(&fixtures().join("valid"), &corpus);
    fs::copy(
        fixtures().join(
            "invalid/authorization-policy-undeclared-field/security/spec/authorization_policy.md",
        ),
        corpus.join("security/spec/authorization_policy.md"),
    )
    .expect("install undeclared-field fixture");
    let outcome = validate(&corpus);
    let findings = corpus_findings(&outcome.lines, &corpus);
    assert!(!outcome.success, "undeclared field unexpectedly validated");
    assert!(
        findings
            .iter()
            .any(|finding| finding.contains("undeclared_field")),
        "expected undeclared-field diagnostic, got {findings:?}"
    );
    fs::remove_dir_all(corpus).expect("remove undeclared-field corpus");
}

#[test]
#[trace("FR-016-AC-6")]
fn scope_exclusion_projects_only_its_section_locators() {
    let manifest = fs::read_to_string(root().join("spec_objects_security/manifest.yaml"))
        .expect("read manifest");
    let documents = Yaml::load_from_str(&manifest).expect("parse manifest");
    let archetype = documents[0]["object_types"]
        .as_vec()
        .expect("object types")
        .iter()
        .find(|object| object["name"].as_str() == Some("scope_exclusion"))
        .expect("scope_exclusion object type");
    let locators = &archetype["body_extraction"]["yield_pattern"]["match"];
    let expected = [
        ("set", "Set", true),
        ("clause", "Clause", true),
        ("responsible", "Responsible", true),
        ("rationale", "Rationale", true),
        ("decision", "Decision", true),
        ("decision_owner", "Decision owner", true),
        ("approval_ref", "Approval ref", true),
        ("expires_at", "Expires at", false),
    ];
    assert_eq!(
        locators.as_mapping().expect("match locators").len(),
        expected.len()
    );
    for (key, heading, required) in expected {
        let locator = &locators[key];
        assert_eq!(locator["from"].as_str(), Some("section_body"), "{key}");
        assert_eq!(locator["after_heading"].as_str(), Some(heading), "{key}");
        assert_eq!(locator["required"].as_bool(), Some(required), "{key}");
    }
}

#[test]
#[trace("FR-016-AC-1")]
fn scope_exclusion_schema_seals_its_eight_payload_keys_at_the_root() {
    let schema: Value = serde_json::from_str(include_str!(
        "../spec_objects_security/schemas/ScopeExclusion.json"
    ))
    .expect("parse scope exclusion schema");
    let properties = schema["properties"].as_object().expect("schema properties");
    let required = schema["required"].as_array().expect("schema required keys");
    let mut required: Vec<_> = required
        .iter()
        .map(|key| key.as_str().expect("required property name"))
        .collect();
    required.sort_unstable();
    assert_eq!(
        required,
        [
            "approval_ref",
            "clause",
            "decision",
            "decision_owner",
            "rationale",
            "responsible",
            "set"
        ]
    );
    assert_eq!(properties.len(), required.len() + 1);
    assert!(required.iter().all(|key| properties.contains_key(*key)));
    assert!(properties.contains_key("expires_at"));
    assert_eq!(schema["additionalProperties"], false);
}

/// Implements: FR-003-AC-7.
#[test]
fn an_unknown_top_level_key_is_refused_by_name() {
    let (success, text) =
        validate_with_manifest("manifest-top-level", |m| format!("{m}bogus_key: 1\n"));
    assert!(!success, "{text}");
    assert!(text.contains("unknown field `bogus_key`"), "{text}");
}

/// Implements: FR-003-AC-6.
#[test]
#[trace("FR-003-AC-6", "FR-003-CON-1")]
fn an_unknown_semantic_key_is_refused_by_name() {
    let (success, text) = validate_with_manifest("manifest-semantic", |m| {
        m.replacen(
            "  legacy_forms: warning\n",
            "  legacy_forms: warning\n  foo: bar\n",
            1,
        )
    });
    assert!(!success, "{text}");
    assert!(text.contains("semantic.unknown-key"), "{text}");
    assert!(text.contains("unknown key(s) foo"), "{text}");
}

#[test]
fn audit_event_field_bindings_carry_the_property_reference_marker() {
    let access: Value = serde_json::from_str(include_str!(
        "../spec_objects_security/schemas/AuditEventRecordsAccess.json"
    ))
    .expect("parse records access schema");
    let sink: Value = serde_json::from_str(include_str!(
        "../spec_objects_security/schemas/AuditEventRecordsSink.json"
    ))
    .expect("parse records sink schema");
    for (schema, key, marker) in [
        (&access, "actor_field", json!(true)),
        (&access, "item_field", json!(true)),
        (&access, "action_field", json!(true)),
        (&sink, "sink_field", json!(true)),
        (&sink, "categories_field", json!("list")),
        (&sink, "role_field", json!(true)),
        (&sink, "purpose_field", json!(true)),
        (&sink, "provider_field", json!(true)),
        (&sink, "region_field", json!(true)),
    ] {
        assert_eq!(
            schema["properties"][key]["x-quire-property-field-reference"], marker,
            "{key}"
        );
    }
}
