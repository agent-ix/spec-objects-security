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
use support::{copy_tree, corpus_findings, files, fixtures, scratch, validate};

#[test]
#[trace("FR-050-AC-2", "FR-050-AC-4")]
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
#[trace("FR-050-AC-2")]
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
