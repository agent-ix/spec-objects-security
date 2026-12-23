//! This module beside the Governance module: the corporate governance example
//! validates and gives its links, and a policy that governs a threat is
//! refused (IT-003).

mod support;

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::{copy_tree, fixtures, module_args_with_companions, quire, root, scratch};

fn run(command: &str, corpus: &Path, arguments: &[&str]) -> Output {
    Command::new(quire())
        .arg(command)
        .args(arguments)
        .args(module_args_with_companions())
        .arg("--repo")
        .arg(format!("example-org/governance={}", corpus.display()))
        .output()
        .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", quire().display()))
}

/// Quire over the corpus: whether it succeeded and the lines about documents.
fn validate(corpus: &Path, flags: &[&str]) -> (bool, Vec<String>) {
    let output = run("validate", corpus, flags);
    let text = String::from_utf8_lossy(&output.stderr).into_owned();
    let lines = text
        .lines()
        .filter(|line| line.contains(".md:"))
        .map(str::to_owned)
        .collect();
    (output.status.success(), lines)
}

/// The links that one document of the corpus states, sorted.
fn links(corpus: &Path, document: &str) -> Vec<(String, String)> {
    let path = corpus.join("spec").join(document).display().to_string();
    let output = run("extract", corpus, &[&path, "--semantic"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let record: Value = serde_json::from_slice(&output.stdout).expect("extraction JSON");
    assert_eq!(
        record["semantic"]["package"],
        json!("agent-ix/spec-objects-security")
    );
    let mut links: Vec<_> = record["edges"]
        .as_array()
        .expect("edges")
        .iter()
        .map(|edge| {
            let member = |name: &str| edge[name].as_str().expect("edge member").to_owned();
            (member("type"), member("target"))
        })
        .collect();
    links.sort();
    links
}

#[trace("FR-003-AC-8")]
#[test]
fn governance_and_security_modules_check_one_corpus() {
    let roots = module_args_with_companions();
    let names: Vec<_> = roots
        .iter()
        .skip(1)
        .step_by(2)
        .filter_map(|root| Path::new(root).file_name()?.to_str())
        .collect();
    assert_eq!(
        names,
        [
            "spec-artifacts-iso",
            "spec-artifacts-process",
            "spec-objects-architecture",
            "spec-objects-business",
            "spec-objects-governance",
            "spec-objects-safety",
            "spec_objects_security",
        ]
    );

    let corpus = scratch("governance");
    copy_tree(
        &root().join("examples/corporate-governance"),
        &corpus.join("spec"),
    );
    let (success, lines) = validate(&corpus, &["--okf"]);
    assert!(success, "{lines:?}");
    assert_eq!(lines, [""; 0]);
    let (_, lines) = validate(&corpus, &["--okf", "--strict"]);
    let unchecked = |line: &String| line.ends_with("language ocl is carried unchecked [semantic]");
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines.iter().all(unchecked), "{lines:?}");

    for (document, expected) in [
        (
            "policy.md",
            &[("governs", "CG-CTRL-001"), ("governs", "CG-ROLE-001")][..],
        ),
        (
            "control.md",
            &[("implements", "CG-POL-001"), ("mitigates", "CG-RISK-001")],
        ),
        ("risk.md", &[("arises_from", "CG-THREAT-001")]),
        (
            "audit_finding.md",
            &[("references", "CG-CTRL-001"), ("traces_to", "CG-RISK-001")],
        ),
    ] {
        let expected: Vec<_> = expected
            .iter()
            .map(|(kind, target)| ((*kind).to_owned(), (*target).to_owned()))
            .collect();
        assert_eq!(links(&corpus, document), expected, "{document}");
    }

    fs::copy(
        fixtures()
            .join("invalid/policy-governs-threat/security/spec/corporate-governance/policy.md"),
        corpus.join("spec/policy.md"),
    )
    .expect("replace the policy");
    let (success, lines) = validate(&corpus, &["--okf", "--strict"]);
    assert!(!success, "{lines:?}");
    assert!(
        lines.iter().any(|line| {
            !line.starts_with("warning: ")
                && line.contains("[disallowed-edge-target]")
                && line.contains("'governs'")
                && line.contains("'CG-THREAT-001'")
        }),
        "{lines:?}"
    );
    fs::remove_dir_all(corpus).expect("remove the scratch corpus");
}
