//! The advisory relation checks stay warnings under `--strict` and are
//! tunable one by one through `--severity trace:<check>=<level>`.
//!
//! Each row overlays one invalid case on the valid corpus, then validates it
//! as the corpus suite does plus one `--severity` override.

mod support;

use std::fs;
use std::path::Path;
use std::process::Command;

use ix_trace_rs::trace;
use support::{copy_tree, corpus_findings, fixtures, members, module_args, quire, scratch};

/// (invalid case, check) pairs: the case raises exactly that advisory check.
const CHECKS: [(&str, &str); 4] = [
    ("nfr-security-without-mitigates", "unjustified-security-nfr"),
    ("soup-serves-no-requirement", "soup-serves-no-requirement"),
    (
        "soup-requirements-fr-uncovered",
        "fr-without-soup-requirements",
    ),
    (
        "soup-requirements-nfr-uncovered",
        "nfr-without-soup-requirements",
    ),
];

/// Findings tagged `[check]` and whether the run succeeded.
fn run(corpus: &Path, check: &str, level: Option<&str>) -> (bool, Vec<String>) {
    let mut command = Command::new(quire());
    command
        .args(["validate", "--okf", "--strict"])
        .args(module_args());
    if let Some(level) = level {
        command
            .arg("--severity")
            .arg(format!("trace:{check}={level}"));
    }
    for (repo, dir) in members() {
        command
            .arg("--repo")
            .arg(format!("{repo}={}", corpus.join(dir).display()));
    }
    let output = command
        .output()
        .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", quire().display()));
    let lines: Vec<String> = String::from_utf8_lossy(&output.stderr)
        .lines()
        .chain(String::from_utf8_lossy(&output.stdout).lines())
        .map(str::to_string)
        .collect();
    let tag = format!("[{check}]");
    let tagged = corpus_findings(&lines, corpus)
        .into_iter()
        .filter(|line| line.trim_end().ends_with(&tag))
        .collect();
    (output.status.success(), tagged)
}

/// Implements: FR-008-AC-5, FR-013-AC-5, FR-030-AC-6, FR-030-AC-9.
#[test]
#[trace("FR-013-AC-5", "FR-030-AC-6")]
fn each_advisory_check_is_a_warning_that_can_be_promoted_or_switched_off() {
    let mut failures = Vec::new();
    for (case, check) in CHECKS {
        let corpus = scratch(&format!("severity-{case}"));
        copy_tree(&fixtures().join("valid"), &corpus);
        copy_tree(&fixtures().join("invalid").join(case), &corpus);
        let _ = fs::remove_file(corpus.join("expected-diagnostic.txt"));

        let (_, plain) = run(&corpus, check, None);
        if plain.len() != 1 || !plain[0].starts_with("warning:") {
            failures.push(format!("{check}: expected one warning, got {plain:?}"));
        }
        let (success, promoted) = run(&corpus, check, Some("error"));
        if success || promoted.len() != 1 || promoted[0].starts_with("warning:") {
            failures.push(format!(
                "{check}=error: expected one error and a failing run, got {promoted:?} (exit ok: {success})"
            ));
        }
        let (_, off) = run(&corpus, check, Some("off"));
        if !off.is_empty() {
            failures.push(format!("{check}=off: expected no finding, got {off:?}"));
        }
        let _ = fs::remove_dir_all(&corpus);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
