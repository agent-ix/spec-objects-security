//! CIP-009-6 recovery clauses, applicability, timing and evidence contract.

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::Command;

use ix_trace_rs::trace;
use saphyr::{LoadableYamlNode, Yaml};
use serde_json::Value;
use support::consumer::{Workspace, client_gaps, document, index_row};
use support::{module_args_excluding, quire, root, scratch};

const MODULE: &str = "spec_objects_security";
const FILE: &str = "nerc-cip-recovery-6.json";
const PROFILE: &str = "nerc-cip-recovery-6";
const SET: [&str; 3] = ["nerc", "cip-009-recovery", "6"];

const CLAUSES: [&str; 13] = [
    "CIP-009-6-R1.1",
    "CIP-009-6-R1.2",
    "CIP-009-6-R1.3",
    "CIP-009-6-R1.4",
    "CIP-009-6-R1.5",
    "CIP-009-6-R2.1",
    "CIP-009-6-R2.2",
    "CIP-009-6-R2.3",
    "CIP-009-6-R3.1.1",
    "CIP-009-6-R3.1.2",
    "CIP-009-6-R3.1.3",
    "CIP-009-6-R3.2.1",
    "CIP-009-6-R3.2.2",
];

fn set() -> Value {
    serde_json::from_str(include_str!(
        "../spec_objects_security/clauses/nerc-cip-recovery-6.json"
    ))
    .expect("CIP-009-6 clause set JSON")
}

fn timing_contract() -> Value {
    serde_json::from_str(include_str!(
        "../spec_objects_security/data/nerc-cip-recovery-6-timing.json"
    ))
    .expect("CIP-009-6 timing contract JSON")
}

fn module(name: &str, include_scope: bool) -> std::path::PathBuf {
    let directory = scratch(name);
    fs::create_dir_all(directory.join("clauses")).expect("clauses directory");
    let mut set = set();
    if !include_scope {
        set.as_object_mut()
            .expect("clause set object")
            .remove("scope");
    }
    fs::write(
        directory.join("clauses").join(FILE),
        serde_json::to_vec_pretty(&set).expect("serialize clause set"),
    )
    .expect("write clause set");
    fs::write(
        directory.join("manifest.yaml"),
        format!(
            "manifest_version: 1.0.0\nname: staged-clause-sets\nversion: 0.0.1\nclause_sets:\n- clauses/{FILE}\n"
        ),
    )
    .expect("manifest");
    directory
}

fn evaluate(module: &Path, context: &[(&str, &str)]) -> Value {
    let mut command = Command::new(quire());
    command
        .args(["clauses", "evaluate", "--json", "--module"])
        .arg(module)
        .args(["--authority", SET[0], "--set", SET[1], "--version", SET[2]]);
    for (dimension, value) in context {
        command.arg("--context").arg(format!("{dimension}={value}"));
    }
    let output = command.output().expect("run Quire; run `make modules`");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("clause evaluation JSON")
}

fn outcomes(report: &Value) -> BTreeMap<String, (String, Vec<String>)> {
    report["clauses"]
        .as_array()
        .expect("clauses")
        .iter()
        .map(|clause| {
            (
                clause["clauseId"].as_str().expect("clause id").to_owned(),
                (
                    clause["outcome"].as_str().expect("outcome").to_owned(),
                    clause["expectedOutputs"]
                        .as_array()
                        .expect("expected outputs")
                        .iter()
                        .map(|value| value.as_str().expect("output id").to_owned())
                        .collect(),
                ),
            )
        })
        .collect()
}

