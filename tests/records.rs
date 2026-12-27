//! What Quire extracts from the valid corpus: each typed record holds exactly
//! the keys its document authors, in the authored order, and nothing derived.

mod support;

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::{
    copy_tree, corpus_findings, extract_document, extract_semantic, files, fixtures, members,
    module_args, quire, root, scratch, validate,
};

const TYPE_PREFIX: &str = "ix://example-org/security-kb/type/";

/// The skeleton copies in the corpus, by object type.
const SKELETON_TYPES: [&str; 39] = [
    "authorization_policy",
    "anomaly",
    "asset",
    "attack_surface",
    "audit_event",
    "audit_finding",
    "auth_flow",
    "class_reclassification",
    "control",
    "cors_policy",
    "csrf_token",
    "data_classification",
    "dpia",
    "encryption_key",
    "jwt_claim",
    "mfa_method",
    "password_policy",
    "permission",
    "policy",
    "processing_activity",
    "risk",
    "role",
    "scope",
    "scope_exclusion",
    "secret",
    "session_config",
    "soup_record",
    "threat",
    "threat_model",
    "trust_boundary",
    "vulnerability",
    "asset_categorisation",
    "security_zone",
    "security_conduit",
    "security_responsibility",
    "patch_source",
    "patch_evaluation",
    "patch_decision",
    "vulnerability_assessment",
];
const FIELD_BEARING: [&str; 21] = [
    "anomaly",
    "asset",
    "attack_surface",
    "audit_event",
    "audit_finding",
    "control",
    "csrf_token",
    "data_classification",
    "encryption_key",
    "jwt_claim",
    "mfa_method",
    "permission",
    "risk",
    "role",
    "scope",
    "secret",
    "soup_record",
    "threat",
    "threat_model",
    "trust_boundary",
    "vulnerability",
];
const CLAUSE_BEARING: [&str; 6] = [
    "control",
    "cors_policy",
    "password_policy",
    "policy",
    "session_config",
    "trust_boundary",
];
const OPERATION_BEARING: [&str; 1] = ["auth_flow"];
const ALTERNATES: [&str; 3] = ["asset", "secret", "threat"];

fn spec(document: &str) -> String {
    format!("security/spec/{document}")
}

/// The semantic block of a valid corpus document, with no diagnostic.
fn semantic(document: &str) -> Value {
    let semantic = extract_semantic(&fixtures().join("valid"), &spec(document));
    assert_eq!(semantic["diagnostics"], json!([]), "{document}: {semantic}");
    semantic
}

fn record(document: &str) -> Value {
    semantic(document)["record"].clone()
}

fn keys(value: &Value) -> Vec<String> {
    let mut keys: Vec<String> = value
        .as_object()
        .map(|object| object.keys().cloned().collect())
        .unwrap_or_default();
    keys.sort();
    keys
}

fn state(semantic: &Value, kind: &str) -> String {
    semantic["availability"][kind]["state"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

#[test]
#[trace("FR-044-AC-1", "FR-045-AC-1")]
fn scoped_permissions_extract_independent_actions_and_resolve_the_same_asset() {
    let corpus = fixtures().join("valid");
    let validation = validate(&corpus);
    let findings = corpus_findings(&validation.lines, &corpus);
    assert!(findings.is_empty(), "{}", findings.join("\n"));
    let asset = extract_document(&corpus, &spec("asset.md"));
    assert_eq!(asset["semantic"]["diagnostics"], json!([]), "{asset}");
    assert_eq!(asset["extraction"]["records"][0]["id"], "ASSET-001");
    assert_eq!(asset["semantic"]["record"]["tenant"], "tenant-cedar");
    assert!(record("access/ASSET-LEGACY.md").get("tenant").is_none());
    assert_eq!(
        record("access/PERM-LEGACY.md")["resource"],
        "ix://tenant/records"
    );
    for (file, verb) in [
        ("permission.md", "read"),
        ("access/PERM-CONFIGURE.md", "configure"),
        ("access/PERM-OPERATE.md", "operate"),
    ] {
        let permission = record(file);
        assert_eq!(permission["verb"], verb);
        assert_eq!(permission["tenant"], "tenant-cedar");
        assert_eq!(
            permission["relationships"],
            json!([{ "type": "acts_on", "target": "ASSET-001" }])
        );
        assert!(permission.get("resource").is_none());
    }
    let role = record("role.md");
    assert_eq!(
        role["relationships"],
        json!([{ "type": "grants", "target": "PERM-001" }])
    );
}

#[test]
#[trace("FR-054-AC-7", "FR-054-AC-8", "FR-054-AC-11", "FR-054-AC-12")]
fn authorization_policy_extracts_entity_maps_and_both_binding_forms() {
    let policy = record("authorization_policy.md");
    assert_eq!(policy["cedar_entities"]["principal_type"], "Example::User");
    assert_eq!(
        policy["cedar_entities"]["roles"]["ROLE-example"],
        "Example::Role::\"example\""
    );
    assert_eq!(
        policy["cedar_entities"]["resources"]["ASSET-example"],
        "Example::Document"
    );
    assert_eq!(
        policy["cedar_entities"]["actions"]["read"],
        "Example::Action::\"invoice.read\""
    );
    assert_eq!(
        policy["question_trace_bindings"],
        json!([
            {
                "role_id": "ROLE-example",
                "asset_id": "ASSET-example",
                "verb": "read",
                "trace_ids": ["FR-001-AC-1"]
            },
            {
                "principal_type": "Example::User",
                "action": "Example::Action::\"invoice.read\"",
                "resource_type": "Example::Document",
                "trace_ids": ["FR-001-AC-2"]
            }
        ])
    );
    assert_eq!(
        policy["relationships"],
        json!([
            { "type": "governs", "target": "ix://example-org/security-kb/ROLE-001" },
            { "type": "governs", "target": "ix://example-org/security-kb/PERM-001" },
            { "type": "governs", "target": "ix://example-org/security-kb/CLASS-001" },
            { "type": "references", "target": "ix://example-org/security-kb/POL-001" }
        ])
    );
    let legacy = record("authorization_policy-legacy.md");
    assert!(legacy.get("cedar_entities").is_none());
    assert!(legacy.get("question_trace_bindings").is_none());
}

#[test]
#[trace("FR-054-AC-11")]
fn authorization_policy_retains_every_entity_uid_id_form() {
    let policy = record("authorization_policy-entity-ids.md");
    assert_eq!(
        policy["cedar_entities"]["roles"],
        json!({
            "ROLE-space": r#"Example::Role::"billing clerk""#,
            "ROLE-non-ascii": r#"Example::Role::"Pflegekräfte""#
        })
    );
    assert_eq!(
        policy["cedar_entities"]["actions"],
        json!({
            "read": r#"Example::Action::"invoice:read""#,
            "approve": r#"Example::Action::"approve \"final\"""#
        })
    );
    assert_eq!(
        policy["question_trace_bindings"][0]["action"],
        r#"Example::Action::"invoice:read""#
    );
    assert_eq!(
        policy["question_trace_bindings"][1]["action"],
        r#"Example::Action::"approve \"final\"""#
    );
}

#[test]
#[trace("FR-054-AC-3")]
fn another_known_type_is_checked_as_that_type_in_its_extraction_record() {
    let corpus = scratch("authorization-policy-other-known-type");
    copy_tree(&fixtures().join("valid"), &corpus);
    let path = corpus.join(spec("authorization_policy.md"));
    let declared = fs::read_to_string(
        fixtures()
            .join("invalid/authorization-policy-other-known-type")
            .join(spec("authorization_policy.md")),
    )
    .expect("other known type fixture");
    assert!(declared.contains("\ntype: role\nobject: authorization_policy\n"));
    fs::write(
        &path,
        format!("{declared}\n## Permissions\n\n- Read the tenant database.\n"),
    )
    .expect("complete the role's required section");

    let location = path.display().to_string();
    let findings = corpus_findings(&validate(&corpus).lines, &corpus);
    assert!(
        !findings.iter().any(|line| line.contains(&location)),
        "a complete role was refused: {findings:?}"
    );
    // Only the extraction record follows `type`; Quire resolves the semantic
    // record from `object`, which FR-054 leaves out of scope.
    let document = extract_document(&corpus, &spec("authorization_policy.md"));
    let records = document["extraction"]["records"]
        .as_array()
        .expect("extraction records");
    assert_eq!(records.len(), 1, "{document}");
    assert_eq!(records[0]["type"], "role");
    assert_eq!(
        keys(&records[0]),
        ["id", "permissions", "relationships", "title", "type"]
    );
    fs::remove_dir_all(corpus).expect("remove other known type corpus");
}

#[test]
#[trace("FR-054-AC-6", "FR-054-AC-9", "NFR-006-AC-2", "NFR-006-M-2")]
fn authorization_policy_extracts_metadata_without_cedar_source_or_file_reads() {
    let corpus = scratch("authorization-policy-source-extraction");
    copy_tree(&fixtures().join("valid"), &corpus);
    let member = corpus.join("security");
    let document = spec("authorization_policy-body-text.md");

    let semantic = extract_semantic(&corpus, &document);
    assert_eq!(semantic["diagnostics"], json!([]), "{semantic}");
    let extracted = semantic["record"].clone();
    assert_eq!(
        extracted,
        json!({
            "policy_language": "cedar",
            "policy_file": "policies/example.cedar",
            "schema_file": "schemas/example.cedarschema"
        })
    );

    let declared: Vec<PathBuf> = ["policy_file", "schema_file"]
        .iter()
        .map(|key| PathBuf::from(extracted[*key].as_str().expect("declared path")))
        .collect();
    let sources: Vec<PathBuf> = files(&member)
        .into_iter()
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "cedar" || extension == "cedarschema")
        })
        .collect();
    assert_eq!(
        sources, declared,
        "the member holds exactly the declared files"
    );

    let text = extracted.to_string();
    for (path, marker) in declared
        .iter()
        .zip(["POLICY_SOURCE_ONLY", "SCHEMA_SOURCE_ONLY"])
    {
        let source = fs::read_to_string(member.join(path)).expect("declared source file");
        assert!(source.contains(marker), "{}", path.display());
        for line in source.lines().filter(|line| !line.trim().is_empty()) {
            assert!(!text.contains(line), "{} leaked {line:?}", path.display());
        }
    }
    let body = fs::read_to_string(corpus.join(&document)).expect("body text fixture");
    for pasted in ["BODY_SOURCE_ONLY", "permit(principal"] {
        assert!(body.contains(pasted), "{pasted}");
        assert!(!text.contains(pasted), "{pasted}");
    }

    for path in &declared {
        fs::remove_file(member.join(path)).expect("remove declared source file");
    }
    let findings = corpus_findings(&validate(&corpus).lines, &corpus);
    assert!(findings.is_empty(), "{}", findings.join("\n"));
    assert_eq!(extract_semantic(&corpus, &document)["record"], extracted);
    fs::remove_dir_all(corpus).expect("remove extraction corpus");
}

