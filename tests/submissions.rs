//! Contract and package checks for the CSF 2.0 submission profile.

mod support;

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use ix_trace_rs::trace;
use saphyr::{LoadableYamlNode, Yaml};
use serde_json::Value;
use support::consumer::package_consumer;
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
const OT_SOURCE_PROFILE: &str = "profiles/nist-sp800-82r3-ot.yaml";
const OT_SUBMISSION_PROFILE: &str = "submissions/nist-sp800-82r3-ot.yaml";
const OT_NAME: &str = "nist-sp800-82r3-ot";
const SHIPPED_OT_SOURCE_PROFILE: &str =
    include_str!("../spec_objects_security/profiles/nist-sp800-82r3-ot.yaml");
const SHIPPED_OT_SUBMISSION_PROFILE: &str =
    include_str!("../spec_objects_security/submissions/nist-sp800-82r3-ot.yaml");

// Document kinds of the dossier used by the OT submission profile.
const REGISTERED_DOSSIER_DOCUMENT_KINDS: &[&str] = &[
    "anomalies",
    "incidents",
    "release-record",
    "security-controls",
    "soup",
    "srs",
    "threat-model",
    "verification-report",
    "vulnerability-management-plan",
];

fn check_ot_evidence_routes(profile: &str) -> Result<(), String> {
    let documents = Yaml::load_from_str(profile).map_err(|error| error.to_string())?;
    let [profile] = documents.as_slice() else {
        return Err("expected one OT submission profile".to_owned());
    };
    let sections = profile["sections"]
        .as_sequence()
        .ok_or("sections must be a list")?;
    for section in sections {
        let id = section["id"]
            .as_str()
            .ok_or("section id must be a string")?;
        let family = id.split('-').next().ok_or("section id has no family")?;
        let software = ["sa", "cm", "si", "sr"].contains(&family);
        let mapping = section.as_mapping().ok_or("section must be a mapping")?;
        let has_documents = mapping.contains_key(&Yaml::value_from_str("documents"));
        let has_client = mapping.contains_key(&Yaml::value_from_str("clientProvided"));
        // Incident records are repository evidence; the rest of IR is the client's.
        let incident = family == "ir";
        if has_documents != (software || incident) || has_client == software {
            return Err(format!(
                "section {id} has evidence fields in the wrong direction"
            ));
        }
        let asset_fields = mapping.get(&Yaml::value_from_str("requiredAssetFields"));
        if family == "cm" {
            if !asset_fields
                .and_then(Yaml::as_sequence)
                .is_some_and(|fields| fields.as_slice() == [Yaml::value_from_str("asset_kind")])
            {
                return Err("configuration management must require asset kinds".to_owned());
            }
        } else if asset_fields.is_some() {
            return Err(format!("section {id} is outside the asset inventory scope"));
        }
        if incident
            && section["documents"].as_sequence().map(Vec::as_slice)
                != Some([Yaml::value_from_str("incidents")].as_slice())
        {
            return Err("incident response must name the incidents document".to_owned());
        }
        if software {
            let docs = section["documents"]
                .as_sequence()
                .ok_or_else(|| format!("section {id} documents must be a list"))?;
            if docs.is_empty() {
                return Err(format!("section {id} has no document kinds"));
            }
            let mut kinds = BTreeSet::new();
            for document in docs {
                let kind = document
                    .as_str()
                    .ok_or_else(|| format!("section {id} has a non-string document kind"))?;
                if !kinds.insert(kind) {
                    return Err(format!("section {id} repeats document kind {kind}"));
                }
                if !REGISTERED_DOSSIER_DOCUMENT_KINDS.contains(&kind) {
                    return Err(format!("section {id} names unregistered kind {kind}"));
                }
            }
            let expected: BTreeSet<_> = match family {
                "cm" => ["release-record", "security-controls", "soup"]
                    .into_iter()
                    .collect(),
                "sa" => [
                    "release-record",
                    "security-controls",
                    "srs",
                    "threat-model",
                    "verification-report",
                ]
                .into_iter()
                .collect(),
                "si" => [
                    "anomalies",
                    "verification-report",
                    "vulnerability-management-plan",
                ]
                .into_iter()
                .collect(),
                "sr" => ["release-record", "soup"].into_iter().collect(),
                _ => return Err(format!("unknown software evidence family {family}")),
            };
            if kinds != expected {
                return Err(format!(
                    "section {id} kinds {kinds:?} differ from {expected:?}"
                ));
            }
        } else {
            let items = section["clientProvided"]
                .as_sequence()
                .ok_or_else(|| format!("section {id} clientProvided must be a list"))?;
            if items.is_empty()
                || items.iter().any(|item| {
                    !item["id"]
                        .as_str()
                        .is_some_and(|value| !value.trim().is_empty())
                        || !item["description"]
                            .as_str()
                            .is_some_and(|value| !value.trim().is_empty())
                })
            {
                return Err(format!("section {id} has empty clientProvided evidence"));
            }
        }
    }
    Ok(())
}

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

