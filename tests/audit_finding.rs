//! FR-072: what an audit finding must state about what was read and what is
//! missing.

mod support;

use std::fs;

use ix_trace_rs::trace;
use serde_json::json;
use support::{copy_tree, corpus_findings, extract_semantic, fixtures, scratch, validate};

const READ: &str = "evidence_read:\n  - file: logs/access.md\n";

fn finding(id: &str, frontmatter: &str) -> String {
    format!(
        "---\nid: {id}\ntitle: \"{id}\"\ntype: audit_finding\nobject: audit_finding\n{frontmatter}---\n\
         # [{id}] {id}\n\n## Recommendation\n\nKeep the record.\n\n## Properties\n\n\
         | Field | Type | Multiplicity | Constraints |\n|---|---|---|---|\n\
         | finding_id | UUID | 1..1 | identity |\n| status | String | 1..1 | minLength: 1 |\n"
    )
}

#[test]
#[trace("FR-072-AC-1")]
fn extraction_holds_the_authored_question_verdict_evidence_and_gaps() {
    let extracted = extract_semantic(&fixtures().join("valid"), "security/spec/audit_finding.md");
    assert_eq!(extracted["diagnostics"], json!([]), "{extracted}");
    let record = &extracted["record"];
    assert_eq!(record["question"], "Q-IDP-001");
    assert_eq!(record["verdict"], "major");
    assert_eq!(
        record["evidence_read"],
        json!([
            { "file": "config/idp/tenant-default.yaml", "place": "refresh_token" },
            { "file": "docs/runbooks/release-gate.md" }
        ])
    );
    assert_eq!(
        record["missing"],
        json!(["No record that refresh-token rotation is on for any tenant integration."])
    );
}

/// Each refused finding, with text its diagnostic must carry. The accepted
/// findings have none.
#[test]
#[trace("FR-072-AC-2", "FR-072-AC-3", "FR-072-AC-4")]
fn an_incomplete_finding_is_refused() {
    let asked = |verdict: &str| format!("{READ}question: Q-1\nverdict: {verdict}\n");
    let gap = "missing:\n  - No review record.\n";
    let mut cases: Vec<(String, Option<&str>)> = vec![
        // Accepted.
        (READ.to_string(), None),
        (asked("conforms"), None),
        // Evidence read.
        (String::new(), Some("evidence_read")),
        ("evidence_read: []\n".into(), Some("evidence_read")),
        (
            "evidence_read:\n  - place: line 3\n".into(),
            Some("evidence_read"),
        ),
        (
            "evidence_read:\n  - file: \" \"\n".into(),
            Some("evidence_read"),
        ),
        (format!("{READ}    place: \" \"\n"), Some("evidence_read")),
        (format!("{READ}    page: 3\n"), Some("evidence_read")),
        // Question and verdict.
        (format!("{READ}question: Q-1\n"), Some("verdict")),
        (format!("{READ}verdict: conforms\n"), Some("question")),
        (
            format!("{READ}question: \" \"\nverdict: conforms\n"),
            Some("question"),
        ),
        (asked("passed"), Some("verdict")),
        // What is missing.
        (format!("{}missing: []\n", asked("major")), Some("missing")),
        (
            format!("{}missing:\n  - \" \"\n", asked("major")),
            Some("missing"),
        ),
    ];
    for verdict in ["conforms_in_part", "minor", "major", "cannot_judge"] {
        cases.push((asked(verdict), Some("missing")));
        cases.push((format!("{}{gap}", asked(verdict)), None));
    }
    cases.push((
        "question: Q-1\nverdict: cannot_judge\nmissing:\n  - No package.\n".into(),
        Some("evidence_read"),
    ));

    let corpus = scratch("audit-finding");
    copy_tree(&fixtures().join("valid"), &corpus);
    let dir = corpus.join("security/spec/audit");
    fs::create_dir_all(&dir).expect("create the case directory");
    for (number, (frontmatter, _)) in cases.iter().enumerate() {
        let id = format!("FIND-C{number:02}");
        fs::write(dir.join(format!("{id}.md")), finding(&id, frontmatter)).expect("write a case");
    }

    let outcome = validate(&corpus);
    let findings = corpus_findings(&outcome.lines, &corpus);
    for (number, (frontmatter, refused)) in cases.iter().enumerate() {
        let file = format!("FIND-C{number:02}.md");
        let own: Vec<&String> = findings
            .iter()
            .filter(|line| line.contains(&file))
            .collect();
        match refused {
            None => assert!(own.is_empty(), "{frontmatter}: {own:?}"),
            Some(key) => assert!(
                own.iter()
                    .any(|line| line.contains("semantic.record-invalid") && line.contains(key)),
                "{frontmatter}: {own:?}"
            ),
        }
    }
    fs::remove_dir_all(corpus).expect("remove the scratch corpus");
}