#[test]
#[trace("FR-050-AC-1")]
fn asset_inventory_record_is_an_optional_semantic_id() {
    for path in ["Asset.json", "AssetFrontmatter.json"] {
        let schema_path = root().join("spec_objects_security/schemas").join(path);
        let schema: Value =
            serde_json::from_slice(&fs::read(schema_path).expect("read Asset schema"))
                .expect("parse Asset schema");
        assert_eq!(
            schema["properties"]["inventory_record"]["$ref"],
            "https://schemas.agent-ix.org/semantic-core/0.4.5/SemanticId.json",
            "{path}"
        );
        assert!(
            !schema["required"]
                .as_array()
                .is_some_and(|required| required.iter().any(|field| field == "inventory_record")),
            "{path}"
        );
    }
}

#[test]
#[trace("FR-057-AC-1", "FR-057-AC-2")]
fn audit_event_preserves_optional_records_access_bindings_and_asset_links() {
    let access = record("audit_event-access.md");
    assert_eq!(
        access["records_access"],
        json!({
            "actor_field": "actor_reference",
            "item_field": "record_reference",
            "action_field": "action"
        })
    );
    assert_eq!(
        access["relationships"],
        json!([{ "type": "records_access_to", "target": "ix://example-org/security-kb/ASSET-001" }])
    );
    assert!(record("audit_event.md").get("records_access").is_none());
}

#[test]
#[trace("FR-060-AC-1", "FR-060-AC-4", "FR-060-AC-5")]
fn audit_event_preserves_optional_records_sink_bindings_and_sink_links() {
    let sink = record("audit_event-sink.md");
    assert_eq!(
        sink["records_sink"],
        json!({
            "sink_field": "sink_reference",
            "categories_field": "data_categories",
            "role_field": "actor_role",
            "purpose_field": "purpose",
            "provider_field": "provider",
            "region_field": "region"
        })
    );
    assert_eq!(
        sink["relationships"],
        json!([
            { "type": "records_sink_to", "target": "ix://example-org/security-kb/SINK-LOG" },
            { "type": "records_sink_to", "target": "ix://example-org/security-kb/SINK-LLM-COVERED" }
        ])
    );
    for document in ["audit_event.md", "audit_event-access.md"] {
        assert!(record(document).get("records_sink").is_none(), "{document}");
    }
}

#[test]
#[trace("FR-060-AC-1")]
fn audit_event_records_sink_takes_zero_or_one_sink_link() {
    let corpus = scratch("audit-event-sink-links");
    copy_tree(&fixtures().join("valid"), &corpus);
    let path = corpus.join(spec("audit_event-sink.md"));
    let original = fs::read_to_string(&path).expect("audit event fixture");
    let first = "  - type: records_sink_to\n    target: ix://example-org/security-kb/SINK-LOG\n";
    let second =
        "  - type: records_sink_to\n    target: ix://example-org/security-kb/SINK-LLM-COVERED\n";
    let block = format!("relationships:\n{first}{second}");
    assert!(original.contains(&block), "{original}");
    for (authored, expected) in [
        (String::new(), None),
        (
            format!("relationships:\n{first}"),
            Some(json!([
                { "type": "records_sink_to", "target": "ix://example-org/security-kb/SINK-LOG" }
            ])),
        ),
    ] {
        fs::write(&path, original.replace(&block, &authored)).expect("write variant");
        let validation = validate(&corpus);
        let findings = corpus_findings(&validation.lines, &corpus);
        assert!(findings.is_empty(), "{}", findings.join("\n"));
        let extracted = extract_document(&corpus, &spec("audit_event-sink.md"));
        let record = &extracted["semantic"]["record"];
        assert_eq!(record["records_sink"]["region_field"], "region");
        assert_eq!(record.get("relationships"), expected.as_ref());
    }
    fs::remove_dir_all(corpus).expect("remove link variants");
}