#[trace("FR-065-AC-5")]
#[test]
fn impact_applicability_is_exact_and_scope_does_not_change_it() {
    let with_scope = module("nerc-cip-recovery-scoped", true);
    let without_scope = module("nerc-cip-recovery-unscoped", false);
    for context in [
        vec![
            ("responsible-entity", "utility"),
            ("impact-rating", "high"),
            ("control-center", "no"),
        ],
        vec![
            ("responsible-entity", "utility"),
            ("impact-rating", "medium"),
            ("control-center", "yes"),
        ],
        vec![
            ("responsible-entity", "utility"),
            ("impact-rating", "medium"),
            ("control-center", "no"),
        ],
        vec![
            ("responsible-entity", "utility"),
            ("impact-rating", "low"),
            ("control-center", "no"),
        ],
        vec![
            ("responsible-entity", "utility"),
            ("impact-rating", "none"),
            ("control-center", "no"),
        ],
        vec![
            ("responsible-entity", "supplier"),
            ("impact-rating", "high"),
            ("control-center", "no"),
        ],
    ] {
        let scoped = evaluate(&with_scope, &context);
        let unscoped = evaluate(&without_scope, &context);
        assert_eq!(scoped["clauses"], unscoped["clauses"], "{context:?}");
        let actual = outcomes(&scoped);
        assert_eq!(actual.len(), CLAUSES.len(), "{context:?}");
        let rating = context
            .iter()
            .find(|(dimension, _)| *dimension == "impact-rating")
            .map(|(_, value)| *value)
            .expect("impact rating");
        let entity = context
            .iter()
            .find(|(dimension, _)| *dimension == "responsible-entity")
            .map(|(_, value)| *value)
            .expect("responsible entity");
        let control_center = context
            .iter()
            .find(|(dimension, _)| *dimension == "control-center")
            .map(|(_, value)| *value)
            .expect("control-center value");
        let binding: BTreeSet<_> = actual
            .iter()
            .filter(|(_, (outcome, _))| outcome == "binding")
            .map(|(id, _)| id.as_str())
            .collect();
        let expected: BTreeSet<_> = if entity != "utility" {
            BTreeSet::new()
        } else if rating == "high" {
            CLAUSES.iter().copied().collect()
        } else if rating == "medium" && control_center == "yes" {
            CLAUSES
                .iter()
                .copied()
                .filter(|id| *id != "CIP-009-6-R2.3")
                .collect()
        } else if rating == "medium" {
            [
                "CIP-009-6-R1.1",
                "CIP-009-6-R1.2",
                "CIP-009-6-R1.3",
                "CIP-009-6-R1.5",
            ]
            .into_iter()
            .collect()
        } else {
            BTreeSet::new()
        };
        assert_eq!(binding, expected, "{context:?}");
        for id in &CLAUSES {
            assert_eq!(actual[*id].1.len(), 1, "{id} expected evidence output");
            assert_eq!(
                actual[*id].0,
                if expected.contains(id) {
                    "binding"
                } else {
                    "not_binding"
                },
                "{id} outcome for {context:?}"
            );
        }
    }
}