#[trace("FR-042-AC-1", "FR-042-AC-2", "FR-042-AC-3")]
#[test]
fn ot_overlay_profiles_reference_table_22_base_ids_by_family() {
    let source_documents =
        Yaml::load_from_str(SHIPPED_OT_SOURCE_PROFILE).expect("OT source profile YAML");
    let [source] = source_documents.as_slice() else {
        panic!("expected one OT source profile");
    };
    assert_eq!(source["name"].as_str(), Some(OT_NAME));
    assert_eq!(
        source["schemaVersion"].as_str(),
        Some("source-profile-ot-v1")
    );
    assert!(
        source
            .as_mapping()
            .is_some_and(|mapping| !mapping.contains_key(&Yaml::value_from_str("context"))),
        "baseline is caller supplied"
    );
    let source_sets = source["clauseSets"].as_sequence().expect("clause sets");
    assert_eq!(source_sets.len(), 1);
    assert_eq!(
        source_sets[0],
        Yaml::load_from_str("authority: nist\nid: sp800-53\nversion: '5.2.0'\n")
            .expect("single YAML mapping")
            .into_iter()
            .next()
            .expect("set key")
    );

    let set: Value = serde_json::from_str(include_str!(
        "../spec_objects_security/clauses/nist-sp800-53-5.2.0.json"
    ))
    .expect("SP 800-53 set");
    let declared: std::collections::BTreeMap<_, _> = set["clauses"]
        .as_array()
        .expect("set clauses")
        .iter()
        .map(|clause| {
            (
                clause["id"].as_str().expect("clause id"),
                clause["subjects"][0].as_str().expect("family subject"),
            )
        })
        .collect();

    let expected: std::collections::BTreeMap<_, BTreeSet<_>> = [
        (
            "ac",
            [
                "AC-1", "AC-2", "AC-3", "AC-4", "AC-5", "AC-6", "AC-7", "AC-8", "AC-10", "AC-11",
                "AC-12", "AC-14", "AC-17", "AC-18", "AC-19", "AC-20", "AC-21", "AC-22",
            ]
            .into_iter()
            .collect(),
        ),
        ("at", ["AT-1", "AT-2", "AT-3", "AT-4"].into_iter().collect()),
        (
            "au",
            [
                "AU-1", "AU-2", "AU-3", "AU-4", "AU-5", "AU-6", "AU-7", "AU-8", "AU-9", "AU-10",
                "AU-11", "AU-12",
            ]
            .into_iter()
            .collect(),
        ),
        (
            "ca",
            [
                "CA-1", "CA-2", "CA-3", "CA-5", "CA-6", "CA-7", "CA-8", "CA-9",
            ]
            .into_iter()
            .collect(),
        ),
        (
            "cm",
            [
                "CM-1", "CM-2", "CM-3", "CM-4", "CM-5", "CM-6", "CM-7", "CM-8", "CM-9", "CM-10",
                "CM-11", "CM-12",
            ]
            .into_iter()
            .collect(),
        ),
        (
            "cp",
            [
                "CP-1", "CP-2", "CP-3", "CP-4", "CP-6", "CP-7", "CP-8", "CP-9", "CP-10", "CP-12",
            ]
            .into_iter()
            .collect(),
        ),
        (
            "ia",
            [
                "IA-1", "IA-2", "IA-3", "IA-4", "IA-5", "IA-6", "IA-7", "IA-8", "IA-11", "IA-12",
            ]
            .into_iter()
            .collect(),
        ),
        (
            "ir",
            [
                "IR-1", "IR-2", "IR-3", "IR-4", "IR-5", "IR-6", "IR-7", "IR-8",
            ]
            .into_iter()
            .collect(),
        ),
        (
            "ma",
            ["MA-1", "MA-2", "MA-3", "MA-4", "MA-5", "MA-6", "MA-7"]
                .into_iter()
                .collect(),
        ),
        (
            "mp",
            ["MP-1", "MP-2", "MP-3", "MP-4", "MP-5", "MP-6", "MP-7"]
                .into_iter()
                .collect(),
        ),
        (
            "pe",
            [
                "PE-1", "PE-2", "PE-3", "PE-4", "PE-5", "PE-6", "PE-8", "PE-9", "PE-10", "PE-11",
                "PE-12", "PE-13", "PE-14", "PE-15", "PE-16", "PE-17", "PE-18", "PE-22",
            ]
            .into_iter()
            .collect(),
        ),
        (
            "pl",
            ["PL-1", "PL-2", "PL-4", "PL-8", "PL-10", "PL-11"]
                .into_iter()
                .collect(),
        ),
        (
            "pm",
            [
                "PM-1", "PM-2", "PM-3", "PM-4", "PM-5", "PM-6", "PM-7", "PM-8", "PM-9", "PM-10",
                "PM-11", "PM-12", "PM-13", "PM-14", "PM-15", "PM-16", "PM-17", "PM-18", "PM-19",
                "PM-20", "PM-21", "PM-22", "PM-23", "PM-24", "PM-25", "PM-26", "PM-27", "PM-28",
                "PM-29", "PM-30", "PM-31", "PM-32",
            ]
            .into_iter()
            .collect(),
        ),
        (
            "ps",
            [
                "PS-1", "PS-2", "PS-3", "PS-4", "PS-5", "PS-6", "PS-7", "PS-8", "PS-9",
            ]
            .into_iter()
            .collect(),
        ),
        (
            "ra",
            ["RA-1", "RA-2", "RA-3", "RA-5", "RA-7", "RA-9"]
                .into_iter()
                .collect(),
        ),
        (
            "sa",
            [
                "SA-1", "SA-2", "SA-3", "SA-4", "SA-5", "SA-8", "SA-9", "SA-10", "SA-11", "SA-15",
                "SA-16", "SA-17", "SA-21", "SA-22",
            ]
            .into_iter()
            .collect(),
        ),
        (
            "sc",
            [
                "SC-1", "SC-2", "SC-3", "SC-4", "SC-5", "SC-7", "SC-8", "SC-10", "SC-12", "SC-13",
                "SC-15", "SC-17", "SC-18", "SC-20", "SC-21", "SC-22", "SC-23", "SC-24", "SC-28",
                "SC-39", "SC-41", "SC-45", "SC-47",
            ]
            .into_iter()
            .collect(),
        ),
        (
            "si",
            [
                "SI-1", "SI-2", "SI-3", "SI-4", "SI-5", "SI-6", "SI-7", "SI-8", "SI-10", "SI-11",
                "SI-12", "SI-13", "SI-16", "SI-17",
            ]
            .into_iter()
            .collect(),
        ),
        (
            "sr",
            [
                "SR-1", "SR-2", "SR-3", "SR-5", "SR-6", "SR-8", "SR-9", "SR-10", "SR-11", "SR-12",
            ]
            .into_iter()
            .collect(),
        ),
    ]
    .into_iter()
    .collect();

    let documents =
        Yaml::load_from_str(SHIPPED_OT_SUBMISSION_PROFILE).expect("OT submission profile YAML");
    let [profile] = documents.as_slice() else {
        panic!("expected one OT submission profile");
    };
    assert_eq!(profile["name"].as_str(), Some(OT_NAME));
    assert_eq!(
        check_ot_evidence_routes(SHIPPED_OT_SUBMISSION_PROFILE),
        Ok(())
    );
    let sections = profile["sections"].as_sequence().expect("sections");
    let mut actual: std::collections::BTreeMap<&str, BTreeSet<&str>> =
        std::collections::BTreeMap::new();
    let mut named = BTreeSet::new();
    for section in sections {
        let id = section["id"].as_str().expect("section id");
        let Some(clauses) = section
            .as_mapping()
            .and_then(|mapping| mapping.get(&Yaml::value_from_str("clauses")))
        else {
            panic!("section {id} lacks clause references");
        };
        let family = id.split('-').next().expect("family section id");
        let refs = clauses.as_sequence().expect("clause references");
        assert_eq!(refs.len(), 1, "{id}");
        let reference = &refs[0];
        assert_eq!(reference["set"]["authority"].as_str(), Some("nist"), "{id}");
        assert_eq!(reference["set"]["id"].as_str(), Some("sp800-53"), "{id}");
        assert_eq!(reference["set"]["version"].as_str(), Some("5.2.0"), "{id}");
        let ids = reference["ids"].as_sequence().expect("clause ids");
        let family_ids = actual.entry(family).or_default();
        for clause in ids {
            let clause = clause.as_str().expect("clause id");
            assert!(named.insert(clause), "duplicate overlay id {clause}");
            assert_eq!(declared.get(clause), Some(&family), "{clause} in {id}");
            family_ids.insert(clause);
        }
        let has_software_docs = ["sa", "cm", "si", "sr"].contains(&family);
        let mapping = section.as_mapping().expect("section mapping");
        assert_eq!(
            mapping.contains_key(&Yaml::value_from_str("documents")),
            has_software_docs || family == "ir",
            "{id}"
        );
        assert_eq!(
            mapping.contains_key(&Yaml::value_from_str("clientProvided")),
            !has_software_docs,
            "{id}"
        );
    }
    assert_eq!(actual, expected);
}