#[test]
#[trace("FR-057-AC-1")]
fn audit_event_records_access_takes_zero_or_several_asset_links() {
    let corpus = scratch("audit-event-access-links");
    copy_tree(&fixtures().join("valid"), &corpus);
    let path = corpus.join(spec("audit_event-access.md"));
    let original = fs::read_to_string(&path).expect("audit event fixture");
    let link = "  - type: records_access_to\n    target: ix://example-org/security-kb/ASSET-001\n";
    let second =
        "  - type: records_access_to\n    target: ix://example-org/security-kb/ASSET-LEGACY\n";
    let block = format!("relationships:\n{link}");
    assert!(original.contains(&block), "{original}");
    for (authored, expected) in [
        (String::new(), None),
        (
            format!("relationships:\n{link}{second}"),
            Some(json!([
                { "type": "records_access_to", "target": "ix://example-org/security-kb/ASSET-001" },
                { "type": "records_access_to", "target": "ix://example-org/security-kb/ASSET-LEGACY" }
            ])),
        ),
    ] {
        fs::write(&path, original.replace(&block, &authored)).expect("write variant");
        let validation = validate(&corpus);
        let findings = corpus_findings(&validation.lines, &corpus);
        assert!(findings.is_empty(), "{}", findings.join("\n"));
        let extracted = extract_document(&corpus, &spec("audit_event-access.md"));
        let record = &extracted["semantic"]["record"];
        assert_eq!(record["records_access"]["item_field"], "record_reference");
        assert_eq!(record.get("relationships"), expected.as_ref());
    }
    fs::remove_dir_all(corpus).expect("remove link variants");
}

#[test]
#[trace("FR-050-AC-3")]
fn asset_inventory_record_is_extracted_unchanged_when_authored() {
    assert_eq!(
        record("asset.md")["inventory_record"],
        "ix://customer/app/spec/assets/GOV-1"
    );
}

#[test]
#[trace("FR-050-AC-4")]
fn omitted_asset_inventory_record_stays_absent_after_extraction() {
    assert!(
        record("access/ASSET-LEGACY.md")
            .get("inventory_record")
            .is_none()
    );
}

#[test]
#[trace("FR-044-AC-2", "FR-045-AC-2")]
fn scoped_permissions_require_one_tenant_bearing_asset_and_one_resource_form() {
    let valid = fixtures().join("valid");
    let permission = spec("permission.md");
    let original = fs::read_to_string(valid.join(&permission)).expect("read permission fixture");
    for (name, authored, replacement, diagnostic) in [
        (
            "dangling-asset",
            "target: ASSET-001",
            "target: ASSET-UNKNOWN",
            "[dangling-reference]",
        ),
        (
            "wrong-asset-type",
            "target: ASSET-001",
            "target: ROLE-001",
            "[disallowed-edge-target]",
        ),
        (
            "resource-without-tenant",
            "target: ASSET-001",
            "target: ASSET-LEGACY",
            "[permission-resource-without-tenant]",
        ),
        (
            "permission-without-tenant",
            "tenant: tenant-cedar\n",
            "",
            "semantic.record-invalid",
        ),
        (
            "permission-two-assets",
            "target: ASSET-001",
            "target: ASSET-001\n  - type: acts_on\n    target: ASSET-LEGACY",
            "semantic.record-invalid",
        ),
        (
            "permission-two-forms",
            "verb: read",
            "verb: read\nresource: ix://tenant/records",
            "semantic.record-invalid",
        ),
    ] {
        assert!(
            original.contains(authored),
            "{name} fixture must contain {authored}"
        );
        let corpus = scratch(name);
        copy_tree(&valid, &corpus);
        let changed = corpus.join(&permission);
        fs::write(&changed, original.replacen(authored, replacement, 1))
            .expect("replace permission");
        let outcome = validate(&corpus);
        fs::remove_dir_all(&corpus).expect("remove fixture corpus");
        assert!(!outcome.success, "{name}: invalid permission was accepted");
        let source = changed.display().to_string();
        assert!(
            outcome
                .lines
                .iter()
                .any(|line| line.contains(&source) && line.contains(diagnostic)),
            "{name}: expected {diagnostic}\n{}",
            outcome.lines.join("\n")
        );
    }
}

