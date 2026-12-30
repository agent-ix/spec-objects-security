//! Validate the fixture corpus with Quire under `--strict`.
//!
//! - `tests/fixtures/valid` must pass. The only findings allowed are the
//!   bundle-level findings a corpus without requirement documents raises.
//! - Each `tests/fixtures/invalid/<case>` overlays its files on the valid
//!   corpus and must fail with every diagnostic named in
//!   `expected-diagnostic.txt` (one per line), reported against one of the
//!   case's own files.

mod support;

use std::fs;
use std::path::{Path, PathBuf};

use ix_trace_rs::trace;
use serde_json::json;
use support::{copy_tree, corpus_findings, extract_semantic, files, fixtures, scratch, validate};

#[test]
#[trace(
    "FR-008-AC-3",
    "FR-008-AC-4",
    "FR-008-AC-7",
    "FR-008-AC-8",
    "FR-009-AC-2",
    "FR-012-AC-2",
    "FR-012-AC-3",
    "FR-022-AC-2",
    "FR-022-AC-4",
    "FR-022-AC-7",
    "FR-024-AC-1",
    "FR-028-AC-1",
    "FR-032-AC-5",
    "FR-032-AC-9",
    "FR-025-AC-16",
    "FR-050-AC-2",
    "FR-050-AC-4",
    "FR-053-AC-2",
    "FR-054-AC-2",
    "FR-054-AC-11",
    "FR-054-AC-12",
    "FR-057-AC-2",
    "FR-060-AC-5"
)]
fn valid_corpus_passes_strict_validation() {
    let valid = fixtures().join("valid");
    let findings = corpus_findings(&validate(&valid).lines, &valid);
    assert!(
        findings.is_empty(),
        "valid corpus raised:\n{}",
        findings.join("\n")
    );
}

