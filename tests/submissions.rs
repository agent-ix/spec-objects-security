//! The NIST CSF 2.0 submission profile (FR-034).
//!
//! The profile is YAML read by quoin (FR-244). This repository has no YAML
//! parser, and the profile keeps to one shape on purpose: every clause list is
//! a one-line flow sequence `ids: [A, B]` directly under the line naming its
//! set. The test reads that shape and fails on any line it does not expect.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

const PROFILE: &str = "spec_objects_security/submissions/nist-csf-2.0.yaml";

const SETS: [(&str, &str); 1] = [("csf", "spec_objects_security/clauses/nist-csf-2.0.json")];

/// (section id, set id, clause ids) for every clause list in the profile.
fn clause_lists() -> Vec<(String, String, Vec<String>)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(root.join(PROFILE)).expect("profile");
    let mut lists = Vec::new();
    let mut section = None;
    let mut set = None;
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(id) = trimmed
            .strip_prefix("- id: ")
            .filter(|_| line.starts_with("  - id: "))
        {
            section = Some(id.to_owned());
            set = None;
        } else if let Some(rest) = trimmed.strip_prefix("- set: {authority: nist, id: ") {
            let id = rest.split(',').next().expect("set id");
            set = Some(id.to_owned());
        } else if let Some(rest) = trimmed.strip_prefix("ids: [") {
            let ids = rest
                .strip_suffix(']')
                .expect("ids is a one-line flow sequence")
                .split(',')
                .map(|id| id.trim().to_owned())
                .collect();
            lists.push((
                section.clone().expect("ids inside a section"),
                set.take().expect("ids directly under its set"),
                ids,
            ));
        }
    }
    lists
}

fn declared(file: &str) -> Vec<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(root.join(file)).expect("clause set");
    let value: serde_json::Value = serde_json::from_str(&text).expect("json");
    value["clauses"]
        .as_array()
        .expect("clauses")
        .iter()
        .map(|clause| clause["id"].as_str().expect("id").to_owned())
        .collect()
}

/// Implements: FR-034-AC-1.
#[test]
fn every_csf_outcome_is_in_exactly_one_section() {
    let lists = clause_lists();
    for (set, file) in SETS {
        let mut named: BTreeMap<String, usize> = BTreeMap::new();
        for (_, list_set, ids) in &lists {
            if list_set == set {
                for id in ids {
                    *named.entry(id.clone()).or_default() += 1;
                }
            }
        }
        let declared = declared(file);
        for id in &declared {
            assert_eq!(
                named.get(id),
                Some(&1),
                "{set} {id} must be named exactly once"
            );
        }
        for id in named.keys() {
            assert!(declared.contains(id), "{set} does not declare {id}");
        }
    }
}

/// Implements: FR-034-AC-3.
#[test]
fn the_npm_package_ships_the_submissions_directory() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let package = fs::read_to_string(root.join("package.json")).expect("package.json");
    let package: serde_json::Value = serde_json::from_str(&package).expect("json");
    assert!(
        package["files"]
            .as_array()
            .expect("files")
            .iter()
            .any(|entry| entry == "submissions/")
    );
    let stage = fs::read_to_string(root.join("scripts/stage-npm.mjs")).expect("stage-npm");
    assert!(stage.contains(r#""clauses", "profiles", "submissions"]"#));
}

/// The dossier document kinds quoin registers (quoin FR-191, FR-249).
const QUOIN_KINDS: [&str; 18] = [
    "srs",
    "architecture",
    "trace-matrix",
    "rmm",
    "verification-report",
    "soup",
    "anomalies",
    "risk-management",
    "risk-management-plan",
    "release-record",
    "threat-model",
    "software-description",
    "documentation-level-decision",
    "software-design-specification",
    "device-description",
    "records-of-processing",
    "vulnerability-management-plan",
    "security-controls",
];

/// Implements: FR-034-AC-2.
#[test]
fn every_section_names_only_quoin_document_kinds() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(root.join(PROFILE)).expect("profile");
    let mut named = 0;
    for line in text.lines() {
        if let Some(rest) = line.trim().strip_prefix("documents: [") {
            for kind in rest.strip_suffix(']').expect("one-line list").split(',') {
                let kind = kind.trim();
                assert!(QUOIN_KINDS.contains(&kind), "unknown document kind {kind}");
                named += 1;
            }
        }
    }
    assert!(named > 0);
}