fn git(corpus: &Path, args: &[&str], input: &str) -> String {
    let mut child = Command::new("git")
        .current_dir(corpus)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start fixture git process");
    child
        .stdin
        .take()
        .expect("git stdin")
        .write_all(input.as_bytes())
        .expect("write fixture git input");
    let result = child
        .wait_with_output()
        .expect("finish fixture git process");
    assert!(
        result.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8(result.stdout)
        .expect("git output UTF-8")
        .trim()
        .to_owned()
}

#[test]
#[trace("FR-044-AC-1", "FR-045-AC-3")]
fn role_permission_and_asset_form_a_resolved_path() {
    let corpus = scratch("security-access-path");
    copy_tree(
        &fixtures().join("valid/security/spec"),
        &corpus.join("spec"),
    );
    git(&corpus, &["init", "-q"], "");
    git(&corpus, &["add", "spec"], "");
    let tree = git(&corpus, &["write-tree"], "");
    let revision = git(
        &corpus,
        &["hash-object", "-t", "commit", "-w", "--stdin"],
        &format!(
            "tree {tree}\nauthor Fixture <fixture@example.invalid> 0 +0000\ncommitter Fixture <fixture@example.invalid> 0 +0000\n\nSecurity access fixture\n"
        ),
    );
    let mut request = json!({
        "schema": "quire.path-query/v1",
        "policy": {"id": "security-access-declarations", "version": "1"},
        "members": [{"repo": "example-org/security-kb", "revision": revision, "coverage": "complete"}],
        "scope": "tenant-cedar",
        "as_of": "2026-12-21T09:00:00Z",
        "seeds": ["ix://example-org/security-kb/ROLE-001"],
        "steps": [
            {"name": "permission", "family": "agent-ix/spec-objects-security:grants_permission", "direction": "forward",
             "from_types": ["role"], "to_types": ["permission"], "repeat": {"min": 1, "max": 1},
             "where": [{"on": "target", "field": "verb", "op": "eq", "value": "read"}]},
            {"name": "resource", "family": "agent-ix/spec-objects-security:acts_on", "direction": "forward",
             "from_types": ["permission"], "to_types": ["asset"], "repeat": {"min": 1, "max": 1},
             "where": [{"on": "target", "field": "tenant", "op": "eq", "value": "tenant-cedar"}]}
        ],
        "limits": {"max_depth": 2, "max_paths": 10, "max_work": 100}
    });
    let query = |request: &Value, endpoint: &str| {
        let request_file = corpus.join("query.json");
        fs::write(&request_file, request.to_string()).expect("write path query");
        let output = Command::new(quire())
            .args(["relations", "--json", "--strict", "--path-query"])
            .arg(request_file)
            .args(module_args())
            .arg("--repo")
            .arg(format!("example-org/security-kb={}", corpus.display()))
            .output()
            .expect("run Quire path query");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let report: Value = serde_json::from_slice(&output.stdout).expect("Quire path report JSON");
        let paths = report["paths"].as_array().expect("witnesses");
        assert_eq!(paths.len(), 1, "{report}");
        assert_eq!(
            paths[0]["hops"][0]["reached"],
            "ix://example-org/security-kb/PERM-001"
        );
        assert_eq!(paths[0]["hops"][1]["reached"], endpoint);
        assert_eq!(report["gaps"], json!([]), "{report}");
    };
    query(&request, "ix://example-org/security-kb/ASSET-001");
    request["seeds"] = json!(["ix://example-org/security-kb/ASSET-001"]);
    request["steps"] = json!([
        {"name": "permission", "family": "agent-ix/spec-objects-security:acts_on", "direction": "reverse",
         "from_types": ["asset"], "to_types": ["permission"], "repeat": {"min": 1, "max": 1},
         "where": [{"on": "target", "field": "verb", "op": "eq", "value": "read"}]},
        {"name": "role", "family": "agent-ix/spec-objects-security:grants_permission", "direction": "reverse",
         "from_types": ["permission"], "to_types": ["role"], "repeat": {"min": 1, "max": 1}, "where": []}
    ]);
    query(&request, "ix://example-org/security-kb/ROLE-001");
    fs::remove_dir_all(&corpus).expect("remove pinned security corpus");
}

/// Implements: FR-005-AC-3, FR-005-AC-4.
#[test]
#[trace("FR-003-AC-4", "FR-005-AC-3", "FR-005-AC-4")]
fn each_skeleton_declaration_extracts_clean_with_its_type_availability() {
    for kind in SKELETON_TYPES {
        let semantic = semantic(&format!("{kind}.md"));
        let expect = |bearing: &[&str]| {
            if bearing.contains(&kind) {
                "available"
            } else {
                "not_applicable"
            }
        };
        assert_eq!(state(&semantic, "fields"), expect(&FIELD_BEARING), "{kind}");
        assert_eq!(
            state(&semantic, "clauses"),
            expect(&CLAUSE_BEARING),
            "{kind}"
        );
        assert_eq!(
            state(&semantic, "operations"),
            expect(&OPERATION_BEARING),
            "{kind}"
        );
        for field in semantic["fields"].as_array().into_iter().flatten() {
            let target = &field["type"]["target"];
            if target["kind"] == "SemanticId" {
                let value = target["value"].as_str().expect("target value");
                assert!(value.starts_with(TYPE_PREFIX), "{kind}: {value}");
            }
        }
    }
}

/// Implements: FR-005-AC-2.
#[test]
#[trace("FR-005-AC-2")]
fn table_and_sysml_forms_extract_to_identical_fields() {
    for kind in ALTERNATES {
        let table = semantic(&format!("{kind}.md"));
        let corpus = scratch(&format!("records-{kind}"));
        copy_tree(&fixtures().join("valid"), &corpus);
        fs::copy(
            support::root().join(format!("spec_objects_security/skeletons/{kind}.sysml.md")),
            corpus.join(spec(&format!("{kind}.md"))),
        )
        .expect("swap in the sysml skeleton");
        let fence = extract_semantic(&corpus, &spec(&format!("{kind}.md")));
        let _ = fs::remove_dir_all(&corpus);
        assert_eq!(table["fieldsForm"], "table", "{kind}");
        assert_eq!(fence["fieldsForm"], "fence", "{kind}");
        assert_eq!(table["fields"], fence["fields"], "{kind}");
    }
}

/// Implements: FR-023-AC-1, FR-023-AC-4, FR-023-AC-6, NFR-004-AC-1,
/// NFR-004-AC-2, NFR-004-AC-3.
#[test]
#[trace(
    "FR-023-AC-1",
    "FR-023-AC-4",
    "FR-023-AC-6",
    "NFR-004-AC-2",
    "NFR-004-AC-3",
    "NFR-004-M-2"
)]
fn regulated_categories_are_read_in_order_and_never_derived() {
    for (document, expected) in [
        ("valid-health-personal.md", json!(["health", "personal"])),
        ("valid-financial-only.md", json!(["financial"])),
        ("valid-health-without-personal.md", json!(["health"])),
        ("valid-level-and-health.md", json!(["health"])),
    ] {
        let semantic = semantic(&format!("classifications/{document}"));
        assert_eq!(
            semantic["record"],
            json!({ "regulatedCategories": expected }),
            "{document}"
        );
        let fields: Vec<&str> = semantic["fields"]
            .as_array()
            .expect("fields")
            .iter()
            .filter_map(|field| field["name"].as_str())
            .collect();
        assert!(fields.contains(&"level"), "{document}: {fields:?}");
    }
    for document in ["absent.md", "absent-health-named-fields.md"] {
        let record = record(&format!("classifications/{document}"));
        assert!(record.get("regulatedCategories").is_none(), "{document}");
        assert!(record.get("level").is_none(), "{document}");
    }
}

#[test]
#[trace("FR-023-AC-13", "NFR-004-AC-4")]
fn that_no_category_applies_is_read_only_as_stated() {
    assert_eq!(
        record("classifications/CLASS-OPENING-HOURS.md"),
        json!({"noRegulatedCategories": true})
    );
    for document in ["absent.md", "absent-health-named-fields.md"] {
        let record = record(&format!("classifications/{document}"));
        for key in ["regulatedCategories", "noRegulatedCategories"] {
            assert!(record.get(key).is_none(), "{document}: {key}");
        }
    }
    let schema = support::root().join("spec_objects_security/schemas/DataClassification.json");
    let schema = fs::read_to_string(schema).expect("the schema");
    let schema: Value = serde_json::from_str(&schema).expect("a JSON schema");
    let key = &schema["properties"]["noRegulatedCategories"];
    assert_eq!(key["const"], true);
    assert!(key.get("default").is_none());
}

#[test]
#[trace("FR-046-AC-1")]
fn field_classification_characteristics_are_projected_independently() {
    assert_eq!(
        record("classifications/CLASS-DIAGNOSIS.md"),
        json!({
            "regulatedCategories": ["health", "personal"],
            "characteristics": ["clinical.emr:diagnosis", "hospital:reportable"]
        })
    );
    assert_eq!(
        record("classifications/CLASS-TURBINE-ID.md"),
        json!({"characteristics": ["industrial:turbine_identifier"]})
    );
    assert_eq!(
        record("classifications/valid-financial-only.md"),
        json!({"regulatedCategories": ["financial"]})
    );
}

fn classification_variant(name: &str, document: &str, from: &str, to: &str) -> PathBuf {
    let corpus = scratch(name);
    copy_tree(&fixtures().join("valid"), &corpus);
    let path = corpus.join(spec(document));
    let contents = fs::read_to_string(&path).expect("read fixture");
    assert!(contents.contains(from), "{document} lacks {from:?}");
    fs::write(path, contents.replacen(from, to, 1)).expect("write fixture variant");
    corpus
}

fn assert_classification_finding(corpus: &Path, document: &str, expected: &[&str]) {
    let outcome = validate(corpus);
    let location = format!("{}:", corpus.join(spec(document)).display());
    let findings: Vec<_> = outcome
        .lines
        .iter()
        .filter_map(|line| {
            line.split_once(location.as_str())
                .map(|(_, message)| message)
        })
        .collect();
    assert!(
        !outcome.success
            && expected
                .iter()
                .all(|part| findings.iter().any(|line| line.contains(part))),
        "expected {expected:?} for {document}, got {findings:?}"
    );
}

