//! Records of other modules that a control, a risk and an audit finding name by
//! role. The module under `tests/fixtures/modules/role-targets` stands in for
//! those modules.

mod support;

use ix_trace_rs::trace;
use std::fs;

use support::{copy_tree, corpus_findings, fixtures, scratch, validate_with};

/// The findings on the valid corpus with `links`, each a document, verb and
/// target, added to the links of those documents.
fn findings(case: &str, links: &[(&str, &str, &str)]) -> Vec<String> {
    let dir = scratch(case);
    copy_tree(&fixtures().join("valid"), &dir);
    for (id, object) in [
        ("SYS-901", "test_system"),
        ("LINK-901", "test_link"),
        ("GP-901", "test_policy"),
        ("GC-901", "test_control"),
    ] {
        fs::write(
            dir.join(format!("security/spec/{id}.md")),
            format!(
                "---\nid: {id}\ntitle: \"{id}\"\ntype: {object}\nobject: {object}\n---\n# {id}\n"
            ),
        )
        .expect("write record");
    }
    for (document, verb, target) in links {
        let path = dir.join(format!("security/spec/{document}.md"));
        let text = fs::read_to_string(&path).expect("document");
        let link = format!("\nrelationships:\n  - target: {target}\n    type: {verb}\n");
        let linked = if text.contains("\nrelationships:\n") {
            text.replacen("\nrelationships:\n", &link, 1)
        } else {
            text.replacen("\n---\n", &format!("{link}---\n"), 1)
        };
        fs::write(&path, linked).expect("write link");
    }
    let module = fixtures()
        .join("modules/role-targets")
        .display()
        .to_string();
    let outcome = validate_with(&dir, &["--module", &module]);
    let found = corpus_findings(&outcome.lines, &dir);
    let _ = fs::remove_dir_all(&dir);
    found
}

#[trace("FR-078-AC-3", "FR-079-AC-3")]
#[test]
fn a_control_a_risk_and_a_finding_name_records_of_other_modules() {
    let links = [
        ("control", "protects", "SYS-901"),
        ("control", "implements", "GP-901"),
        ("risk", "references", "SYS-901"),
        ("audit_finding", "references", "SYS-901"),
        ("audit_finding", "references", "GC-901"),
    ];
    assert_eq!(findings("role-targets", &links), [""; 0]);
}

#[trace("FR-079-AC-3")]
#[test]
fn a_control_protects_no_policy_or_control_of_another_module() {
    for target in ["GP-901", "GC-901"] {
        let found = findings("role-refused", &[("control", "protects", target)]);
        assert!(
            found
                .iter()
                .any(|line| line.contains("control.md") && line.contains("disallowed-edge-target")),
            "{target}: {found:?}"
        );
    }
}

#[trace("FR-084-AC-1")]
#[test]
fn a_threat_and_a_threat_model_name_records_of_other_modules() {
    let links = [
        ("threat", "threatens", "LINK-901"),
        ("threat_model", "scopes", "LINK-901"),
    ];
    assert_eq!(findings("threat-targets", &links), [""; 0]);
}

/// The rule is the one of the stand-in module, under a check of this one.
#[trace("FR-084-AC-3")]
#[test]
fn a_module_asks_the_same_of_its_own_links() {
    let crossing = [
        ("LINK-901", "carries", "RC-PERSONAL"),
        ("LINK-901", "crosses", "BOUND-001"),
    ];
    let open = findings("crossing-open", &crossing);
    assert_eq!(open.len(), 1, "{open:?}");
    assert!(
        open[0].contains("LINK-901") && open[0].contains("[personal-across-untrusted-boundary]"),
        "{open:?}"
    );
    let mut safe = crossing.to_vec();
    safe.push(("control", "protects", "LINK-901"));
    assert_eq!(findings("crossing-safe", &safe), [""; 0]);
}