#[trace("FR-042-AC-3")]
#[test]
fn ot_evidence_routes_reject_wrong_direction_and_duplicate_document_kinds() {
    let missing_inventory_kind =
        SHIPPED_OT_SUBMISSION_PROFILE.replace("    requiredAssetFields: [asset_kind]\n", "");
    assert!(
        check_ot_evidence_routes(&missing_inventory_kind)
            .expect_err("the CM inventory must require asset kinds")
            .contains("configuration management must require asset kinds")
    );
    let wrong_direction = SHIPPED_OT_SUBMISSION_PROFILE.replacen(
        "documents: [security-controls, soup, release-record]",
        "documents: [security-controls, soup, release-record]\n    clientProvided:\n      - id: wrong-direction\n        description: unexpected client item",
        1,
    );
    assert!(
        check_ot_evidence_routes(&wrong_direction)
            .unwrap_err()
            .contains("wrong direction")
    );

    let missing_direction = SHIPPED_OT_SUBMISSION_PROFILE.replacen(
        "    clientProvided:\n      - id: control-implementation",
        "    documents: [soup]\n    clientProvided:\n      - id: control-implementation",
        1,
    );
    assert!(
        check_ot_evidence_routes(&missing_direction)
            .unwrap_err()
            .contains("wrong direction")
    );

    let duplicate_kind = SHIPPED_OT_SUBMISSION_PROFILE.replacen(
        "documents: [security-controls, soup, release-record]",
        "documents: [security-controls, soup, release-record, soup]",
        1,
    );
    assert!(
        check_ot_evidence_routes(&duplicate_kind)
            .unwrap_err()
            .contains("repeats document kind soup")
    );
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

/// Commits an approval record with `id` in `repository` and returns its digest
/// as a trail states it.
fn commit_record(repository: &Path, id: &str) -> String {
    let record = repository.join("spec").join(format!("{id}.md"));
    fs::write(
        &record,
        format!("---\nid: {id}\ntitle: Release record\ntype: Record\n---\n# Release record\n"),
    )
    .expect("write the approval record");
    let git = |arguments: &[&str]| {
        let output = require_success(
            Command::new("git")
                .current_dir(repository)
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .args(["-c", "user.name=Example"])
                .args(["-c", "user.email=example@example.invalid"])
                .args(arguments)
                .output()
                .expect("run git"),
            "git for the approval record",
        );
        String::from_utf8(output.stdout).expect("git output")
    };
    git(&["init", "--quiet"]);
    git(&["add", "spec"]);
    git(&["commit", "--quiet", "--message", "Add the approval record"]);
    let blob = git(&["rev-parse", &format!("HEAD:spec/{id}.md")]);
    format!("git-blob:{}", blob.trim())
}

#[expect(clippy::too_many_arguments, reason = "one row of a case table")]
fn consumer_accepts_profile_and_rejects_unknown_block_list_kind(
    name: &str,
    profile_path: &str,
    shipped_profile: &str,
    work_name: &str,
    documents_flow: &str,
    documents_block: &str,
    expected_client_items: &[(&str, &str)],
    expected_approval_scope: Option<(&str, &str)>,
) {
    let consumer = package_consumer();
    let work = scratch(work_name);
    fs::create_dir(work.join("spec")).expect("the scope has a spec directory");
    let mut modules = module_args();
    let run = |modules: &[String], out: &Path, submission: &str, trail: Option<&Path>| {
        let mut command = Command::new(&consumer);
        command
            .args([
                "generate",
                "--submission",
                submission,
                "--version",
                "1.0",
                "--json",
            ])
            .args(modules)
            .arg("--scope")
            .arg(&work)
            .arg("--out")
            .arg(out);
        if let Some(trail) = trail {
            command.arg("--approval-trail").arg(trail);
        }
        command.output().expect("run the package consumer")
    };
    let accepted = run(&modules, &work.join("accepted"), name, None);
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
    let report: Value =
        serde_json::from_slice(&accepted.stdout).expect("submission generation report JSON");
    let documents = report["documents"].as_array().expect("generated documents");
    let package = documents
        .iter()
        .find(|document| document["id"] == "DOS-PKG")
        .expect("submission package report");
    let gaps = package["gaps"].as_array().expect("package gaps");
    for (section, item) in expected_client_items {
        let matching: Vec<_> = gaps
            .iter()
            .filter(|gap| {
                gap["gap_kind"] == "client_item_unconfirmed"
                    && gap["subject"] == *section
                    && gap["detail"]
                        .as_str()
                        .and_then(|detail| detail.split_once(' '))
                        .is_some_and(|(actual_item, _)| actual_item == *item)
            })
            .collect();
        assert_eq!(
            matching.len(),
            1,
            "expected one exact unconfirmed {section}/{item} gap: {report}"
        );
    }
    if let Some((section, record)) = expected_approval_scope {
        let approval = documents
            .iter()
            .find(|document| document["id"] == "DOS-APPR")
            .expect("approval trail report");
        assert!(
            approval["gaps"].as_array().is_some_and(|gaps| {
                gaps.iter().any(|gap| {
                    gap["gap_kind"] == "approval_trail_missing" && gap["subject"] == record
                })
            }),
            "DOS-APPR must preserve the declared missing trail, not invent evidence: {report}"
        );
        assert!(
            gaps.iter().any(|gap| {
                gap["gap_kind"] == "section_document_incomplete"
                    && gap["subject"] == section
                    && gap["detail"] == "DOS-APPR carries 1 gap(s)"
            }),
            "DOS-PKG must project the incomplete approval trail: {report}"
        );

        // Repository profiles may use any explicit approval record ID. The
        // consumer must preserve an override instead of assuming CAR-1.
        let override_module = work.join("record-override");
        require_success(
            Command::new("cp")
                .arg("-R")
                .arg(root().join(MODULE))
                .arg(&override_module)
                .output()
                .expect("copy module for approval record override"),
            "copy module for approval record override",
        );
        let profile = override_module.join(profile_path);
        let original = fs::read_to_string(&profile).expect("read copied submission profile");
        let custom_name = format!("{name}-repo-specific");
        let renamed =
            original.replacen(&format!("name: {name}"), &format!("name: {custom_name}"), 1);
        let overridden = renamed.replacen(
            &format!("approvalRecords: [{record}]"),
            "approvalRecords: [REG-CHANGE-42]",
            1,
        );
        assert_ne!(
            overridden, original,
            "profile declares expected record {record}"
        );
        let custom_profile = override_module.join(format!("submissions/{custom_name}.yaml"));
        fs::write(&custom_profile, overridden).expect("write repository-specific profile");
        fs::remove_file(profile).expect("remove copied profile with shared submission name");
        *modules.last_mut().expect("security module argument") =
            override_module.display().to_string();
        let trail = work.join("record-override.json");
        let digest = commit_record(&work, "REG-CHANGE-42");
        fs::write(
            &trail,
            serde_json::json!({
                "protocol": "engineering-assurance.approval-trail-result/v1",
                "ea_version": "0.14.0",
                "generated_at": "2026-12-21T00:00:00Z",
                "record_id": "REG-CHANGE-42",
                "record_digest": digest,
                "trust": {"allowed_signers_sha256": "sha256:def"},
                "ordering": "claimed_at_ascending",
                "entries": [{
                    "ea_version": "0.14.0",
                    "generated_at": "2026-12-21T00:00:00Z",
                    "tag": "approve/REG-CHANGE-42",
                    "object": "abc123",
                    "claimed_at": "2026-12-01T00:00:00Z",
                    "status": "approved",
                    "approver": "alice@example.test",
                    "meaning": ["reviewed"],
                    "signature_kind": "ssh",
                    "signature": {"status": "signed_valid", "signer": {
                        "source": "allowed_signers",
                        "mapping": "mapped",
                        "principal": "alice@example.test"
                    }},
                    "tag_receipt": "verified"
                }],
                "unreadable": [],
                "complete": true
            })
            .to_string(),
        )
        .expect("write synthetic matching approval trail test fixture");
        let alternate = run(
            &modules,
            &work.join("alternate-record"),
            &custom_name,
            Some(&trail),
        );
        assert!(
            matches!(alternate.status.code(), Some(0 | 1)),
            "{}{}",
            String::from_utf8_lossy(&alternate.stdout),
            String::from_utf8_lossy(&alternate.stderr)
        );
        let alternate_report: Value = serde_json::from_slice(&alternate.stdout)
            .expect("alternate approval record generation report JSON");
        let alternate_documents = alternate_report["documents"]
            .as_array()
            .expect("alternate generated documents");
        let alternate_approval = alternate_documents
            .iter()
            .find(|document| document["id"] == "DOS-APPR")
            .expect("alternate approval trail report");
        assert!(
            alternate_approval["status"] == "complete"
                && alternate_approval["gaps"]
                    .as_array()
                    .is_some_and(Vec::is_empty),
            "a supplied matching trail must satisfy the repository-specific expected record: {alternate_report}"
        );
        let alternate_package = alternate_documents
            .iter()
            .find(|document| document["id"] == "DOS-PKG")
            .expect("alternate package report");
        assert!(
            alternate_package["gaps"].as_array().is_some_and(|gaps| {
                !gaps.iter().any(|gap| {
                    gap["gap_kind"] == "section_document_incomplete"
                        && gap["subject"] == section
                        && gap["detail"] == "DOS-APPR carries 1 gap(s)"
                })
            }),
            "DOS-PKG must show no missing approval document for the supplied trail: {alternate_report}"
        );
    }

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
    let rejected = run(&modules, &work.join("rejected"), name, None);
    let error = String::from_utf8_lossy(&rejected.stderr);
    assert_eq!(rejected.status.code(), Some(2), "{error}");
    assert!(
        error.contains("no registered generator") && error.contains("unknown-dossier-kind"),
        "{error}"
    );
    assert!(!work.join("rejected/DOS-PKG.md").exists());
    fs::remove_dir_all(work).expect("remove profile scratch directory");
}

#[trace("FR-034-AC-3", "FR-036-AC-3", "FR-038-AC-3", "FR-042-AC-4")]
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
    let entry = require_success(
        Command::new("tar")
            .arg("-xOf")
            .arg(&archive)
            .arg(format!("package/{OT_SOURCE_PROFILE}"))
            .output()
            .expect("read npm archive"),
        "tar: shipped OT source profile",
    );
    assert_eq!(entry.stdout, SHIPPED_OT_SOURCE_PROFILE.as_bytes());
    let entry = require_success(
        Command::new("tar")
            .arg("-xOf")
            .arg(&archive)
            .arg(format!("package/{OT_SUBMISSION_PROFILE}"))
            .output()
            .expect("read npm archive"),
        "tar: shipped OT submission profile",
    );
    assert_eq!(entry.stdout, SHIPPED_OT_SUBMISSION_PROFILE.as_bytes());
    fs::remove_dir_all(work).expect("remove pack scratch directory");
}