#[trace("FR-065-AC-6")]
#[test]
fn test_intervals_and_evidence_retention_are_machine_readable() {
    let clause_set = set();
    let contract = timing_contract();
    assert_eq!(
        contract["clauseSet"],
        serde_json::json!({"authority":"nerc", "id":"cip-009-recovery", "version":"6"})
    );
    let intervals: BTreeMap<_, _> = contract["timing"]
        .as_array()
        .expect("timing records")
        .iter()
        .map(|entry| {
            (
                entry["clauseId"].as_str().expect("timed clause"),
                (
                    entry["kind"].as_str().expect("timing kind"),
                    entry["value"].as_u64().expect("numeric time value"),
                    entry["unit"].as_str().expect("time unit"),
                    entry["trigger"].as_str().expect("timing trigger"),
                ),
            )
        })
        .collect();
    assert_eq!(
        intervals,
        BTreeMap::from([
            (
                "CIP-009-6-R2.1",
                (
                    "maximum_interval",
                    15,
                    "calendar_months",
                    "recovery_plan_test"
                )
            ),
            (
                "CIP-009-6-R2.2",
                (
                    "maximum_interval",
                    15,
                    "calendar_months",
                    "recovery_information_test"
                )
            ),
            (
                "CIP-009-6-R2.3",
                (
                    "maximum_interval",
                    36,
                    "calendar_months",
                    "operational_recovery_exercise"
                )
            ),
            (
                "CIP-009-6-R3.1.1",
                (
                    "deadline_after",
                    90,
                    "calendar_days",
                    "recovery_plan_test_or_actual_recovery"
                )
            ),
            (
                "CIP-009-6-R3.1.2",
                (
                    "deadline_after",
                    90,
                    "calendar_days",
                    "recovery_plan_test_or_actual_recovery"
                )
            ),
            (
                "CIP-009-6-R3.1.3",
                (
                    "deadline_after",
                    90,
                    "calendar_days",
                    "recovery_plan_test_or_actual_recovery"
                )
            ),
            (
                "CIP-009-6-R3.2.1",
                (
                    "deadline_after",
                    60,
                    "calendar_days",
                    "material_recovery_plan_change"
                )
            ),
            (
                "CIP-009-6-R3.2.2",
                (
                    "deadline_after",
                    60,
                    "calendar_days",
                    "material_recovery_plan_change"
                )
            ),
        ])
    );
    assert_eq!(contract["evidenceRetention"]["minimum"], 3);
    assert_eq!(contract["evidenceRetention"]["unit"], "calendar_years");
    assert_eq!(
        contract["evidenceRetention"]["appliesTo"],
        "each_requirement"
    );
    assert_eq!(
        contract["evidenceRetention"]["exceptions"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let scope = clause_set["scope"]["selection"]
        .as_str()
        .expect("scope selection");
    for limit in [
        "EACMS",
        "PACS",
        "R2.3 applies only to high impact BES Cyber Systems",
        "Canadian Nuclear Safety Commission",
        "NRC-regulated systems",
        "Distribution Provider",
        "no high or medium impact",
    ] {
        assert!(scope.contains(limit), "missing scope limit {limit}");
    }
}

#[trace("FR-049-AC-11")]
#[test]
fn submission_profile_maps_every_high_impact_clause_to_its_evidence_output() {
    let set = set();
    let output_ids: BTreeSet<_> = set["outputCatalog"]
        .as_object()
        .expect("output catalog")
        .keys()
        .map(String::as_str)
        .collect();
    let profile_path = root()
        .join(MODULE)
        .join("submissions")
        .join(format!("{PROFILE}.yaml"));
    let text = fs::read_to_string(&profile_path)
        .unwrap_or_else(|error| panic!("{}: {error}", profile_path.display()));
    let mut documents = Yaml::load_from_str(&text).expect("submission profile YAML");
    assert_eq!(documents.len(), 1);
    let profile = documents.remove(0);
    assert_eq!(profile["name"].as_str(), Some(PROFILE));
    let mut mappings = BTreeMap::new();
    for section in profile["sections"].as_sequence().expect("sections") {
        let section_id = section["id"].as_str().expect("section id");
        let outputs: BTreeSet<_> = section["clientProvided"]
            .as_sequence()
            .expect("client evidence")
            .iter()
            .map(|item| item["id"].as_str().expect("client evidence id"))
            .collect();
        for clause in section["clauses"].as_sequence().expect("section clauses") {
            for id in clause["ids"].as_sequence().expect("clause ids") {
                let id = id.as_str().expect("clause id");
                let expected = set["clauses"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|item| item["id"] == id)
                    .expect("catalogued clause");
                let output = expected["expectedOutputs"][0]
                    .as_str()
                    .expect("clause output");
                assert!(
                    outputs.contains(output),
                    "{id} maps to {output} in section {section_id}"
                );
                assert!(
                    mappings.insert(id, (section_id, output)).is_none(),
                    "duplicate profile mapping for {id}"
                );
            }
        }
    }
    assert_eq!(mappings.len(), CLAUSES.len());
    for (id, section, output) in [
        (
            "CIP-009-6-R1.1",
            "recovery-plan-content",
            "recovery-plan-activation",
        ),
        (
            "CIP-009-6-R1.2",
            "recovery-plan-content",
            "recovery-responder-roles",
        ),
        (
            "CIP-009-6-R1.3",
            "recovery-plan-content",
            "recovery-backup-storage",
        ),
        (
            "CIP-009-6-R1.4",
            "recovery-backup-verification",
            "recovery-backup-verification",
        ),
        (
            "CIP-009-6-R1.5",
            "recovery-plan-content",
            "recovery-incident-data-preservation",
        ),
        ("CIP-009-6-R2.1", "recovery-tests", "recovery-plan-test"),
        (
            "CIP-009-6-R2.2",
            "recovery-tests",
            "recovery-information-test",
        ),
        (
            "CIP-009-6-R2.3",
            "recovery-operational-exercise",
            "recovery-operational-exercise",
        ),
        (
            "CIP-009-6-R3.1.1",
            "recovery-lessons-and-updates",
            "recovery-lessons",
        ),
        (
            "CIP-009-6-R3.1.2",
            "recovery-lessons-and-updates",
            "recovery-lessons-plan-update",
        ),
        (
            "CIP-009-6-R3.1.3",
            "recovery-lessons-and-updates",
            "recovery-lessons-notice",
        ),
        (
            "CIP-009-6-R3.2.1",
            "recovery-lessons-and-updates",
            "recovery-change-plan-update",
        ),
        (
            "CIP-009-6-R3.2.2",
            "recovery-lessons-and-updates",
            "recovery-change-notice",
        ),
    ] {
        assert_eq!(mappings[id], (section, output), "mapping for {id}");
    }
    let supplied: BTreeSet<_> = profile["sections"]
        .as_sequence()
        .expect("sections")
        .iter()
        .flat_map(|section| {
            section["clientProvided"]
                .as_sequence()
                .expect("client evidence")
        })
        .map(|item| item["id"].as_str().expect("client evidence id"))
        .collect();
    assert_eq!(supplied, output_ids);
}

#[trace("FR-049-AC-11")]
#[test]
#[ignore = "needs PACKAGE_CONSUMER; run `make consumer-acceptance`"]
fn recovery_reports_link_applicable_parts_to_supplied_and_missing_evidence() {
    let work = scratch("nerc-cip-recovery-consumer");
    let workspace = Workspace::new_with_module_setup(
        &work,
        |repository| {
            fs::create_dir(repository.join("spec")).expect("scope");
            fs::write(repository.join("spec/README.md"), "# Fictional utility\n")
                .expect("write scope");
            fs::create_dir(repository.join("evidence")).expect("evidence directory");
            fs::write(
                repository.join("evidence/lesson-update.md"),
                "Confirmed recovery lessons update.\n",
            )
            .expect("write confirmed evidence");
        },
        |repository| {
            let revision = Command::new("git")
                .current_dir(repository)
                .args(["rev-parse", "HEAD"])
                .output()
                .expect("read fixture revision");
            assert!(
                revision.status.success(),
                "read fixture commit: {}",
                String::from_utf8_lossy(&revision.stderr)
            );
            let revision = String::from_utf8(revision.stdout)
                .expect("revision utf-8")
                .trim()
                .to_owned();
            assert_eq!(revision.len(), 40, "full fixture revision");

            let overlay = work.join("module-overlay");
            for directory in ["clauses", "data", "profiles", "submissions"] {
                fs::create_dir_all(overlay.join(directory)).expect("module overlay directory");
            }
            let source = root().join(MODULE);
            for (directory, file) in [
                ("clauses", FILE),
                ("data", "nerc-cip-recovery-6-timing.json"),
                ("profiles", "nerc-cip-recovery-6.yaml"),
                ("submissions", "nerc-cip-recovery-6.yaml"),
            ] {
                fs::copy(
                    source.join(directory).join(file),
                    overlay.join(directory).join(file),
                )
                .expect("copy recovery artifact into the staged module");
            }
            let profile_path = overlay.join("submissions").join(format!("{PROFILE}.yaml"));
            let profile_text =
                fs::read_to_string(&profile_path).expect("read copied submission profile");
            let marker = "      - id: recovery-lessons\n        description:";
            let confirmed = format!(
                "      - id: recovery-lessons\n        confirmation: {{path: evidence/lesson-update.md, revision: {revision}}}\n        description:"
            );
            assert!(
                profile_text.contains(marker),
                "lesson evidence item is unique"
            );
            fs::write(&profile_path, profile_text.replacen(marker, &confirmed, 1))
                .expect("confirm evidence");
            fs::write(
                overlay.join("manifest.yaml"),
                format!(
                    "manifest_version: 1.0.0\nname: spec-objects-security\nversion: 0.3.0\nclause_sets:\n- clauses/{FILE}\n"
                ),
            )
            .expect("write clause-only manifest");

            let mut modules = module_args_excluding("spec-objects-governance");
            *modules
                .last_mut()
                .expect("module arguments include this module") = overlay.display().to_string();
            modules
        },
    );

    for (rating, control_center, expected_clauses, expected_items) in [
        (
            "high",
            "no",
            CLAUSES.to_vec(),
            vec![
                "recovery-plan-activation",
                "recovery-responder-roles",
                "recovery-backup-storage",
                "recovery-backup-verification",
                "recovery-incident-data-preservation",
                "recovery-plan-test",
                "recovery-information-test",
                "recovery-operational-exercise",
                "recovery-lessons-plan-update",
                "recovery-lessons-notice",
                "recovery-change-plan-update",
                "recovery-change-notice",
            ],
        ),
        (
            "medium",
            "yes",
            CLAUSES
                .iter()
                .copied()
                .filter(|id| *id != "CIP-009-6-R2.3")
                .collect(),
            vec![
                "recovery-plan-activation",
                "recovery-responder-roles",
                "recovery-backup-storage",
                "recovery-backup-verification",
                "recovery-incident-data-preservation",
                "recovery-plan-test",
                "recovery-information-test",
                "recovery-lessons-plan-update",
                "recovery-lessons-notice",
                "recovery-change-plan-update",
                "recovery-change-notice",
            ],
        ),
        (
            "medium",
            "no",
            vec![
                "CIP-009-6-R1.1",
                "CIP-009-6-R1.2",
                "CIP-009-6-R1.3",
                "CIP-009-6-R1.5",
            ],
            vec![
                "recovery-plan-activation",
                "recovery-responder-roles",
                "recovery-backup-storage",
                "recovery-incident-data-preservation",
            ],
        ),
    ] {
        let (_, applicability) = workspace.evaluate(&format!(
            "profile: {PROFILE}\ncontext:\n  responsible-entity: utility\n  impact-rating: {rating}\n  control-center: {control_center}\n"
        ));
        let (report, index) = workspace.generate(PROFILE, &applicability);
        for clause in &expected_clauses {
            assert!(
                index.contains(clause),
                "no report row for {clause}: {index}"
            );
        }
        let gaps: BTreeSet<_> = client_gaps(document(&report, "DOS-PKG"))
            .into_iter()
            .map(|(section, item)| (section.to_owned(), item.to_owned()))
            .collect();
        let expected: BTreeSet<_> = expected_items
            .into_iter()
            .map(|item| {
                let section = match item {
                    "recovery-backup-verification" => "recovery-backup-verification",
                    "recovery-operational-exercise" => "recovery-operational-exercise",
                    "recovery-plan-test" | "recovery-information-test" => "recovery-tests",
                    "recovery-lessons-plan-update"
                    | "recovery-lessons-notice"
                    | "recovery-change-plan-update"
                    | "recovery-change-notice" => "recovery-lessons-and-updates",
                    _ => "recovery-plan-content",
                };
                (section.to_owned(), item.to_owned())
            })
            .collect();
        assert_eq!(
            gaps, expected,
            "{rating} at control-center={control_center}: {report}"
        );
        for (clause, section, output) in [
            (
                "CIP-009-6-R1.1",
                "recovery-plan-content",
                "recovery-plan-activation",
            ),
            (
                "CIP-009-6-R1.2",
                "recovery-plan-content",
                "recovery-responder-roles",
            ),
            (
                "CIP-009-6-R1.3",
                "recovery-plan-content",
                "recovery-backup-storage",
            ),
            (
                "CIP-009-6-R1.4",
                "recovery-backup-verification",
                "recovery-backup-verification",
            ),
            (
                "CIP-009-6-R1.5",
                "recovery-plan-content",
                "recovery-incident-data-preservation",
            ),
            ("CIP-009-6-R2.1", "recovery-tests", "recovery-plan-test"),
            (
                "CIP-009-6-R2.2",
                "recovery-tests",
                "recovery-information-test",
            ),
            (
                "CIP-009-6-R2.3",
                "recovery-operational-exercise",
                "recovery-operational-exercise",
            ),
            (
                "CIP-009-6-R3.1.1",
                "recovery-lessons-and-updates",
                "recovery-lessons",
            ),
            (
                "CIP-009-6-R3.1.2",
                "recovery-lessons-and-updates",
                "recovery-lessons-plan-update",
            ),
            (
                "CIP-009-6-R3.1.3",
                "recovery-lessons-and-updates",
                "recovery-lessons-notice",
            ),
            (
                "CIP-009-6-R3.2.1",
                "recovery-lessons-and-updates",
                "recovery-change-plan-update",
            ),
            (
                "CIP-009-6-R3.2.2",
                "recovery-lessons-and-updates",
                "recovery-change-notice",
            ),
        ] {
            if expected_clauses.contains(&clause) {
                let row = index_row(&index, section);
                assert!(row[3].contains(clause), "no {clause} in {section}: {index}");
                let evidence = row[5]
                    .split("; ")
                    .find(|item| item.starts_with(&format!("{output}:")))
                    .unwrap_or_else(|| {
                        panic!("{clause} lacks its {output} evidence item: {index}")
                    });
                let should_gap = output != "recovery-lessons";
                assert_eq!(
                    gaps.contains(&(section.to_owned(), output.to_owned())),
                    should_gap,
                    "{clause} status for {output}: {index}"
                );
                assert!(
                    evidence.contains(if should_gap {
                        "unconfirmed"
                    } else {
                        "supplied at"
                    }),
                    "{clause} evidence entry has the wrong status: {evidence}"
                );
            }
        }
        assert!(index_row(&index, "recovery-plan-content")[2].contains("applies"));
    }
}