#[test]
#[trace("FR-046-AC-2")]
fn field_classification_rejects_invalid_characteristics() {
    let document = "classifications/CLASS-TURBINE-ID.md";
    for (case, characteristics) in [
        ("empty", "[]"),
        (
            "duplicate",
            "[industrial:turbine_identifier, industrial:turbine_identifier]",
        ),
        ("unnamespaced", "[turbine_identifier]"),
    ] {
        let corpus = classification_variant(
            case,
            document,
            "[industrial:turbine_identifier]",
            characteristics,
        );
        assert_classification_finding(&corpus, document, &["characteristics"]);
        fs::remove_dir_all(corpus).expect("remove fixture variant");
    }
}

fn classification_relations(corpus: &Path) -> Value {
    let args = module_args();
    let mut command = Command::new(quire());
    command.args(["relations", "--json"]).args(&args);
    let modules = std::env::var_os("MODULES_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| support::root().join("tools/node_modules/@agent-ix"));
    command.env("IX_FILAMENT_MODULES_PATH", modules);
    for (repo, dir) in members() {
        command
            .arg("--repo")
            .arg(format!("{repo}={}", corpus.join(dir).display()));
    }
    let output = command.output().expect("run quire relations");
    assert!(
        output.status.success(),
        "quire relations failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("quire relations prints JSON")
}

fn decision_row<'a>(report: &'a Value, relation: &str, id: &str) -> &'a Value {
    report["relations"]
        .as_array()
        .expect("relations")
        .iter()
        .find(|entry| entry["name"] == relation)
        .unwrap_or_else(|| panic!("missing relation {relation}"))["rows"]
        .as_array()
        .expect("relation rows")
        .iter()
        .find(|row| row["document"]["id"] == id)
        .unwrap_or_else(|| panic!("missing {relation} row for {id}"))
}

#[test]
#[trace("FR-047-AC-1")]
fn field_reclassification_projects_owned_approval_and_exact_classes() {
    let report = classification_relations(&fixtures().join("valid"));
    let source = decision_row(&report, "reclassification-source", "RECLASS-APPROVED");
    let result = decision_row(&report, "reclassification-result", "RECLASS-APPROVED");
    assert_eq!(
        source["document"]["record"],
        json!({
            "status": "approved",
            "owner": "Fleet data steward",
            "rationale": "The fleet rollup releases only the number of turbines.",
            "evidence": [{"reference": "disclosure-review", "revision": "review-17"}]
        })
    );
    assert_eq!(source["linked"][0]["id"], "CLASS-TURBINE-ID");
    assert_eq!(
        source["linked"][0]["record"]["characteristics"],
        json!(["industrial:turbine_identifier"])
    );
    assert_eq!(result["linked"][0]["id"], "CLASS-TURBINE-AGGREGATE");
    let proposed = decision_row(&report, "reclassification-source", "RECLASS-001");
    assert_eq!(
        proposed["document"]["record"],
        json!({"status": "proposed"})
    );
    let rejected = decision_row(&report, "reclassification-source", "RECLASS-REJECTED");
    assert_eq!(
        rejected["document"]["record"],
        json!({
            "status": "rejected",
            "owner": "Fleet data steward",
            "rationale": "Each reported group contains a single turbine.",
            "evidence": [{"reference": "disclosure-review", "revision": "review-18"}]
        })
    );
}

#[test]
#[trace("FR-047-AC-2")]
fn field_reclassification_rejects_incomplete_approval() {
    let document = "classifications/RECLASS-APPROVED.md";
    for (case, from, to, property) in [
        ("owner-missing", "owner: Fleet data steward\n", "", "owner"),
        (
            "owner-blank",
            "owner: Fleet data steward",
            "owner: '  '",
            "owner",
        ),
        (
            "rationale-missing",
            "rationale: The fleet rollup releases only the number of turbines.\n",
            "",
            "rationale",
        ),
        (
            "evidence-empty",
            "evidence:\n  - {reference: disclosure-review, revision: review-17}",
            "evidence: []",
            "evidence",
        ),
        ("revision-missing", ", revision: review-17", "", "revision"),
    ] {
        let corpus = classification_variant(case, document, from, to);
        assert_classification_finding(&corpus, document, &[property]);
        fs::remove_dir_all(corpus).expect("remove fixture variant");
    }
}

#[test]
#[trace("FR-047-AC-3")]
fn field_reclassification_reports_uncovered_or_invalid_endpoints() {
    let document = "classifications/RECLASS-APPROVED.md";
    let missing = classification_variant(
        "missing-reclassification-result",
        document,
        "  - {type: reclassifies_to, target: CLASS-TURBINE-AGGREGATE}\n",
        "",
    );
    let report = classification_relations(&missing);
    let row = decision_row(&report, "reclassification-result", "RECLASS-APPROVED");
    assert_eq!(row["state"], "uncovered");
    assert_eq!(row["linked"], json!([]));
    fs::remove_dir_all(missing).expect("remove fixture variant");
    for (case, from, to, expected) in [
        (
            "dangling-reclassification",
            "CLASS-TURBINE-AGGREGATE",
            "CLASS-MISSING",
            "[dangling-reference]",
        ),
        (
            "wrong-reclassification-kind",
            "CLASS-TURBINE-AGGREGATE",
            "RECLASS-001",
            "[disallowed-edge-target]",
        ),
        (
            "duplicate-reclassification-result",
            "  - {type: reclassifies_to, target: CLASS-TURBINE-AGGREGATE}",
            "  - {type: reclassifies_to, target: CLASS-TURBINE-AGGREGATE}\n  - {type: reclassifies_to, target: CLASS-DIAGNOSIS}",
            "relationships",
        ),
    ] {
        let corpus = classification_variant(case, document, from, to);
        assert_classification_finding(&corpus, document, &[expected]);
        fs::remove_dir_all(corpus).expect("remove fixture variant");
    }
}

/// Implements: FR-024-AC-4.
#[test]
#[trace("FR-024-AC-4")]
fn the_trust_level_is_the_authored_frontmatter_value() {
    assert_eq!(
        record("trust_boundary.md"),
        json!({ "trust_level": "untrusted" })
    );
    assert_eq!(
        record("unassessed/BOUND-UNASSESSED.md"),
        json!({ "trust_level": "unknown" })
    );
}

/// Implements: FR-014-AC-3, FR-025-AC-9, FR-029-AC-3,
/// NFR-003-AC-2.
#[test]
#[trace("FR-029-AC-3", "FR-080-AC-4", "NFR-003-AC-2", "NFR-003-M-2")]
fn a_control_record_holds_only_its_authored_mappings_effectiveness_and_safeguards() {
    assert_eq!(
        record("control.md"),
        json!({
            "mappings": [
                { "set": "example.invalid/std@1", "clause": "EX-1" },
                { "set": "example.invalid/std@1", "clause": "EX-2" },
            ],
            "effectiveness": "not_assessed",
            "safeguards": ["encrypt-in-transit"],
            "validity_interval": { "start": "2026-01-01T00:00:00Z" },
        })
    );
    assert_eq!(
        record("controls/CTRL-ANON.md"),
        json!({
            "effectiveness": "not_assessed",
            "option_type": "protective",
            "safeguards": ["anonymize"],
            "verification_evidence_refs": ["ix://example-org/security-kb/evidence/EV-CTRL-ANON"],
            "verification_interval_days": 365,
        })
    );
}

