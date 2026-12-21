//! Contract and package checks for the CSF 2.0 submission profile.

mod support;

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use ix_trace_rs::trace;
use saphyr::{LoadableYamlNode, Yaml};
use serde_json::Value;
use support::{module_args, root, scratch};

const MODULE: &str = "spec_objects_security";
const PROFILE: &str = "submissions/nist-csf-2.0.yaml";
const NAME: &str = "nist-csf-2.0";
const SHIPPED_PROFILE: &str =
    include_str!("../spec_objects_security/submissions/nist-csf-2.0.yaml");
const SSDF_PROFILE: &str = "submissions/nist-ssdf-1.1.yaml";
const SSDF_NAME: &str = "nist-ssdf-1.1";
const SHIPPED_SSDF_PROFILE: &str =
    include_str!("../spec_objects_security/submissions/nist-ssdf-1.1.yaml");
const CISA_PROFILE: &str = "submissions/cisa-ssd-attestation-1.0.yaml";
const CISA_NAME: &str = "cisa-ssd-attestation-1.0";
const SHIPPED_CISA_PROFILE: &str =
    include_str!("../spec_objects_security/submissions/cisa-ssd-attestation-1.0.yaml");

fn check_clause_references(
    profile: &str,
    set: &Value,
    expected_key: [&str; 3],
) -> Result<(), String> {
    let expected_clauses: BTreeSet<_> = set["clauses"]
        .as_array()
        .expect("declared clauses")
        .iter()
        .map(|clause| clause["id"].as_str().expect("declared clause id"))
        .collect();
    let documents = Yaml::load_from_str(profile).map_err(|error| error.to_string())?;
    let [profile] = documents.as_slice() else {
        return Err("expected one submission profile".to_owned());
    };
    let sections = profile["sections"]
        .as_sequence()
        .ok_or("sections must be a list")?;
    let mut named = BTreeSet::new();
    for section in sections {
        let id = section["id"]
            .as_str()
            .ok_or("section id must be a string")?;
        let Some(clauses) = section
            .as_mapping()
            .and_then(|mapping| mapping.get(&Yaml::value_from_str("clauses")))
        else {
            continue;
        };
        for reference in clauses.as_sequence().ok_or("clauses must be a list")? {
            let key = &reference["set"];
            let actual = [
                key["authority"].as_str(),
                key["id"].as_str(),
                key["version"].as_str(),
            ];
            if actual != expected_key.map(Some) {
                return Err(format!(
                    "section {id} uses set {actual:?}, expected {expected_key:?}"
                ));
            }
            for clause in reference["ids"].as_sequence().ok_or("ids must be a list")? {
                let clause = clause.as_str().ok_or("clause id must be a string")?;
                if !named.insert(clause) {
                    return Err(format!("clause {clause} appears more than once"));
                }
            }
        }
    }
    if named != expected_clauses {
        return Err(format!(
            "missing clauses: {:?}; unknown clauses: {:?}",
            expected_clauses.difference(&named).collect::<Vec<_>>(),
            named.difference(&expected_clauses).collect::<Vec<_>>()
        ));
    }
    Ok(())
}

