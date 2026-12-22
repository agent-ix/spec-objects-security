//! Reader profiles for enterprise audit and regulatory evidence packages.

use ix_trace_rs::trace;
use saphyr::{LoadableYamlNode, Yaml};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Command;

const ROOT: &str = "spec_objects_security/submissions";
const KNOWN_DOCUMENTS: &[&str] = &[
    "architecture",
    "approval-trail",
    "anomalies",
    "incidents",
    "risk-management",
    "risk-management-plan",
    "security-controls",
    "release-record",
    "verification-report",
    "soup",
    "threat-model",
    "srs",
    "vulnerability-management-plan",
    "software-description",
];

fn profile(name: &str) -> Yaml<'static> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(ROOT)
        .join(format!("{name}.yaml"));
    let text = fs::read_to_string(path).expect("profile file");
    let docs = Yaml::load_from_str(&text).expect("valid YAML");
    assert_eq!(docs.len(), 1, "one profile document");
    docs.into_iter().next().unwrap()
}

#[trace("FR-051-AC-1", "FR-051-AC-2", "FR-051-AC-3", "FR-051-AC-4")]
#[test]
fn enterprise_profiles_map_only_registered_dossier_kinds_and_request_client_evidence() {
    for name in [
        "sox-itgc-audit-period",
        "soc2-iso27001-audit-period",
        "dora-ict-change-management",
    ] {
        let doc = profile(name);
        assert_eq!(doc["schemaVersion"].as_str(), Some("submission-profile-v1"));
        assert_eq!(doc["name"].as_str(), Some(name));
        let sections = doc["sections"].as_sequence().expect("sections");
        assert!(!sections.is_empty());
        for section in sections {
            assert!(
                section
                    .as_mapping()
                    .and_then(|mapping| mapping.get(&Yaml::value_from_str("clauses")))
                    .is_none(),
                "these reader layouts do not claim a legal clause set"
            );
            let kinds = section["documents"].as_sequence().expect("document kinds");
            assert!(!kinds.is_empty());
            for kind in kinds {
                assert!(
                    KNOWN_DOCUMENTS.contains(&kind.as_str().unwrap()),
                    "unknown Dossier kind {kind:?}"
                );
            }
            assert!(
                section["clientProvided"]
                    .as_sequence()
                    .is_some_and(|items| !items.is_empty()),
                "each reader section records client evidence that may be missing"
            );
        }
    }
}

#[trace("FR-043-AC-1", "FR-043-AC-2", "FR-051-AC-5")]
#[test]
fn cra_and_nis2_profiles_keep_exact_clause_set_identity_and_complete_unique_clause_coverage() {
    for (name, authority, set_id, version, clause_file) in [
        (
            "eu-cra-2024-2847",
            "eu",
            "cra-2024-2847",
            "2024-11-20",
            "eu-cra-2024-2847.json",
        ),
        (
            "nis2-2024-2690",
            "eu",
            "nis2-2024-2690",
            "2024-10-17",
            "nis2-2024-2690.json",
        ),
    ] {
        let p = profile(name);
        let set_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("spec_objects_security/clauses")
            .join(clause_file);
        let set: serde_json::Value = serde_json::from_slice(&fs::read(set_path).unwrap()).unwrap();
        let expected: BTreeSet<_> = set["clauses"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["id"].as_str().unwrap().to_owned())
            .collect();
        let mut actual = BTreeSet::new();
        for section in p["sections"].as_sequence().unwrap() {
            for reference in section["clauses"].as_sequence().into_iter().flatten() {
                let key = &reference["set"];
                assert_eq!(key["authority"].as_str(), Some(authority));
                assert_eq!(key["id"].as_str(), Some(set_id));
                assert_eq!(key["version"].as_str(), Some(version));
                for id in reference["ids"].as_sequence().unwrap() {
                    assert!(
                        actual.insert(id.as_str().unwrap().to_owned()),
                        "duplicate clause {id:?}"
                    );
                }
            }
        }
        assert_eq!(actual, expected, "{name} maps every exact clause once");
    }
}

/// Runs the real dossier generator when a compatible private Dossier build is supplied.
/// The example repository is intentionally minimal so both applicable and missing rows are observable.
#[trace("FR-051-AC-5")]
#[test]
#[ignore = "requires compatible Dossier executable and installed module set"]
fn example_repository_generation_reports_applicability_and_evidence_gaps() {
    let dossier = std::env::var_os("DOSSIER").expect("set DOSSIER to Dossier executable");
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/corporate-governance");
    for name in [
        "sox-itgc-audit-period",
        "soc2-iso27001-audit-period",
        "dora-ict-change-management",
        "eu-cra-2024-2847",
        "nis2-2024-2690",
    ] {
        let out = Command::new(&dossier)
            .current_dir(&repo)
            .args([
                "generate",
                "--submission",
                name,
                "--version",
                "1.0",
                "--json",
            ])
            .output()
            .expect("run Dossier");
        assert!(
            out.status.success() || out.status.code() == Some(1),
            "Dossier failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let report: serde_json::Value = serde_json::from_slice(&out.stdout).expect("Dossier JSON");
        assert!(
            report["sections"]
                .as_array()
                .is_some_and(|rows| !rows.is_empty()),
            "{name}: sections absent"
        );
        assert!(
            report["gaps"]
                .as_array()
                .is_some_and(|gaps| !gaps.is_empty()),
            "{name}: missing client evidence should be visible"
        );
        assert!(
            report["sections"]
                .as_array()
                .unwrap()
                .iter()
                .any(|row| row["applicability"].as_str().is_some()),
            "{name}: applicability absent"
        );
    }
}