#[test]
#[trace(
    "FR-016-AC-4",
    "FR-016-AC-7",
    "FR-016-AC-8",
    "NFR-003-AC-2",
    "NFR-003-M-2"
)]
fn scope_exclusion_keeps_document_identity_and_extracts_only_section_data() {
    let corpus = fixtures().join("valid");
    let document = spec("scope_exclusion.md");
    let validation = validate(&corpus);
    let findings = corpus_findings(&validation.lines, &corpus);
    assert!(findings.is_empty(), "{}", findings.join("\n"));

    let output = Command::new(quire())
        .arg("parse")
        .arg(corpus.join(&document))
        .output()
        .expect("run quire parse");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let parsed: Value = serde_json::from_slice(&output.stdout).expect("quire parse prints JSON");
    assert_eq!(
        parsed["frontmatter"],
        json!({
            "id": "SCOPEX-001",
            "title": "ExampleClauseOutsideComponent",
            "type": "scope_exclusion",
            "object": "scope_exclusion",
        })
    );
    assert_eq!(
        record("scope_exclusion.md"),
        json!({
            "set": "example.invalid/std@1",
            "clause": "EX-1",
            "responsible": "ix://example-org/security-kb/COMP-001",
            "rationale": "The deployment platform owns this clause for every service it hosts.",
            "decision": "temporary_exception",
            "decision_owner": "ix://example-org/security-kb/SEC-OWNER-001",
            "approval_ref": "APPROVAL-001",
            "expires_at": "2026-11-14T12:00:00Z",
        })
    );
}

#[test]
#[trace("FR-039-AC-7")]
fn a_control_record_holds_the_authored_verification_interval_and_no_default() {
    assert_eq!(
        record("controls/CTRL-ANON.md")["verification_interval_days"],
        365
    );
    assert!(
        record("control.md")
            .get("verification_interval_days")
            .is_none()
    );
}

#[test]
#[trace("FR-039-AC-6")]
fn both_control_schemas_admit_a_whole_number_of_days_from_one() {
    for name in ["Control.json", "ControlFrontmatter.json"] {
        let path = root().join("spec_objects_security/schemas").join(name);
        let text = fs::read_to_string(&path).expect("read the control schema");
        let schema: Value = serde_json::from_str(&text).expect("the control schema is JSON");
        let field = &schema["properties"]["verification_interval_days"];
        assert_eq!(field["type"], "integer", "{name}");
        assert_eq!(field["minimum"], 1, "{name}");
        assert!(field.get("default").is_none(), "{name}");
        assert!(
            !schema["required"]
                .as_array()
                .is_some_and(|required| required.contains(&json!("verification_interval_days"))),
            "{name}"
        );
    }
}

/// Implements: FR-039-AC-2, FR-039-AC-4.
#[test]
#[trace("FR-039-AC-2", "FR-039-AC-4")]
fn verification_evidence_and_retention_are_authored_and_never_derived() {
    let control = record("controls/CTRL-ANON.md");
    assert_eq!(
        control["verification_evidence_refs"],
        json!(["ix://example-org/security-kb/evidence/EV-CTRL-ANON"])
    );
    assert!(
        record("control.md")
            .get("verification_evidence_refs")
            .is_none()
    );

    assert_eq!(
        record("audit_event-retention.md")["retention"],
        "Retain event occurrences for 90 days after collection."
    );
    assert!(record("audit_event.md").get("retention").is_none());
}

/// Implements: FR-009-AC-5, FR-010-AC-2, FR-010-AC-7, FR-011-AC-2,
/// FR-011-AC-5, NFR-001-AC-2.
#[test]
#[trace("FR-010-AC-7", "FR-011-AC-2", "NFR-001-AC-2", "NFR-001-M-2")]
fn a_soup_record_emits_exactly_the_keys_written() {
    let full = record("soup/SOUP-010.md");
    assert_eq!(
        keys(&full),
        [
            "disposition_clause",
            "end_of_support",
            "known_anomalies",
            "name",
            "purl",
            "serves",
            "supplier",
            "support_status",
            "version",
        ]
    );
    assert_eq!(full["supplier"], "unknown");
    assert!(full["known_anomalies"][0].get("origin").is_none());
    let minimal = record("soup/SOUP-012.md");
    assert_eq!(keys(&minimal), ["disposition_clause", "purl"]);
    let skeleton = record("soup_record.md");
    assert!(skeleton.get("disposition_clause").is_none());
    assert!(skeleton.get("known_anomalies").is_none());
}

/// Implements: FR-022-AC-6.
#[test]
#[trace("FR-022-AC-6")]
fn vex_statements_keep_one_advisory_assessed_on_two_dates() {
    let statements = record("soup/SOUP-013.md")["vex_statements"].clone();
    let dates: Vec<&str> = statements
        .as_array()
        .expect("vex statements")
        .iter()
        .filter(|statement| statement["advisory"] == "CVE-2026-12345")
        .filter_map(|statement| statement["assessed_at"].as_str())
        .collect();
    assert_eq!(dates, ["2026-11-24", "2026-11-25"]);
}

/// Implements: FR-027-AC-6, NFR-005-AC-3, NFR-005-M-2.
#[test]
#[trace("FR-026-AC-7", "NFR-005-M-2")]
fn risk_and_threat_model_records_keep_only_authored_judgments() {
    assert_eq!(
        record("risk.md"),
        json!({ "likelihood": "possible", "impact": "major", "decision": "undecided" })
    );
    assert_eq!(
        record("risks/RISK-ACCEPTED.md"),
        json!({
            "likelihood": "unlikely",
            "impact": "moderate",
            "decision": "accepted",
            "decided_by": "C. Person",
        })
    );
    assert_eq!(
        record("threat_model.md"),
        json!({ "method": "stride_per_interaction", "reviewed_by": "A. Person" })
    );
}

/// Implements: FR-053-AC-1, FR-053-AC-2, FR-053-AC-3.
#[trace("FR-053-AC-1", "FR-053-AC-2", "FR-053-AC-3")]
#[test]
fn soup_integrity_check_history_preserves_refs_digests_and_outcomes() {
    let check_schema: Value = serde_json::from_slice(
        &fs::read(root().join("spec_objects_security/schemas/IntegrityCheck.json"))
            .expect("read IntegrityCheck schema"),
    )
    .expect("parse IntegrityCheck schema");
    let required: Vec<&str> = check_schema["required"]
        .as_array()
        .expect("IntegrityCheck required keys")
        .iter()
        .map(|key| key.as_str().expect("required key is a string"))
        .collect();
    assert_eq!(
        required,
        [
            "change_ref",
            "method",
            "source_ref",
            "observed_digest",
            "outcome"
        ]
    );
    let soup_record = record("soup/SOUP-013.md");
    let checks = soup_record["integrity_checks"]
        .as_array()
        .expect("integrity check history");
    assert_eq!(checks.len(), 2);
    assert_eq!(checks[0]["change_ref"], "CHG-001");
    assert_eq!(checks[0]["method"], "published_sha256");
    assert_eq!(checks[0]["outcome"], "matched");
    assert_eq!(checks[0]["expected_digest"], checks[0]["observed_digest"]);
    assert_eq!(checks[1]["change_ref"], "CHG-002");
    assert_eq!(checks[1]["outcome"], "mismatched");
    assert_ne!(checks[1]["expected_digest"], checks[1]["observed_digest"]);
    assert!(record("soup/SOUP-012.md").get("integrity_checks").is_none());
    assert!(record("soup_record.md").get("integrity_checks").is_none());
    assert!(soup_record.get("signer").is_none());
    assert!(soup_record.get("acceptance").is_none());
}

