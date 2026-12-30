//! NIS2 clause binding and submission consumer acceptance.

mod support;

use ix_trace_rs::trace;
use saphyr::{LoadableYamlNode, Yaml};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use support::consumer::{
    Workspace, client_gaps, document, docx_row, gaps, incomplete, index_row, succeed, text,
};
use support::{docx, quire, root, scratch};

const MODULE: &str = "spec_objects_security";
const CLAUSE_PATH: &str = "clauses/nis2-2024-2690.json";
const NAME: &str = "nis2-2024-2690";
const KEY: [&str; 3] = ["eu", NAME, "2024-10-17-data2"];
const PROFILE: &str = include_str!("../spec_objects_security/submissions/nis2-2024-2690.yaml");
const SOURCE_PROFILE: &str = include_str!("../spec_objects_security/profiles/nis2-2024-2690.yaml");

fn clause_set() -> Value {
    serde_json::from_str(include_str!(
        "../spec_objects_security/clauses/nis2-2024-2690.json"
    ))
    .expect("NIS2 clause set JSON")
}

fn module() -> PathBuf {
    let dir = scratch("nis2-clauses");
    fs::create_dir_all(dir.join("clauses")).expect("clauses directory");
    fs::copy(root().join(MODULE).join(CLAUSE_PATH), dir.join(CLAUSE_PATH))
        .expect("copy NIS2 clause set");
    fs::write(
        dir.join("manifest.yaml"),
        format!("manifest_version: 1.0.0\nname: nis2-fixture\nversion: 0.0.1\nclause_sets:\n- {CLAUSE_PATH}\n"),
    )
    .expect("fixture manifest");
    dir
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

fn binding_outcomes(report: &Value) -> BTreeMap<String, String> {
    assert_eq!(
        report["clauseSet"],
        serde_json::json!({"authority":KEY[0],"id":KEY[1],"version":KEY[2]})
    );
    let outcomes: BTreeMap<_, _> = report["clauses"]
        .as_array()
        .expect("clauses")
        .iter()
        .map(|item| {
            (
                item["clauseId"].as_str().expect("clause id").to_owned(),
                item["outcome"].as_str().expect("outcome").to_owned(),
            )
        })
        .collect();
    assert_eq!(
        outcomes.len(),
        clause_set()["clauses"].as_array().unwrap().len(),
        "each declared clause has exactly one result"
    );
    outcomes
}

fn outcomes(
    module: &Path,
    entity_type: Option<&str>,
    sector: Option<&str>,
) -> BTreeMap<String, String> {
    let mut command = Command::new(quire());
    command
        .args(["clauses", "evaluate", "--module"])
        .arg(module)
        .args([
            "--authority",
            KEY[0],
            "--set",
            KEY[1],
            "--version",
            KEY[2],
            "--json",
        ]);
    for (dimension, value) in [("entity-type", entity_type), ("sector", sector)] {
        if let Some(value) = value {
            command.args(["--context", &format!("{dimension}={value}")]);
        }
    }
    let output = require_success(
        command.output().expect("evaluate NIS2 clauses"),
        "Quire evaluate NIS2",
    );
    binding_outcomes(&serde_json::from_slice(&output.stdout).expect("NIS2 binding report"))
}

#[trace("FR-043-AC-1")]
#[test]
fn nis2_clause_set_has_cited_original_summaries() {
    let set = clause_set();
    assert_eq!(set["schemaVersion"], "clause-set-v1");
    assert_eq!(set["rights"]["structure"], "citation_only");
    assert_eq!(set["rights"]["text"], "original");
    let clauses = set["clauses"].as_array().expect("clauses");
    for id in [
        "20.1",
        "20.2",
        "21.1",
        "21.2",
        "21.2.d",
        "21.2.e",
        "21.2.f",
        "21.3",
        "23.1",
        "23.2",
        "23.3",
        "23.4(a)",
        "23.4(b)",
        "23.4(c)",
        "23.4(d)",
        "23.4(e)",
        "2690.Annex.5",
        "2690.Annex.4.1.1",
        "2690.Annex.4.1.2",
        "2690.Annex.4.1.3",
        "2690.Annex.4.1.4",
        "2690.Annex.4.2.1",
        "2690.Annex.4.2.2",
        "2690.Annex.4.2.3",
        "2690.Annex.4.2.4",
        "2690.Annex.4.2.5",
        "2690.Annex.4.2.6",
        "2690.Art14",
    ] {
        assert!(
            clauses.iter().any(|clause| clause["id"] == id),
            "missing {id}"
        );
    }
    for clause in clauses {
        assert!(
            clause["title"]
                .as_str()
                .is_some_and(|title| !title.is_empty())
        );
        assert!(clause.get("text").is_none());
    }
}

#[trace("FR-043-AC-2")]
#[test]
fn nis2_binding_distinguishes_all_covered_services_and_other_sectors() {
    let module = module();
    let cases = [
        ("dns-service", "2690.Art5"),
        ("tld-registry", "2690.Art6"),
        ("cloud-computing", "2690.Art7"),
        ("data-centre", "2690.Art8"),
        ("content-delivery-network", "2690.Art9"),
        ("managed-service", "2690.Art10"),
        ("managed-security-service", "2690.Art10"),
        ("online-marketplace", "2690.Art11"),
        ("online-search-engine", "2690.Art12"),
        ("social-networking-platform", "2690.Art13"),
        ("trust-service", "2690.Art14"),
    ];
    for entity in ["essential", "important"] {
        for (sector, significant) in cases {
            for (id, outcome) in outcomes(&module, Some(entity), Some(sector)) {
                let is_other_service = id.starts_with("2690.Art")
                    && !matches!(id.as_str(), "2690.Art3" | "2690.Art4")
                    && id != significant;
                assert_eq!(
                    outcome,
                    if is_other_service {
                        "not_binding"
                    } else {
                        "binding"
                    },
                    "{entity}/{sector}: {id}"
                );
            }
        }
        for sector in ["health", "digital-infrastructure-other", "other"] {
            for (id, outcome) in outcomes(&module, Some(entity), Some(sector)) {
                assert_eq!(
                    outcome,
                    if id.starts_with("2690.") {
                        "not_binding"
                    } else {
                        "binding"
                    },
                    "{entity}/{sector}: {id}"
                );
            }
        }
    }
    for entity in [None, Some("unknown")] {
        for sector in ["cloud-computing", "other"] {
            let report = outcomes(&module, entity, Some(sector));
            assert!(
                report.values().all(|value| value != "binding"),
                "{entity:?}/{sector}: {report:?}"
            );
            assert_eq!(report["21.1"], "unresolved");
            assert_eq!(report["23.4(b)"], "unresolved");
            let expected = if sector == "cloud-computing" {
                "unresolved"
            } else {
                "not_binding"
            };
            assert_eq!(report["2690.Annex.6"], expected);
            assert_eq!(report["2690.Art7"], expected);
        }
    }
    for sector in [None, Some("unknown")] {
        let report = outcomes(&module, Some("essential"), sector);
        assert_eq!(report["21.1"], "binding");
        assert!(
            report
                .iter()
                .filter(|(id, _)| id.starts_with("2690."))
                .all(|(_, outcome)| outcome == "unresolved")
        );
    }
    fs::remove_dir_all(module).expect("remove scratch module");
}

#[trace("FR-043-AC-1", "FR-043-AC-3")]
#[test]
fn nis2_profile_covers_every_clause_and_names_the_evidence() {
    let set = clause_set();
    let clauses: BTreeSet<&str> = set["clauses"]
        .as_array()
        .unwrap()
        .iter()
        .map(|clause| clause["id"].as_str().unwrap())
        .collect();
    let source = Yaml::load_from_str(SOURCE_PROFILE).expect("source profile YAML");
    let manifest = Yaml::load_from_str(include_str!("../spec_objects_security/manifest.yaml"))
        .expect("shipped manifest");
    assert_eq!(
        manifest[0]["clause_sets"]
            .as_sequence()
            .expect("declared clause sets")
            .iter()
            .filter(|entry| entry.as_str() == Some(CLAUSE_PATH))
            .count(),
        1,
        "the shipped manifest declares the NIS2 clause set exactly once"
    );
    assert_eq!(source[0]["name"].as_str(), Some(NAME));
    assert!(
        source[0]
            .as_mapping()
            .expect("source profile mapping")
            .get(&Yaml::value_from_str("context"))
            .is_none(),
        "the repository declares entity type and sector"
    );
    let selected = &source[0]["clauseSets"].as_sequence().unwrap()[0];
    assert_eq!(
        [
            selected["authority"].as_str(),
            selected["id"].as_str(),
            selected["version"].as_str()
        ],
        KEY.map(Some)
    );

    let profile = Yaml::load_from_str(PROFILE).expect("submission profile YAML");
    let mut cited = BTreeSet::new();
    let mut documents = BTreeSet::new();
    let mut items = BTreeSet::new();
    for section in profile[0]["sections"].as_sequence().unwrap() {
        let mut section_clauses = BTreeSet::new();
        let mut section_documents = BTreeSet::new();
        let mut section_items = BTreeSet::new();
        for reference in section["clauses"].as_sequence().unwrap() {
            let key = &reference["set"];
            assert_eq!(
                [
                    key["authority"].as_str(),
                    key["id"].as_str(),
                    key["version"].as_str()
                ],
                KEY.map(Some)
            );
            for id in reference["ids"].as_sequence().unwrap() {
                section_clauses.insert(id.as_str().expect("clause reference is a string"));
                assert!(
                    cited.insert(id.as_str().expect("clause reference is a string")),
                    "duplicate reference {id:?}"
                );
            }
        }
        let mapping = section.as_mapping().expect("section mapping");
        if let Some(kinds) = mapping
            .get(&Yaml::value_from_str("documents"))
            .and_then(Yaml::as_sequence)
        {
            section_documents.extend(
                kinds
                    .iter()
                    .map(|kind| kind.as_str().expect("document kind")),
            );
        }
        if let Some(client_items) = mapping
            .get(&Yaml::value_from_str("clientProvided"))
            .and_then(Yaml::as_sequence)
        {
            section_items.extend(
                client_items
                    .iter()
                    .map(|item| item["id"].as_str().expect("client evidence id")),
            );
        }
        if section_clauses.contains("20.1") {
            assert!(section_clauses.contains("20.2"));
            assert!(section_items.contains("entity-registration-and-governance"));
        }
        if section_clauses.contains("21.2.e") {
            for kind in [
                "soup",
                "anomalies",
                "release-record",
                "vulnerability-management-plan",
            ] {
                assert!(
                    section_documents.contains(kind),
                    "Article 21(2)(e) lacks {kind}"
                );
            }
            for item in [
                "machine-readable-sbom",
                "vulnerability-findings",
                "change-records",
            ] {
                assert!(
                    section_items.contains(item),
                    "Article 21(2)(e) lacks {item}"
                );
            }
        }
        if section_clauses.contains("21.2") {
            assert!(section_items.contains("all-hazards-protection"));
            assert!(section_documents.contains("security-controls"));
        }
        if section_clauses.contains("21.3") {
            assert!(section_items.contains("supplier-risk-programme"));
        }
        if section_clauses.contains("2690.Annex.4.1.1") {
            assert_eq!(section_clauses, BTreeSet::from(["2690.Annex.4.1.1"]));
            assert!(section_items.contains("continuity-plan-evidence"));
        }
        if section_clauses.contains("2690.Annex.4.2.6") {
            assert_eq!(section_clauses, BTreeSet::from(["2690.Annex.4.2.6"]));
            assert!(section_items.contains("restore-test-evidence"));
        }
        documents.extend(section_documents);
        items.extend(section_items);
    }
    assert_eq!(cited, clauses);
    for kind in [
        "threat-model",
        "security-controls",
        "soup",
        "anomalies",
        "release-record",
    ] {
        assert!(documents.contains(kind), "missing document kind {kind}");
    }
    for id in [
        "machine-readable-sbom",
        "vulnerability-findings",
        "change-records",
        "supplier-risk-programme",
        "entity-registration-and-governance",
        "organisation-wide-security-practices",
        "all-hazards-protection",
    ] {
        assert!(items.contains(id), "missing client evidence {id}");
    }
}

/// The gaps of a repository that has no evidence.
fn assert_gaps(report: &Value) {
    let controls = document(report, "DOS-SEC");
    assert_eq!(controls["kind"], "security-controls");
    assert_eq!(controls["status"], "incomplete");
    let subjects = |kind: &str| -> BTreeSet<&str> {
        gaps(controls)
            .iter()
            .filter(|gap| gap["gap_kind"] == kind)
            .map(|gap| gap["subject"].as_str().expect("gap subject"))
            .collect()
    };
    assert!(!subjects("no_security_control").is_empty(), "{controls}");
    assert_eq!(
        subjects("clause_without_control"),
        BTreeSet::from([
            "eu/nis2-2024-2690@2024-10-17-data2 21.2",
            "eu/nis2-2024-2690@2024-10-17-data2 21.2.f",
            "eu/nis2-2024-2690@2024-10-17-data2 21.4",
        ])
    );

    let package = document(report, "DOS-PKG");
    assert_eq!(package["status"], "incomplete");
    for (section, id) in [
        ("product-and-system-risk", "DOS-SEC"),
        ("product-and-system-risk", "DOS-TM"),
        ("software-inventory", "DOS-SOUP"),
        ("software-inventory", "DOS-REL"),
    ] {
        assert!(
            incomplete(package, section).contains(&id),
            "{section} has no gap for {id}: {package}"
        );
    }
    let missing = client_gaps(package);
    for gap in [
        ("software-inventory", "machine-readable-sbom"),
        ("software-inventory", "vulnerability-findings"),
        ("software-inventory", "change-records"),
        ("supply-chain-security", "supplier-risk-programme"),
        ("governance-and-scope", "entity-registration-and-governance"),
        (
            "access-and-protection",
            "organisation-wide-security-practices",
        ),
        ("product-and-system-risk", "all-hazards-protection"),
        ("incident-management", "incident-assessment-and-submission"),
    ] {
        assert!(missing.contains(&gap), "no gap {gap:?}: {package}");
    }
    assert!(
        !gaps(package).iter().any(|gap| matches!(
            gap["gap_kind"].as_str(),
            Some("clause_not_in_package" | "section_applicability_undecided")
        )),
        "{package}"
    );
}

#[trace("FR-043-AC-2", "FR-043-AC-4")]
#[test]
#[ignore = "needs PACKAGE_CONSUMER; run `make consumer-acceptance`"]
fn declared_nis2_repository_exports_applicability_and_gaps() {
    let work = scratch("nis2-consumer");
    let workspace = Workspace::new(&work, |repository| {
        fs::create_dir(repository.join("spec")).expect("scope");
        fs::write(
            repository.join("spec/README.md"),
            "# Fictional NIS2 evidence scope\n",
        )
        .expect("write the scope");
    });

    let undeclared = succeed(workspace.consumer().args(["profile", "evaluate"]));
    assert!(text(&undeclared).contains("no source profile is selected"));

    for context in ["", "  entity-type: unknown\n"] {
        let (evaluation, _) = workspace.evaluate(&format!(
            "profile: {NAME}\ncontext:\n{context}  sector: cloud-computing\n"
        ));
        let binding = binding_outcomes(&evaluation["sets"][0]["report"]);
        assert!(binding.values().all(|outcome| outcome != "binding"));
        assert_eq!(binding["21.1"], "unresolved");
        assert_eq!(binding["2690.Art7"], "unresolved");
    }

    for (entity, sector, covered) in [
        ("important", "other", false),
        ("essential", "cloud-computing", true),
    ] {
        let (evaluation, applicability) = workspace.evaluate(&format!(
            "profile: {NAME}\ncontext:\n  entity-type: {entity}\n  sector: {sector}\n"
        ));
        assert_eq!(evaluation["schemaVersion"], "source-profile-evaluation-v1");
        assert_eq!(evaluation["profile"], NAME);
        assert_eq!(
            evaluation["context"],
            serde_json::json!({"entity-type":entity,"sector":sector})
        );
        let sets = evaluation["sets"].as_array().expect("evaluated sets");
        assert_eq!(sets.len(), 1);
        assert_eq!(sets[0]["status"], "evaluated");
        let binding = binding_outcomes(&sets[0]["report"]);
        assert_eq!(binding["21.2.a"], "binding");
        assert_eq!(binding["2690.Art5"], "not_binding");
        let service = if covered { "binding" } else { "not_binding" };
        assert_eq!(binding["2690.Annex.6"], service);
        assert_eq!(binding["2690.Annex.4.1.1"], service);
        assert_eq!(binding["2690.Annex.4.1.2"], service);
        assert_eq!(binding["2690.Annex.4.1.3"], service);
        assert_eq!(binding["2690.Annex.4.1.4"], service);
        assert_eq!(binding["2690.Annex.4.2.1"], service);
        assert_eq!(binding["2690.Annex.4.2.2"], service);
        assert_eq!(binding["2690.Annex.4.2.3"], service);
        assert_eq!(binding["2690.Annex.4.2.4"], service);
        assert_eq!(binding["2690.Annex.4.2.5"], service);
        assert_eq!(binding["2690.Annex.4.2.6"], service);

        let (report, index) = workspace.generate(NAME, &applicability);
        assert_gaps(&report);
        let missing: BTreeSet<_> = client_gaps(document(&report, "DOS-PKG"))
            .into_iter()
            .map(|(section, _)| section)
            .collect();
        let sections = [
            ("governance-and-scope", true),
            ("implementing-technical-measures", covered),
            ("implementing-continuity-plan", covered),
            ("implementing-backup-plan", covered),
            ("implementing-restore-test", covered),
            ("implementing-incident-significance", covered),
            ("cloud-significance", covered),
            ("dns-significance", false),
        ];
        let status = |applies| if applies { "applies" } else { "does not apply" };
        for (section, applies) in sections {
            assert_eq!(index_row(&index, section)[2], status(applies), "{section}");
            assert_eq!(missing.contains(section), applies, "{section}: {report}");
        }

        let docx = workspace.export(NAME, &applicability);
        for (section, applies) in sections {
            assert_eq!(docx_row(&docx, section)[2], status(applies), "{section}");
        }
        let exported = docx::client_gaps(&docx);
        let expected: BTreeSet<_> = client_gaps(document(&report, "DOS-PKG"))
            .into_iter()
            .map(|(section, item)| (section.to_owned(), item.to_owned()))
            .collect();
        assert_eq!(exported, expected, "client gaps in the DOCX");
        for (section, id) in [
            ("product-and-system-risk", "DOS-SEC"),
            ("product-and-system-risk", "DOS-TM"),
            ("software-inventory", "DOS-SOUP"),
            ("software-inventory", "DOS-REL"),
        ] {
            assert!(
                docx_row(&docx, section)[4].contains(&format!("{id} incomplete")),
                "{section} in the DOCX has no gap for {id}"
            );
        }
    }
    fs::remove_dir_all(work).expect("remove consumer scratch");
}

#[trace("FR-043-AC-4")]
#[test]
#[ignore = "needs PACKAGE_CONSUMER; run `make consumer-acceptance`"]
fn nis2_report_separates_a_supplied_plan_from_a_missing_restore_test() {
    let work = scratch("nis2-recovery-report");
    let workspace = Workspace::new_with_module_setup(
        &work,
        |repository| {
            fs::create_dir_all(repository.join("spec")).expect("scope directory");
            fs::write(
                repository.join("spec/README.md"),
                "# NIS2 recovery fixture\n",
            )
            .expect("scope");
            fs::create_dir_all(repository.join("evidence")).expect("evidence directory");
            fs::write(
                repository.join("evidence/continuity-plan.md"),
                "Confirmed continuity and recovery plan.\n",
            )
            .expect("continuity plan");
        },
        |repository| {
            let revision = Command::new("git")
                .current_dir(repository)
                .args(["rev-parse", "HEAD"])
                .output()
                .expect("read fixture revision");
            assert!(revision.status.success(), "read fixture revision");
            let revision = String::from_utf8(revision.stdout)
                .expect("revision utf-8")
                .trim()
                .to_owned();

            let overlay = work.join("module-overlay");
            for directory in ["clauses", "profiles", "submissions"] {
                fs::create_dir_all(overlay.join(directory)).expect("overlay directory");
            }
            let source = root().join(MODULE);
            fs::copy(
                source.join("clauses/nis2-2024-2690.json"),
                overlay.join("clauses/nis2-2024-2690.json"),
            )
            .expect("copy clause set");
            fs::copy(
                source.join("profiles/nis2-2024-2690.yaml"),
                overlay.join("profiles/nis2-2024-2690.yaml"),
            )
            .expect("copy source profile");
            let profile_path = overlay.join("submissions/nis2-2024-2690.yaml");
            let mut profile = fs::read_to_string(source.join("submissions/nis2-2024-2690.yaml"))
                .expect("read shipped submission profile");
            let marker = "      - id: continuity-plan-evidence\n        description:";
            let confirmed = format!(
                "      - id: continuity-plan-evidence\n        confirmation: {{path: evidence/continuity-plan.md, revision: {revision}}}\n        description:"
            );
            assert!(profile.contains(marker), "plan evidence item is unique");
            profile = profile.replacen(marker, &confirmed, 1);
            fs::write(&profile_path, profile).expect("write fixture submission profile");
            fs::write(
                overlay.join("manifest.yaml"),
                "manifest_version: 1.0.0\nname: spec-objects-security\nversion: 0.3.0\nclause_sets:\n- clauses/nis2-2024-2690.json\ntraceability:\n  trace_targets:\n  - name: requirement\n    archetype: FR\n    section: Acceptance Criteria\n    id_column: ID\n    required: false\n",
            )
            .expect("write overlay manifest");
            vec!["--module".to_owned(), overlay.display().to_string()]
        },
    );

    let (evaluation, applicability) = workspace.evaluate(
        "profile: nis2-2024-2690\ncontext:\n  entity-type: essential\n  sector: cloud-computing\n",
    );
    let binding = binding_outcomes(&evaluation["sets"][0]["report"]);
    assert_eq!(binding["2690.Annex.4.1.1"], "binding");
    assert_eq!(binding["2690.Annex.4.2.6"], "binding");
    let (report, index) = workspace.generate(NAME, &applicability);
    let package = document(&report, "DOS-PKG");
    let missing: BTreeSet<_> = client_gaps(package)
        .into_iter()
        .map(|(section, item)| (section.to_owned(), item.to_owned()))
        .collect();
    assert!(!missing.contains(&(
        "implementing-continuity-plan".into(),
        "continuity-plan-evidence".into()
    )));
    assert!(missing.contains(&(
        "implementing-restore-test".into(),
        "restore-test-evidence".into()
    )));
    let plan_row = index_row(&index, "implementing-continuity-plan");
    let restore_row = index_row(&index, "implementing-restore-test");
    assert!(plan_row[3].contains("2690.Annex.4.1.1"), "{index}");
    assert!(
        plan_row[5].contains("continuity-plan-evidence:") && plan_row[5].contains("supplied at"),
        "{index}"
    );
    assert!(restore_row[3].contains("2690.Annex.4.2.6"), "{index}");
    assert!(
        restore_row[5].contains("restore-test-evidence:") && restore_row[5].contains("unconfirmed"),
        "{index}"
    );
    fs::remove_dir_all(work).expect("remove fixture");
}