#[trace("FR-036-AC-2")]
#[trace("FR-036-AC-6")]
#[test]
#[ignore = "needs PACKAGE_CONSUMER; run `make consumer-acceptance`"]
fn consumer_accepts_the_ssdf_profile_and_rejects_unknown_block_list_kinds() {
    consumer_accepts_profile_and_rejects_unknown_block_list_kind(
        SSDF_NAME,
        SSDF_PROFILE,
        SHIPPED_SSDF_PROFILE,
        "ssdf-registry",
        "documents: [verification-report, trace-matrix]",
        "documents:\n      - verification-report\n      - trace-matrix\n      - unknown-dossier-kind",
        &[
            ("PS.2-PS.3", "release-sbom"),
            ("PS.2-PS.3", "component-provenance"),
        ],
        Some(("PW.2", "CAR-1")),
    );
}

#[trace("FR-038-AC-2")]
#[test]
#[ignore = "needs PACKAGE_CONSUMER; run `make consumer-acceptance`"]
fn consumer_accepts_the_cisa_profile_and_rejects_unknown_block_list_kinds() {
    consumer_accepts_profile_and_rejects_unknown_block_list_kind(
        CISA_NAME,
        CISA_PROFILE,
        SHIPPED_CISA_PROFILE,
        "cisa-registry",
        "documents: [security-controls, incidents]",
        "documents:\n      - security-controls\n      - incidents\n      - unknown-dossier-kind",
        &[
            ("provenance", "component-provenance"),
            ("signature", "signed-attestation"),
        ],
        Some(("provenance", "CAR-1")),
    );
}

#[trace("FR-034-AC-2")]
#[test]
#[ignore = "needs PACKAGE_CONSUMER; run `make consumer-acceptance`"]
fn consumer_accepts_the_csf_profile_and_rejects_unknown_document_kinds() {
    consumer_accepts_profile_and_rejects_unknown_block_list_kind(
        NAME,
        PROFILE,
        SHIPPED_PROFILE,
        "csf-registry",
        "documents: [verification-report]",
        "documents:\n      - verification-report\n      - unknown-dossier-kind",
        &[],
        None,
    );
}