#[trace("FR-034-AC-1")]
#[test]
fn every_section_uses_the_exact_clause_set_key() {
    let set: Value = serde_json::from_str(include_str!(
        "../spec_objects_security/clauses/nist-csf-2.0.json"
    ))
    .expect("CSF clause set");
    assert_eq!(
        check_clause_references(SHIPPED_PROFILE, &set, ["nist", "csf", "2.0"]),
        Ok(())
    );

    let changed = SHIPPED_PROFILE.replacen(r#"version: "2.0""#, r#"version: "2.1""#, 1);
    let error = check_clause_references(&changed, &set, ["nist", "csf", "2.0"])
        .expect_err("unknown version must fail");
    assert!(error.contains("GV.OC") && error.contains("2.1"), "{error}");
}

#[trace("FR-036-AC-1")]
#[test]
fn every_ssdf_clause_is_named_once_under_its_set_key() {
    let profile = include_str!("../spec_objects_security/submissions/nist-ssdf-1.1.yaml");
    let set: Value = serde_json::from_str(include_str!(
        "../spec_objects_security/clauses/nist-ssdf-1.1.json"
    ))
    .expect("SSDF clause set");
    assert_eq!(
        check_clause_references(profile, &set, ["nist", "ssdf", "1.1"]),
        Ok(())
    );
}

#[trace("FR-038-AC-1")]
#[test]
fn every_cisa_attestation_item_is_named_once_under_its_set_key() {
    let set: Value = serde_json::from_str(include_str!(
        "../spec_objects_security/clauses/cisa-ssd-attestation-1.0.json"
    ))
    .expect("CISA attestation clause set");
    assert_eq!(
        check_clause_references(
            SHIPPED_CISA_PROFILE,
            &set,
            ["cisa", "ssd-attestation", "1.0"]
        ),
        Ok(())
    );
}

#[trace("FR-038-AC-4")]
#[test]
fn cisa_profile_requires_producer_provenance_and_completed_form_evidence() {
    let documents = Yaml::load_from_str(SHIPPED_CISA_PROFILE).expect("CISA profile YAML");
    let [profile] = documents.as_slice() else {
        panic!("expected one CISA profile");
    };
    let sections = profile["sections"].as_sequence().expect("sections");
    let provenance = sections
        .iter()
        .find(|section| section["id"].as_str() == Some("provenance"))
        .expect("provenance section");
    let provenance_items = provenance["clientProvided"]
        .as_sequence()
        .expect("producer-provided provenance evidence");
    assert!(provenance_items.iter().any(|item| {
        item["id"].as_str() == Some("component-provenance")
            && item["description"].as_str().is_some_and(|description| {
                description.contains("component provenance")
                    && description.contains("remains a gap")
            })
    }));
    let signature = sections
        .iter()
        .find(|section| section["id"].as_str() == Some("signature"))
        .expect("signature section");
    let signed_attestation = signature["clientProvided"]
        .as_sequence()
        .expect("completed producer form")
        .iter()
        .find(|item| item["id"].as_str() == Some("signed-attestation"))
        .expect("signed attestation item");
    let description = signed_attestation["description"]
        .as_str()
        .expect("attestation evidence description");
    assert!(description.contains("either signed by the producer"));
    assert!(description.contains("producer marking the form's third-party assessment option"));
    assert!(description.contains("FedRAMP-certified or agency-approved"));
    assert!(description.contains("The agency decides"));
}

#[trace("FR-036-AC-5")]
#[test]
fn ssdf_release_profile_lists_separate_sbom_and_provenance_evidence() {
    let documents = Yaml::load_from_str(SHIPPED_SSDF_PROFILE).expect("SSDF profile YAML");
    let [profile] = documents.as_slice() else {
        panic!("expected one SSDF profile");
    };
    let sections = profile["sections"].as_sequence().expect("sections");
    let release = sections
        .iter()
        .find(|section| section["id"].as_str() == Some("PS.2-PS.3"))
        .expect("release integrity section");
    let items = release["clientProvided"]
        .as_sequence()
        .expect("client-provided release evidence");
    let ids: BTreeSet<_> = items
        .iter()
        .map(|item| item["id"].as_str().expect("evidence id"))
        .collect();
    assert_eq!(
        ids,
        ["component-provenance", "release-sbom"]
            .into_iter()
            .collect()
    );
}

fn require_success(output: Output, action: &str) -> Output {
    assert!(
        output.status.success(),
        "{action}: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

fn quoin_validates_profile_and_rejects_unknown_block_list_kind(
    name: &str,
    profile_path: &str,
    shipped_profile: &str,
    work_name: &str,
    documents_flow: &str,
    documents_block: &str,
) {
    let quoin = std::env::var_os("QUOIN").expect("set QUOIN to an absolute executable path");
    let work = scratch(work_name);
    fs::create_dir(work.join("spec")).expect("Quoin scope has a spec directory");
    let mut modules = module_args();
    let run = |modules: &[String], out: &Path| {
        Command::new(&quoin)
            .args([
                "dossier",
                "generate",
                "--submission",
                name,
                "--version",
                "1.0",
                "--json",
            ])
            .args(modules)
            .arg("--scope")
            .arg(&work)
            .arg("--out")
            .arg(out)
            .output()
            .expect("run Quoin submission profile consumer")
    };
    let accepted = run(&modules, &work.join("accepted"));
    assert!(
        matches!(accepted.status.code(), Some(0 | 1)),
        "{}{}",
        String::from_utf8_lossy(&accepted.stdout),
        String::from_utf8_lossy(&accepted.stderr)
    );
    assert!(
        work.join("accepted/DOS-PKG.md").is_file(),
        "the shipped profile should produce its package index"
    );

    let changed = work.join("changed");
    require_success(
        Command::new("cp")
            .arg("-R")
            .arg(root().join(MODULE))
            .arg(&changed)
            .output()
            .expect("copy module"),
        "copy module for negative case",
    );
    let changed_yaml = shipped_profile.replacen(documents_flow, documents_block, 1);
    assert_ne!(
        changed_yaml, shipped_profile,
        "fixture must exercise a block list"
    );
    fs::write(changed.join(profile_path), changed_yaml).expect("write mutated submission profile");
    *modules.last_mut().expect("security module argument") = changed.display().to_string();
    let rejected = run(&modules, &work.join("rejected"));
    let error = String::from_utf8_lossy(&rejected.stderr);
    assert_eq!(rejected.status.code(), Some(2), "{error}");
    assert!(
        error.contains("no registered generator") && error.contains("unknown-dossier-kind"),
        "{error}"
    );
    assert!(!work.join("rejected/DOS-PKG.md").exists());
    fs::remove_dir_all(work).expect("remove profile scratch directory");
}

#[trace("FR-034-AC-3", "FR-036-AC-3", "FR-038-AC-3")]
#[test]
fn the_npm_archive_contains_the_shipped_profile() {
    let work = scratch("csf-npm");
    // npm's pack hooks stage files in the package root. Use an isolated copy
    // so another test never sees that transient module or a stamped version.
    let checkout = root();
    let pack_inputs = [
        MODULE,
        "scripts",
        "package.json",
        "README.md",
        "LICENSE",
        ".gitignore",
        ".npmignore",
    ];
    let mut copy = Command::new("cp");
    copy.arg("-R");
    for path in pack_inputs {
        let input = checkout.join(path);
        if input.exists() {
            copy.arg(input);
        }
    }
    require_success(
        copy.arg(&work).output().expect("copy pack inputs"),
        "copy pack inputs",
    );
    let output = require_success(
        Command::new("npm")
            .args(["pack", "--json"])
            .env_remove("GITHUB_REF_NAME")
            .current_dir(&work)
            .output()
            .expect("run npm pack"),
        "npm pack",
    );
    let manifest: Value = serde_json::from_slice(&output.stdout).expect("npm pack JSON");
    let archive = work.join(manifest[0]["filename"].as_str().expect("npm archive name"));
    let entry = require_success(
        Command::new("tar")
            .arg("-xOf")
            .arg(&archive)
            .arg(format!("package/{PROFILE}"))
            .output()
            .expect("read npm archive"),
        "tar: shipped CSF profile",
    );
    assert_eq!(entry.stdout, SHIPPED_PROFILE.as_bytes());
    let entry = require_success(
        Command::new("tar")
            .arg("-xOf")
            .arg(&archive)
            .arg(format!("package/{SSDF_PROFILE}"))
            .output()
            .expect("read npm archive"),
        "tar: shipped SSDF profile",
    );
    assert_eq!(entry.stdout, SHIPPED_SSDF_PROFILE.as_bytes());
    let entry = require_success(
        Command::new("tar")
            .arg("-xOf")
            .arg(&archive)
            .arg(format!("package/{CISA_PROFILE}"))
            .output()
            .expect("read npm archive"),
        "tar: shipped CISA profile",
    );
    assert_eq!(entry.stdout, SHIPPED_CISA_PROFILE.as_bytes());
    fs::remove_dir_all(work).expect("remove pack scratch directory");
}

/// Run against Quoin with the security-controls and approval-trail registry entries.
/// See tests/data/ssdf-submission-acceptance.md.
#[trace("FR-036-AC-2")]
#[test]
#[ignore = "consumer acceptance requires Quoin FR-249 and FR-250; see tests/data/ssdf-submission-acceptance.md"]
fn quoin_validates_the_actual_ssdf_profile_and_rejects_unknown_block_list_kinds() {
    quoin_validates_profile_and_rejects_unknown_block_list_kind(
        SSDF_NAME,
        SSDF_PROFILE,
        SHIPPED_SSDF_PROFILE,
        "ssdf-registry",
        "documents: [verification-report, trace-matrix]",
        "documents:\n      - verification-report\n      - trace-matrix\n      - unknown-dossier-kind",
    );
}

/// Run against Quoin with the security-controls, approval-trail and incidents generators.
#[trace("FR-038-AC-2")]
#[test]
#[ignore = "consumer acceptance requires Quoin FR-249, FR-250 and FR-251"]
fn quoin_validates_the_actual_cisa_profile_and_rejects_unknown_block_list_kinds() {
    quoin_validates_profile_and_rejects_unknown_block_list_kind(
        CISA_NAME,
        CISA_PROFILE,
        SHIPPED_CISA_PROFILE,
        "cisa-registry",
        "documents: [security-controls, incidents]",
        "documents:\n      - security-controls\n      - incidents\n      - unknown-dossier-kind",
    );
}

/// Run against Quoin with the security-controls registry entry.
/// See tests/data/csf-submission-acceptance.md.
#[trace("FR-034-AC-2")]
#[test]
#[ignore = "consumer acceptance requires a Quoin binary with FR-249; set QUOIN"]
fn quoin_validates_the_actual_profile_and_rejects_unknown_document_kinds() {
    quoin_validates_profile_and_rejects_unknown_block_list_kind(
        NAME,
        PROFILE,
        SHIPPED_PROFILE,
        "csf-registry",
        "documents: [verification-report]",
        "documents:\n      - verification-report\n      - unknown-dossier-kind",
    );
}