#[trace("FR-053-AC-1", "FR-053-AC-5")]
#[test]
fn a_supplier_signature_check_names_the_signer_and_the_key() {
    let validator = support::monitoring::validator("IntegrityCheck");
    let digest = "a".repeat(64);
    let entry = |method: &str, signature: Value| {
        json!({
            "change_ref": "CHG-003", "method": method,
            "source_ref": "https://example.invalid/keys",
            "observed_digest": digest, "outcome": "matched", "signature": signature,
        })
    };
    let signature = |fingerprint: &str| {
        json!({"signer": "Example Release Signing", "key_fingerprint": fingerprint,
            "signature_digest": digest, "digest_algorithm": "sha512"})
    };
    let (openpgp, openpgp_v5) = ("0123456789ABCDEF0123456789ABCDEF01234567", "AB".repeat(32));
    let ssh = format!("SHA256:{}", "a+/9".repeat(11).split_at(43).0);
    for (method, fingerprint) in [
        ("openpgp_signature", openpgp),
        ("openpgp_signature", openpgp_v5.as_str()),
        ("ssh_signature", ssh.as_str()),
    ] {
        let value = entry(method, signature(fingerprint));
        assert!(validator.is_valid(&value), "{value}");
        let mut dated = value.clone();
        dated["signature"]["signed_at"] = json!("2026-01-01T00:00:00Z");
        // An SSH signature states no time and is made over SHA-256 or SHA-512.
        let ssh_entry = method == "ssh_signature";
        assert_eq!(validator.is_valid(&dated), !ssh_entry, "{dated}");
        for (algorithm, accepted) in [
            ("sha1", false),
            ("sha224", !ssh_entry),
            ("sha256", true),
            ("sha384", !ssh_entry),
        ] {
            let mut hashed = value.clone();
            hashed["signature"]["digest_algorithm"] = json!(algorithm);
            assert_eq!(validator.is_valid(&hashed), accepted, "{hashed}");
        }
        let with = |change: &dyn Fn(&mut Value)| {
            let mut changed = value.clone();
            change(&mut changed);
            changed
        };
        for wrong in [
            with(&|check| {
                check.as_object_mut().expect("entry").remove("signature");
            }),
            with(&|check| check["signature"]["signer"] = json!(" ")),
            with(&|check| check["signature"]["signature_digest"] = json!("AA")),
            with(&|check| check["signature"]["digest_algorithm"] = json!("md5")),
            with(&|check| {
                let signature = check["signature"].as_object_mut().expect("signature");
                signature.remove("digest_algorithm");
            }),
            with(&|check| check["signature"]["signed_at"] = json!("2026-01-01")),
            with(&|check| check["signature"]["signed_at"] = json!("2026-99-99T99:99:99Z")),
            with(&|check| check["signature"]["trusted"] = json!(true)),
            with(&|check| check["outcome"] = json!("mismatched")),
            with(&|check| check["expected_digest"] = json!(digest)),
            with(&|check| check["method"] = json!("published_sha256")),
            entry(method, signature("0123")),
        ] {
            assert!(!validator.is_valid(&wrong), "{wrong}");
        }
    }
    for (method, fingerprint) in [
        ("openpgp_signature", ssh.as_str()),
        ("ssh_signature", openpgp),
    ] {
        let crossed = entry(method, signature(fingerprint));
        assert!(!validator.is_valid(&crossed), "{crossed}");
    }
    let mut published = entry("published_sha256", signature(openpgp));
    published["expected_digest"] = json!(digest);
    assert!(!validator.is_valid(&published), "{published}");
    published
        .as_object_mut()
        .expect("entry")
        .remove("signature");
    assert!(validator.is_valid(&published), "{published}");
    published
        .as_object_mut()
        .expect("entry")
        .remove("expected_digest");
    assert!(!validator.is_valid(&published), "{published}");

    let checks = &record("soup/SOUP-014.md")["integrity_checks"];
    assert_eq!(checks[0]["method"], "openpgp_signature");
    assert_eq!(
        checks[0]["signature"]["signer"],
        "Example Release Signing <release@example.invalid>"
    );
    assert_eq!(checks[0]["signature"]["key_fingerprint"], openpgp);
    assert_eq!(checks[1]["method"], "ssh_signature");
    assert_eq!(checks[1]["signature"]["signer"], "Example Release Signing");
}

/// Implements: FR-053-AC-2.
#[trace("FR-053-AC-2")]
#[test]
fn soup_integrity_check_history_accepts_empty_and_singleton_entries() {
    let valid = fixtures().join("valid");
    let path = spec("soup/SOUP-013.md");
    let original = fs::read_to_string(valid.join(&path)).expect("read SOUP fixture");
    let history = "integrity_checks:\n  - change_ref: CHG-001\n    method: published_sha256\n    source_ref: https://example.invalid/releases/0.9.1/SHA256SUMS\n    expected_digest: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n    observed_digest: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n    outcome: matched\n  - change_ref: CHG-002\n    method: published_sha256\n    source_ref: https://example.invalid/releases/0.9.2/SHA256SUMS\n    expected_digest: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n    observed_digest: bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\n    outcome: mismatched";
    assert!(original.contains(history), "fixture history must be stable");
    for (name, replacement, expected_count) in [
        ("empty", "integrity_checks: []", Some(0)),
        (
            "singleton",
            &history[..history.find("\n  - change_ref: CHG-002").unwrap()],
            Some(1),
        ),
        ("absent", "", None),
    ] {
        let corpus = scratch(&format!("soup-history-{name}"));
        copy_tree(&valid, &corpus);
        let changed = corpus.join(&path);
        fs::write(&changed, original.replacen(history, replacement, 1))
            .expect("write history variant");
        let outcome = validate(&corpus);
        let findings = corpus_findings(&outcome.lines, &corpus);
        assert!(findings.is_empty(), "{name}: {}", findings.join("\n"));
        if let Some(count) = expected_count {
            let extracted = extract_semantic(&corpus, &path);
            assert_eq!(
                extracted["record"]["integrity_checks"]
                    .as_array()
                    .unwrap()
                    .len(),
                count
            );
        }
        fs::remove_dir_all(corpus).expect("remove history variant");
    }
}

/// Implements: FR-032-AC-11.
#[trace("FR-032-AC-11")]
#[test]
fn the_vulnerability_skeleton_states_a_status() {
    assert_eq!(record("vulnerability.md")["status"], "open");
}

/// Implements: FR-032-AC-4, FR-032-AC-6.
#[test]
#[trace("FR-032-AC-6")]
fn a_vulnerability_record_holds_its_authored_lifecycle_and_nothing_derived() {
    assert_eq!(
        record("threats/VULN-LIFECYCLE.md"),
        json!({
            "severity": "low",
            "status": "remediated",
            "disposition": "Fixed in the release that rejects expired sessions.",
            "disposition_by": "E. Person",
            "discovered_at": "2026-11-24",
            "disclosed_at": "2028-02-29",
            "fixed_at": "2028-02-29",
        })
    );
}

