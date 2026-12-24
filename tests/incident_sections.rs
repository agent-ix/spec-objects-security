//! The submission profiles show the recorded incidents (FR-066).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use ix_trace_rs::trace;
use saphyr::{LoadableYamlNode, Yaml};
use serde_json::Value;

const INCIDENTS: &str = "incidents";

/// The sections of the FR-066 table.
const SECTIONS: [(&str, &[&str]); 6] = [
    (
        "nis2-2024-2690",
        &[
            "incident-management",
            "implementing-technical-measures",
            "implementing-incident-significance",
        ],
    ),
    (
        "eu-cra-2024-2847",
        &[
            "vulnerability-reporting",
            "incident-reporting",
            "reporting-coordination",
        ],
    ),
    ("nerc-cip-software-2026", &["incident-reporting"]),
    (
        "nist-csf-2.0",
        &[
            "DE.AE", "RS.MA", "RS.AN", "RS.CO", "RS.MI", "RC.RP", "RC.CO",
        ],
    ),
    ("nist-sp800-82r3-ot", &["ir"]),
    ("dod-cmmc-level-2", &["incident-response"]),
];

/// Clauses that name an incident and are not about handling or reporting one.
const EXCEPTIONS: [(&str, &str); 2] = [
    // The aim of the whole programme, not the handling of an incident.
    ("nis2-2024-2690", "21.1"),
    // A term of the contract with a vendor.
    ("nerc-cip-software-2026", "CIP-013-2-R1.2.2"),
];

fn module() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("spec_objects_security")
}

fn profile(name: &str) -> Yaml<'static> {
    let path = module().join("submissions").join(format!("{name}.yaml"));
    let text = fs::read_to_string(&path).unwrap_or_else(|error| panic!("{name}: {error}"));
    Yaml::load_from_str(&text)
        .unwrap_or_else(|error| panic!("{name}: {error}"))
        .remove(0)
}

fn sections<'a>(profile: &'a Yaml<'static>) -> &'a [Yaml<'static>] {
    profile["sections"].as_sequence().expect("sections")
}

/// The strings of a list member, or none when the section has no such member.
fn strings<'a>(section: &'a Yaml<'static>, member: &'a str) -> Vec<&'a str> {
    section
        .as_mapping()
        .expect("section")
        .get(&Yaml::value_from_str(member))
        .and_then(Yaml::as_sequence)
        .into_iter()
        .flatten()
        .map(|item| item.as_str().expect("text"))
        .collect()
}

fn has(section: &Yaml<'static>, member: &str) -> bool {
    section
        .as_mapping()
        .expect("section")
        .contains_key(&Yaml::value_from_str(member))
}

#[trace("FR-066-AC-1")]
#[test]
fn the_incident_sections_select_the_incidents_document_and_keep_their_client_items() {
    for (name, ids) in SECTIONS {
        let profile = profile(name);
        for id in ids {
            let section = sections(&profile)
                .iter()
                .find(|section| section["id"].as_str() == Some(id))
                .unwrap_or_else(|| panic!("{name} has no section {id}"));
            let documents = strings(section, "documents");
            assert_eq!(
                documents.iter().filter(|kind| **kind == INCIDENTS).count(),
                1,
                "{name} {id}: {documents:?}"
            );
            assert!(has(section, "clientProvided"), "{name} {id}");
        }
    }
}

/// The ids of the clauses whose title names an incident, in the sets that a
/// submission profile of this module cites.
fn incident_clauses(file: &str) -> BTreeSet<String> {
    let path = module().join("clauses").join(file);
    let text = fs::read_to_string(&path).unwrap_or_else(|error| panic!("{file}: {error}"));
    let set: Value = serde_json::from_str(&text).expect("clause set");
    set["clauses"]
        .as_array()
        .expect("clauses")
        .iter()
        .filter(|clause| {
            clause["title"]
                .as_str()
                .expect("title")
                .to_lowercase()
                .contains("incident")
        })
        .map(|clause| clause["id"].as_str().expect("id").to_owned())
        .collect()
}

#[trace("FR-066-AC-2")]
#[test]
fn no_shipped_profile_has_an_incident_section_without_the_incidents_document() {
    let clauses: BTreeSet<String> = [
        "nis2-2024-2690.json",
        "eu-cra-2024-2847.json",
        "nerc-cip-software-2026.json",
        "dod-cmmc-level-2.json",
    ]
    .iter()
    .flat_map(|file| incident_clauses(file))
    .collect();
    assert!(clauses.contains("23.4(d)") && clauses.contains("CIP-008-6-R4"));
    let mut missing = Vec::new();
    let mut selected = 0;
    for entry in fs::read_dir(module().join("submissions")).expect("submissions") {
        let path = entry.expect("submission").path();
        if path.extension().is_none_or(|extension| extension != "yaml") {
            continue;
        }
        let name = path.file_stem().expect("name").to_str().expect("name");
        let profile = profile(name);
        for section in sections(&profile) {
            let id = section["id"].as_str().expect("section id");
            let title = section["title"].as_str().expect("section title");
            let cites = section
                .as_mapping()
                .expect("section")
                .get(&Yaml::value_from_str("clauses"))
                .and_then(Yaml::as_sequence)
                .into_iter()
                .flatten()
                .flat_map(|reference| strings(reference, "ids"))
                .any(|clause| clauses.contains(clause) && !EXCEPTIONS.contains(&(name, clause)));
            if !cites && !title.to_lowercase().contains("incident") {
                continue;
            }
            selected += 1;
            if !strings(section, "documents").contains(&INCIDENTS) {
                missing.push(format!("{name} {id}"));
            }
        }
    }
    assert!(selected >= SECTIONS.len());
    assert!(missing.is_empty(), "without incidents: {missing:?}");
}

/// The one section of each profile that names the exposure report.
const EXPOSURE_SECTIONS: [(&str, &str); 3] = [
    ("nis2-2024-2690", "incident-management"),
    ("eu-cra-2024-2847", "incident-reporting"),
    ("nerc-cip-software-2026", "incident-reporting"),
];

#[trace("FR-041-AC-5", "FR-043-AC-5", "FR-049-AC-8")]
#[test]
fn the_nis2_cra_and_nerc_profiles_name_the_exposure_report_once() {
    for (name, expected) in EXPOSURE_SECTIONS {
        let profile = profile(name);
        let named: Vec<&str> = sections(&profile)
            .iter()
            .flat_map(|section| {
                let id = section["id"].as_str().expect("section id");
                strings(section, "documents")
                    .into_iter()
                    .filter(|kind| *kind == "exposure-report")
                    .map(move |_| id)
            })
            .collect();
        assert_eq!(named, [expected], "{name}");
    }
}