#[test]
#[trace("FR-016-AC-3", "FR-016-AC-9")]
fn scope_exclusion_enforces_disposition_and_expiry() {
    let corpus = scratch("scope-exclusion-disposition");
    copy_tree(&fixtures().join("valid"), &corpus);
    let path = corpus.join("security/spec/scope_exclusion.md");
    let location = path.display().to_string();
    let original = fs::read_to_string(&path).expect("scope exclusion fixture");
    let (without_expiry, _) = original
        .split_once("\n## Expires at\n")
        .expect("expiry section");
    let forbidden_expiry = r#"{"required":["expires_at"]} is not allowed"#;
    let required_expiry = r#"at expires_at: "expires_at" is a required property"#;
    for (label, document, expected) in [
        ("UTC expiry", original.clone(), None),
        (
            "numeric offset expiry",
            original.replace("12:00:00Z", "05:00:00-07:00"),
            None,
        ),
        (
            "delegated without expiry",
            without_expiry.replace("`temporary_exception`", "`delegated`"),
            None,
        ),
        (
            "accepted risk without expiry",
            without_expiry.replace("`temporary_exception`", "`accepted_risk`"),
            None,
        ),
        (
            "unknown decision",
            without_expiry.replace("`temporary_exception`", "`unknown`"),
            Some(r#"at decision: "unknown" does not match"#),
        ),
        (
            "temporary exception without expiry",
            without_expiry.to_owned(),
            Some(required_expiry),
        ),
        (
            "temporary exception with empty expiry",
            original.replace("`2026-11-14T12:00:00Z`", ""),
            Some(required_expiry),
        ),
        (
            "delegated with expiry",
            original.replace("`temporary_exception`", "`delegated`"),
            Some(forbidden_expiry),
        ),
        (
            "accepted risk with expiry",
            original.replace("`temporary_exception`", "`accepted_risk`"),
            Some(forbidden_expiry),
        ),
        (
            "malformed expiry",
            original.replace("2026-11-14T12:00:00Z", "tomorrow"),
            Some(r#"at expires_at: "tomorrow" does not match"#),
        ),
        (
            "expiry without timezone",
            original.replace("12:00:00Z", "12:00:00"),
            Some(r#"at expires_at: "2026-11-14T12:00:00" does not match"#),
        ),
    ] {
        fs::write(&path, document).expect("write scope exclusion variant");
        let outcome = validate(&corpus);
        let findings = corpus_findings(&outcome.lines, &corpus);
        if let Some(expected) = expected {
            assert!(
                !outcome.success
                    && findings.iter().any(|line| {
                        line.contains(&location)
                            && line.contains("semantic.record-invalid")
                            && line.contains(expected)
                    }),
                "{label}: expected {expected:?}, got {findings:?}"
            );
        } else {
            assert!(findings.is_empty(), "{label}: {findings:?}");
        }
    }
    fs::remove_dir_all(corpus).expect("remove scope exclusion variants");
}

#[test]
#[trace("FR-016-AC-3", "FR-016-AC-10")]
fn a_not_applicable_exclusion_needs_a_reason_and_a_decider_and_takes_no_expiry() {
    let corpus = scratch("scope-exclusion-not-applicable");
    copy_tree(&fixtures().join("valid"), &corpus);
    let path = corpus.join("security/spec/scope_exclusion.md");
    let original = fs::read_to_string(&path).expect("scope exclusion fixture");
    let (temporary, _) = original
        .split_once("\n## Expires at\n")
        .expect("expiry section");
    let excluded = temporary.replace("`temporary_exception`", "`not_applicable`");

    fs::write(&path, &excluded).expect("write not_applicable exclusion");
    let findings = corpus_findings(&validate(&corpus).lines, &corpus);
    assert!(findings.is_empty(), "{findings:?}");
    assert_eq!(
        extract_semantic(&corpus, "security/spec/scope_exclusion.md")["record"],
        json!({
            "set": "example.invalid/std@1",
            "clause": "EX-1",
            "responsible": "ix://example-org/security-kb/COMP-001",
            "rationale": "The deployment platform owns this clause for every service it hosts.",
            "decision": "not_applicable",
            "decision_owner": "ix://example-org/security-kb/SEC-OWNER-001",
            "approval_ref": "APPROVAL-001",
        })
    );

    let reason = "`The deployment platform owns this clause for every service it hosts.`";
    let missing = |key: &str| format!(r#"at {key}: "{key}" is a required property"#);
    let blank = r"at rationale: ";
    for (document, expected) in [
        (excluded.replace(reason, ""), blank.to_owned()),
        (excluded.replace(reason, "`   `"), blank.to_owned()),
        (
            excluded.replace(&format!("## Rationale\n\n{reason}\n\n"), ""),
            missing("rationale"),
        ),
        (
            excluded.replace("## Decision owner\n\n`SEC-OWNER-001`\n\n", ""),
            missing("decision_owner"),
        ),
        (
            original.replace("`temporary_exception`", "`not_applicable`"),
            r#"{"required":["expires_at"]} is not allowed"#.to_owned(),
        ),
    ] {
        assert_ne!(
            document, excluded,
            "the variant for {expected} changed nothing"
        );
        fs::write(&path, document).expect("write refused exclusion");
        assert_scope_exclusion_finding(&corpus, &["semantic.record-invalid", &expected]);
    }
    fs::remove_dir_all(corpus).expect("remove scope exclusion variants");
}

#[test]
#[trace("FR-016-AC-4")]
fn scope_exclusion_names_each_omitted_required_section() {
    let corpus = scratch("scope-exclusion-omissions");
    copy_tree(&fixtures().join("valid"), &corpus);
    let path = corpus.join("security/spec/scope_exclusion.md");
    let original = fs::read_to_string(&path).expect("scope exclusion fixture");
    for (heading, key) in [
        ("Set", "set"),
        ("Clause", "clause"),
        ("Responsible", "responsible"),
        ("Rationale", "rationale"),
        ("Decision", "decision"),
        ("Decision owner", "decision_owner"),
        ("Approval ref", "approval_ref"),
    ] {
        let (prefix, section) = original
            .split_once(&format!("\n## {heading}\n"))
            .unwrap_or_else(|| panic!("fixture is missing {heading}"));
        let (_, suffix) = section.split_once("\n## ").expect("following heading");
        fs::write(&path, format!("{prefix}\n## {suffix}")).expect("omit required section");
        assert_scope_exclusion_finding(
            &corpus,
            &[
                "semantic.record-invalid",
                &format!(r#"at {key}: "{key}" is a required property"#),
            ],
        );
    }
    fs::remove_dir_all(corpus).expect("remove scope exclusion variants");
}

#[test]
#[trace("FR-016-AC-7")]
fn scope_exclusion_refuses_qualified_references_to_existing_bundle_artifacts() {
    let corpus = scratch("scope-exclusion-qualified-references");
    copy_tree(&fixtures().join("valid"), &corpus);
    let path = corpus.join("security/spec/scope_exclusion.md");
    let original = fs::read_to_string(&path).expect("scope exclusion fixture");
    for (key, id, reference) in [
        (
            "responsible",
            "COMP-001",
            "ix://example-org/security-kb/COMP-001",
        ),
        (
            "decision_owner",
            "SEC-OWNER-001",
            "ix://example-org/security-kb/SEC-OWNER-001",
        ),
        (
            "responsible",
            "COMP-001",
            "ix://example-org/shared-kb/THREAT-SHARED",
        ),
    ] {
        let document = original.replace(&format!("`{id}`"), &format!("`{reference}`"));
        fs::write(&path, document).expect("write qualified reference");
        assert_scope_exclusion_finding(
            &corpus,
            &[
                &format!("[scope_exclusion] '{key}':"),
                reference,
                "does not match pattern",
            ],
        );
    }
    fs::remove_dir_all(corpus).expect("remove scope exclusion variants");
}

fn assert_scope_exclusion_finding(corpus: &Path, expected: &[&str]) {
    let path = corpus.join("security/spec/scope_exclusion.md");
    let location = path.display().to_string();
    let outcome = validate(corpus);
    let findings = corpus_findings(&outcome.lines, corpus);
    assert!(
        !outcome.success
            && findings.iter().any(|line| {
                line.contains(&location) && expected.iter().all(|part| line.contains(part))
            }),
        "expected {expected:?}, got {findings:?}"
    );
}

#[test]
#[trace(
    "FR-005-AC-5",
    "FR-006-AC-5",
    "FR-007-AC-2",
    "FR-008-AC-9",
    "FR-008-AC-10",
    "FR-009-AC-2",
    "FR-012-AC-2",
    "FR-016-AC-7",
    "FR-022-AC-2",
    "FR-022-AC-4",
    "FR-022-AC-7",
    "FR-023-AC-2",
    "FR-023-AC-3",
    "FR-024-AC-2",
    "FR-024-AC-3",
    "FR-028-AC-4",
    "FR-028-AC-6",
    "FR-032-AC-5",
    "FR-032-AC-9",
    "FR-023-AC-14",
    "FR-025-AC-16",
    "FR-050-AC-2",
    "FR-053-AC-2",
    "FR-054-AC-3",
    "FR-054-AC-4",
    "FR-054-AC-5",
    "FR-054-AC-7",
    "FR-054-AC-8",
    "FR-054-AC-11",
    "FR-054-AC-12",
    "FR-054-AC-13",
    "FR-057-AC-2",
    "FR-060-AC-4",
    "FR-060-AC-5",
    "FR-060-AC-6",
    "FR-076-AC-3",
    "FR-077-AC-1",
    "FR-077-AC-2",
    "FR-078-AC-1",
    "FR-079-AC-1",
    "FR-084-AC-2"
)]
fn each_invalid_case_raises_its_diagnostic() {
    let valid = fixtures().join("valid");
    let Ok(entries) = fs::read_dir(fixtures().join("invalid")) else {
        return;
    };
    let mut cases: Vec<PathBuf> = entries.map(|e| e.expect("case").path()).collect();
    cases.sort();
    let mut failures = Vec::new();
    for case in cases {
        let name = case
            .file_name()
            .expect("case name")
            .to_string_lossy()
            .into_owned();
        let expected: Vec<String> = fs::read_to_string(case.join("expected-diagnostic.txt"))
            .unwrap_or_else(|e| panic!("invalid/{name}/expected-diagnostic.txt: {e}"))
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_string)
            .collect();
        let changed: Vec<PathBuf> = files(&case)
            .into_iter()
            .filter(|path| path != Path::new("expected-diagnostic.txt"))
            .collect();
        let dir = scratch(&name);
        copy_tree(&valid, &dir);
        copy_tree(&case, &dir);
        let outcome = validate(&dir);
        let findings = corpus_findings(&outcome.lines, &dir);
        let on_changed: Vec<&String> = findings
            .iter()
            .filter(|line| {
                changed
                    .iter()
                    .any(|path| line.contains(&dir.join(path).display().to_string()))
            })
            .collect();
        let missing: Vec<&String> = expected
            .iter()
            .filter(|want| !on_changed.iter().any(|line| line.contains(want.as_str())))
            .collect();
        if outcome.success || !missing.is_empty() {
            failures.push(format!(
                "invalid/{name}: expected {missing:?} (exit ok: {})\n  {}",
                outcome.success,
                findings.join("\n  ")
            ));
        }
        let _ = fs::remove_dir_all(&dir);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The module's own link targets resolve without the Governance module, whose
/// types own a control through the `owning-unit` role this module declares, and
/// without a module whose types carry `assessable` or the roles of a policy or
/// control of another module.
#[test]
#[trace("FR-077-AC-3", "FR-078-AC-2", "FR-079-AC-2", "FR-084-AC-4")]
fn the_module_names_no_unknown_role_or_verb() {
    let unknown: Vec<String> = validate(&fixtures().join("valid"))
        .lines
        .into_iter()
        .filter(|line| {
            line.starts_with("Unknown") && line.contains("'spec-objects-security'")
                || line.contains("declared-model-dropped")
        })
        .collect();
    assert_eq!(unknown, [""; 0]);
}