/// Implements: FR-028-AC-2, FR-028-AC-8.
#[test]
#[trace("FR-028-AC-2", "FR-028-AC-8")]
fn omitted_processing_activity_fields_are_absent() {
    assert_eq!(
        record("model/PA-002.md"),
        json!({
            "role": "processor",
            "processor": "Example Model Provider; privacy@example.invalid",
            "controller": ["Example Services Ltd; privacy@example.invalid"],
            "home_regions": ["US"],
        })
    );
    let controller = record("processing_activity.md");
    assert_eq!(
        keys(&controller),
        [
            "controller",
            "data_subject_categories",
            "home_regions",
            "purposes",
            "retention",
            "role",
        ]
    );
}

/// Implements: FR-048-AC-2, FR-048-AC-5.
#[trace("FR-048-AC-2", "FR-048-AC-5")]
#[test]
fn a_dpia_preserves_its_authored_assessment_and_links() {
    let extracted = semantic("dpia.md");
    assert_eq!(
        extracted["record"],
        json!({
            "id": "DPIA-001",
            "title": "Example data protection impact assessment",
            "type": "dpia",
            "relationships": [
                {"type": "assesses", "target": "ix://example-org/security-kb/PA-001"},
                {"type": "scopes", "target": "ix://example-org/security-kb/CONN-001"},
            ],
            "risks": "Unauthorized disclosure of support data.",
            "measures": "Restrict support access and encrypt stored records.",
            "dpo_advice": "The DPO advised limiting retained support data.",
            "sign_off": "Approved by A. Person on 2026-12-21.",
        })
    );
}

/// Implements: FR-048-AC-3.
#[trace("FR-048-AC-3")]
#[test]
fn a_dpia_requires_nonblank_authored_assessment_fields() {
    let corpus = scratch("dpia-empty-risks");
    copy_tree(&fixtures().join("valid"), &corpus);
    let path = corpus.join(spec("dpia.md"));
    let contents = fs::read_to_string(&path).expect("read DPIA fixture");
    for field in ["risks", "measures", "dpo_advice", "sign_off"] {
        let key_line = contents
            .lines()
            .find(|line| line.starts_with(&format!("{field}: ")))
            .unwrap_or_else(|| panic!("fixture contains authored {field}"));
        for (case, replacement) in [
            ("blank", format!("{field}: \"   \"")),
            ("missing", String::new()),
        ] {
            let changed = contents.replacen(key_line, &replacement, 1);
            assert_ne!(contents, changed, "fixture contains authored {field}");
            fs::write(&path, &changed).expect("write invalid DPIA fixture");

            let mut command = Command::new(quire());
            command
                .args(["--diagnostics-format", "json", "validate", "--strict"])
                .args(module_args())
                .arg(&path);
            let output = command
                .output()
                .unwrap_or_else(|error| panic!("validate {case} DPIA {field}: {error}"));
            let diagnostic = format!(
                "{}\n{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            assert!(
                !output.status.success()
                    && diagnostic.contains(&path.display().to_string())
                    && diagnostic.contains(field),
                "expected located {case} {field} validation diagnostic, got:\n{diagnostic}"
            );
        }
    }
    let _ = fs::remove_dir_all(&corpus);
}

/// Implements: FR-048-AC-8.
#[trace("FR-048-AC-8")]
#[test]
fn a_dpia_may_name_its_own_type_as_its_object_and_no_other() {
    let corpus = scratch("dpia-object");
    copy_tree(&fixtures().join("valid"), &corpus);
    let path = corpus.join(spec("dpia.md"));
    let contents = fs::read_to_string(&path).expect("read DPIA fixture");
    let stated = "object: dpia\n";
    assert!(contents.contains(stated), "the fixture names its object");
    for (object, valid) in [(stated, true), ("", true), ("object: finding\n", false)] {
        fs::write(&path, contents.replacen(stated, object, 1)).expect("write DPIA");
        let output = Command::new(quire())
            .args(["--diagnostics-format", "json", "validate", "--strict"])
            .args(module_args())
            .arg(&path)
            .output()
            .expect("run Quire");
        let diagnostic = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.success(), valid, "{object}: {diagnostic}");
    }
    let _ = fs::remove_dir_all(&corpus);
}

/// Implements: FR-048-AC-4.
#[trace("FR-048-AC-4")]
#[test]
fn a_dpia_requires_processing_and_data_flow_links() {
    let document = "dpia.md";
    let source = fixtures().join("valid").join(spec(document));
    let original = fs::read_to_string(source).expect("read DPIA fixture");
    for (case, relation, relation_name) in [
        (
            "dpia-missing-processing-link",
            "  - target: ix://example-org/security-kb/PA-001\n    type: assesses\n",
            "dpia-assesses-no-processing",
        ),
        (
            "dpia-missing-data-flow-link",
            "  - target: ix://example-org/security-kb/CONN-001\n    type: scopes\n",
            "dpia-scopes-no-data-flow",
        ),
    ] {
        let corpus = scratch(case);
        copy_tree(&fixtures().join("valid"), &corpus);
        let path = corpus.join(spec(document));
        let changed = original.replacen(relation, "", 1);
        assert_ne!(original, changed, "{case} input relation is present");
        fs::write(&path, changed).expect("write missing-link DPIA fixture");

        let report = classification_relations(&corpus);
        let row = decision_row(&report, relation_name, "DPIA-001");
        assert_eq!(row["state"], "uncovered", "{case}: {row}");
        assert_eq!(row["linked"], json!([]), "{case}: {row}");
        fs::remove_dir_all(corpus).expect("remove missing-link corpus");
    }
}

/// Implements: FR-048-AC-4.
#[trace("FR-048-AC-4")]
#[test]
fn a_dpia_rejects_wrong_and_dangling_link_targets() {
    let document = "dpia.md";
    let source = fixtures().join("valid").join(spec(document));
    let original = fs::read_to_string(source).expect("read DPIA fixture");
    for (case, from, to, diagnostic) in [
        (
            "dpia-assesses-wrong-kind",
            "ix://example-org/security-kb/PA-001",
            "ix://example-org/security-kb/DPIA-001",
            "[disallowed-edge-target]",
        ),
        (
            "dpia-assesses-dangling",
            "ix://example-org/security-kb/PA-001",
            "ix://example-org/security-kb/MISSING-PA",
            "[dangling-reference]",
        ),
        (
            "dpia-scopes-wrong-kind",
            "ix://example-org/security-kb/CONN-001",
            "ix://example-org/security-kb/DPIA-001",
            "[disallowed-edge-target]",
        ),
        (
            "dpia-scopes-dangling",
            "ix://example-org/security-kb/CONN-001",
            "ix://example-org/security-kb/MISSING-FLOW",
            "[dangling-reference]",
        ),
    ] {
        let corpus = scratch(case);
        copy_tree(&fixtures().join("valid"), &corpus);
        let path = corpus.join(spec(document));
        let changed = original.replacen(from, to, 1);
        assert_ne!(original, changed, "{case} input target is present");
        fs::write(&path, changed).expect("write invalid-link DPIA fixture");

        assert_classification_finding(&corpus, document, &[diagnostic]);
        fs::remove_dir_all(corpus).expect("remove invalid-link corpus");
    }
}
