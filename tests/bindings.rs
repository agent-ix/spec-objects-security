//! What `quire validate` refuses in the `records_sink` and `records_access`
//! bindings of an `audit_event`. Each case is a passing document with one value
//! changed.
//!
//! The row checks validate the one document, so a passing control exits zero and
//! the exit status of a refused case is its own. A link target resolves only in
//! a bundle, so the link case validates the fixture corpus. That run exits non-zero
//! on the passing corpus too, so the case rests on its finding alone.

mod support;

use std::fs;
use std::process::Command;

use ix_trace_rs::trace;
use support::{copy_tree, corpus_findings, fixtures, module_args, quire, scratch, validate};

const SINK: &str = "audit_event-sink.md";
const ACCESS: &str = "audit_event-access.md";

const SINK_BINDINGS: [(&str, &str); 6] = [
    ("sink_field", "sink_reference"),
    ("categories_field", "data_categories"),
    ("role_field", "actor_role"),
    ("purpose_field", "purpose"),
    ("provider_field", "provider"),
    ("region_field", "region"),
];
const ACCESS_BINDINGS: [(&str, &str); 3] = [
    ("actor_field", "actor_reference"),
    ("item_field", "record_reference"),
    ("action_field", "action"),
];

/// Validate one corpus document, then each variant of it made by replacing
/// `from` with `to`. The document itself must pass; each variant must exit
/// non-zero with a finding on it that carries `expected`.
fn refuses(name: &str, document: &str, cases: &[(String, String, String)]) {
    let dir = scratch(name);
    let path = dir.join(document);
    let location = path.display().to_string();
    let original = fs::read_to_string(fixtures().join("valid/security/spec").join(document))
        .expect("audit event fixture");
    let run = |text: &str| {
        fs::write(&path, text).expect("write document");
        let output = Command::new(quire())
            .arg("validate")
            .arg(&path)
            .args(module_args())
            .output()
            .expect("run quire validate");
        let findings: Vec<String> = format!(
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
        .lines()
        .filter(|line| line.contains(&location))
        .map(str::to_string)
        .collect();
        (output.status.success(), findings)
    };
    let (success, findings) = run(&original);
    assert!(success && findings.is_empty(), "control: {findings:?}");
    for (from, to, expected) in cases {
        assert_eq!(original.matches(from.as_str()).count(), 1, "{from}");
        let (success, findings) = run(&original.replace(from.as_str(), to));
        assert!(
            !success && findings.iter().any(|line| line.contains(expected)),
            "{from:?} -> {to:?}: expected {expected:?}, exit ok: {success}, got {findings:?}"
        );
    }
    fs::remove_dir_all(dir).expect("remove variants");
}

fn omitted(object: &str, bindings: &[(&str, &str)]) -> Vec<(String, String, String)> {
    bindings
        .iter()
        .map(|(key, row)| {
            (
                format!("  {key}: {row}\n"),
                String::new(),
                format!(
                    r#"semantic.record-invalid: declaration record fails the resolved data schema at {object}.{key}: "{key}" is a required property"#
                ),
            )
        })
        .collect()
}

fn unknown_row(object: &str, bindings: &[(&str, &str)]) -> Vec<(String, String, String)> {
    bindings
        .iter()
        .map(|(key, row)| {
            (
                format!("  {key}: {row}\n"),
                format!("  {key}: absent_row\n"),
                format!(
                    r#"semantic.record-invalid: declaration record property {object}.{key} value "absent_row" does not name a Properties row"#
                ),
            )
        })
        .collect()
}

#[test]
#[trace("FR-060-AC-2")]
fn audit_event_records_sink_refuses_each_omitted_key_by_name() {
    refuses(
        "sink-omitted-key",
        SINK,
        &omitted("records_sink", &SINK_BINDINGS),
    );
}

#[test]
#[trace("FR-060-AC-2")]
fn audit_event_records_sink_refuses_each_key_naming_no_row() {
    refuses(
        "sink-unknown-row",
        SINK,
        &unknown_row("records_sink", &SINK_BINDINGS),
    );
}

/// The passing control names `data_categories`, a `1..*` row.
#[test]
#[trace("FR-060-AC-3")]
fn audit_event_records_sink_categories_must_name_a_list_row() {
    refuses(
        "sink-scalar-categories",
        SINK,
        &[(
            "  categories_field: data_categories\n".into(),
            "  categories_field: purpose\n".into(),
            r#"semantic.record-invalid: declaration record property records_sink.categories_field value "purpose" names a Properties row that is not a list"#
                .into(),
        )],
    );
}

#[test]
#[trace("FR-057-AC-3")]
fn audit_event_records_access_refuses_each_omitted_key_by_name() {
    refuses(
        "access-omitted-key",
        ACCESS,
        &omitted("records_access", &ACCESS_BINDINGS),
    );
}

#[test]
#[trace("FR-057-AC-3")]
fn audit_event_records_access_refuses_each_key_naming_no_row() {
    refuses(
        "access-unknown-row",
        ACCESS,
        &unknown_row("records_access", &ACCESS_BINDINGS),
    );
}

#[test]
#[trace("FR-057-AC-3")]
fn audit_event_records_access_refuses_an_identity_actor_row() {
    refuses(
        "access-identity-actor",
        ACCESS,
        &[(
            "| actor_reference | String | 1..1 | minLength: 1 |".into(),
            "| actor_reference | String | 1..1 | identity |".into(),
            r#"IdentityField.json"} is not allowed for {"identity":true,"name":"actor_reference""#
                .into(),
        )],
    );
}

#[test]
#[trace("FR-057-AC-3")]
fn audit_event_records_access_refuses_a_link_to_a_role() {
    let corpus = scratch("access-link-to-role");
    copy_tree(&fixtures().join("valid"), &corpus);
    let control = corpus_findings(&validate(&corpus).lines, &corpus);
    assert!(control.is_empty(), "control: {control:?}");

    let path = corpus.join("security/spec").join(ACCESS);
    let original = fs::read_to_string(&path).expect("audit event fixture");
    let target = "ix://example-org/security-kb/ASSET-001";
    assert_eq!(original.matches(target).count(), 1, "{original}");
    fs::write(
        &path,
        original.replace(target, "ix://example-org/security-kb/ROLE-001"),
    )
    .expect("write variant");
    let findings = corpus_findings(&validate(&corpus).lines, &corpus);
    let location = path.display().to_string();
    assert!(
        findings.iter().any(|line| {
            line.contains(&location)
                && line.contains("authored edge 'records_access_to'")
                && line.contains("target type 'role'")
                && line.contains(r#"forward target list ["asset"] [disallowed-edge-target]"#)
        }),
        "{findings:?}"
    );
    fs::remove_dir_all(corpus).expect("remove link variant");
}
