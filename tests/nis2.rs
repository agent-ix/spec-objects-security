//! NIS2 clause binding and submission consumer acceptance.

mod support;

use ix_trace_rs::trace;
use saphyr::{LoadableYamlNode, Yaml};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use support::{copy_tree, module_args, quire, root, scratch};

const MODULE: &str = "spec_objects_security";
const CLAUSE_PATH: &str = "clauses/nis2-2024-2690.json";
const NAME: &str = "nis2-2024-2690";
const KEY: [&str; 3] = ["eu", NAME, "2024-10-17"];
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

fn quoin_command(quoin: &Path, repo: &Path, config: &Path) -> Command {
    let mut command = Command::new(quoin);
    command.current_dir(repo).arg("--config-root").arg(config);
    isolate_git(&mut command);
    command
}

fn isolate_git(command: &mut Command) {
    command
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_COUNT", "0");
    for name in [
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        "GIT_CONFIG",
        "GIT_CONFIG_PARAMETERS",
        "GIT_OBJECT_DIRECTORY",
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_IMPLICIT_WORK_TREE",
        "GIT_GRAFT_FILE",
        "GIT_INDEX_FILE",
        "GIT_NO_REPLACE_OBJECTS",
        "GIT_REPLACE_REF_BASE",
        "GIT_PREFIX",
        "GIT_INTERNAL_SUPER_PREFIX",
        "GIT_SHALLOW_FILE",
        "GIT_COMMON_DIR",
        "GIT_QUARANTINE_PATH",
        "GIT_NAMESPACE",
        "GIT_CONFIG_SYSTEM",
        "GIT_TEMPLATE_DIR",
        "GIT_CEILING_DIRECTORIES",
    ] {
        command.env_remove(name);
    }
}

fn git(repo: &Path, args: &[&str]) {
    let mut command = Command::new("git");
    command.current_dir(repo).args(args);
    isolate_git(&mut command);
    require_success(command.output().expect("run Git"), "Git fixture setup");
}

fn install_modules(quoin: &Path, work: &Path, config: &Path) -> Vec<String> {
    // Install the exact shipped module in the isolated consumer.
    let staged = work.join("security-module");
    copy_tree(&root().join(MODULE), &staged);
    let mut modules = module_args();
    *modules.last_mut().expect("security root") = staged.display().to_string();
    let (pairs, remainder) = modules.as_chunks::<2>();
    assert!(remainder.is_empty(), "module arguments are flag/path pairs");
    let mut install_roots: Vec<_> = pairs.iter().map(|pair| &pair[1]).collect();
    // Install the artifact contracts before modules importing them.
    install_roots.sort_by_key(|path| {
        match Path::new(path).file_name().and_then(|name| name.to_str()) {
            Some("spec-artifacts-iso") => 0,
            Some("spec-artifacts-process") => 1,
            _ => 2,
        }
    });
    for path in install_roots {
        require_success(
            quoin_command(quoin, work, config)
                .args(["module", "install", &format!("path:{path}")])
                .output()
                .expect("install fixture module"),
            "install isolated module",
        );
    }
    modules
}

fn assert_row(body: &str, id: &str, title: &str, applicability: &str) {
    let row = body
        .lines()
        .find(|line| line.starts_with(&format!("| {id} |")))
        .expect("package section row");
    assert!(
        row.contains(&format!("| {title} | {applicability} |")),
        "{row}"
    );
}

fn assert_gaps(report: &Value) {
    let controls = report["documents"]
        .as_array()
        .expect("document report")
        .iter()
        .find(|doc| doc["id"] == "DOS-SEC")
        .expect("security-controls report");
    assert_eq!(controls["kind"], "security-controls");
    assert_eq!(controls["status"], "incomplete");
    let control_gaps = controls["gaps"].as_array().expect("controls gaps");
    assert!(
        control_gaps
            .iter()
            .any(|gap| gap["gap_kind"] == "no_security_control")
    );
    let unmapped: BTreeSet<&str> = control_gaps
        .iter()
        .filter(|gap| gap["gap_kind"] == "clause_without_control")
        .map(|gap| gap["subject"].as_str().expect("clause gap subject"))
        .collect();
    assert_eq!(
        unmapped,
        BTreeSet::from([
            "eu/nis2-2024-2690@2024-10-17 21.2",
            "eu/nis2-2024-2690@2024-10-17 21.2.f",
            "eu/nis2-2024-2690@2024-10-17 21.4",
        ])
    );
    let package = report["documents"]
        .as_array()
        .expect("document report")
        .iter()
        .find(|doc| doc["id"] == "DOS-PKG")
        .expect("package report");
    assert_eq!(package["status"], "incomplete");
    let gaps = package["gaps"].as_array().expect("package gaps");
    assert!(
        gaps.iter()
            .any(|gap| gap["gap_kind"] == "section_document_incomplete"
                && gap["subject"] == "product-and-system-risk"
                && gap["detail"].as_str().unwrap().contains("DOS-SEC")),
        "missing security-controls gap: {gaps:?}"
    );
    assert!(
        gaps.iter()
            .any(|gap| gap["gap_kind"] == "section_document_incomplete"
                && gap["detail"].as_str().unwrap().contains("DOS-TM")),
        "missing threat model gap: {gaps:?}"
    );
    assert!(
        gaps.iter()
            .any(|gap| gap["gap_kind"] == "section_document_incomplete"
                && gap["detail"].as_str().unwrap().contains("DOS-SOUP")),
        "missing component inventory gap: {gaps:?}"
    );
    assert!(
        gaps.iter()
            .any(|gap| gap["gap_kind"] == "section_document_incomplete"
                && gap["detail"].as_str().unwrap().contains("DOS-REL")),
        "missing release record gap: {gaps:?}"
    );
    for (section, id) in [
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
        assert!(
            gaps.iter()
                .any(|gap| gap["gap_kind"] == "client_item_unconfirmed"
                    && gap["subject"] == section
                    && gap["detail"].as_str().unwrap().contains(id)),
            "missing client evidence gap {id}: {gaps:?}"
        );
    }
    assert!(
        !gaps.iter().any(|gap| matches!(
            gap["gap_kind"].as_str(),
            Some("clause_not_in_package" | "section_applicability_undecided")
        )),
        "clause coverage failed: {gaps:?}"
    );
}

fn assert_service_gaps(report: &Value, covered: bool) {
    let package = report["documents"]
        .as_array()
        .unwrap()
        .iter()
        .find(|doc| doc["id"] == "DOS-PKG")
        .unwrap();
    let gaps = package["gaps"].as_array().unwrap();
    let has_gap = |id: &str| {
        gaps.iter()
            .any(|gap| gap["gap_kind"] == "client_item_unconfirmed" && gap["subject"] == id)
    };
    assert_eq!(has_gap("implementing-technical-measures"), covered);
    assert_eq!(has_gap("implementing-incident-significance"), covered);
    assert_eq!(has_gap("cloud-significance"), covered);
    assert!(!has_gap("dns-significance"));
}

fn consume(
    quoin: &Path,
    repo: &Path,
    config: &Path,
    modules: &[String],
    applicability: &Path,
    export: Option<&Path>,
) -> Value {
    let mut command = quoin_command(quoin, repo, config);
    command
        .args([
            "dossier",
            if export.is_some() {
                "export"
            } else {
                "generate"
            },
            "--submission",
            NAME,
            "--version",
            "1.0",
            "--applicability",
        ])
        .arg(applicability)
        .args(modules)
        .arg("--json");
    if let Some(path) = export {
        command
            .args(["--to", "docx", "--output"])
            .arg(path)
            .arg("--quire")
            .arg(quire());
    }
    let output = command.output().expect("consume NIS2 profile");
    assert_eq!(
        output.status.code(),
        Some(1),
        "expected deliberately incomplete package: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let report = serde_json::from_slice(&output.stdout).expect("dossier report");
    assert_gaps(&report);
    report
}

/// Requires a Quoin executable with FR-244–FR-246 and a process module with
/// the submission-package document kind. See the consumer acceptance procedure.
#[trace("FR-043-AC-2", "FR-043-AC-4")]
#[test]
#[ignore = "requires the submission-capable Quoin and compatible process module"]
fn declared_nis2_repository_exports_applicability_and_gaps() {
    let quoin =
        PathBuf::from(env::var_os("QUOIN").expect("set QUOIN to an absolute executable path"));
    let work = scratch("nis2-consumer");
    let repo = work.join("repo");
    let config = work.join("config");
    fs::create_dir_all(repo.join("spec")).expect("scope");
    fs::create_dir_all(repo.join(".ix")).expect("project selection directory");
    git(&repo, &["init", "-q"]);
    git(&repo, &["config", "user.name", "NIS2 Fixture"]);
    git(&repo, &["config", "user.email", "nis2@example.invalid"]);
    fs::write(
        repo.join("spec/README.md"),
        "# Fictional NIS2 evidence scope\n",
    )
    .unwrap();
    let modules = install_modules(&quoin, &work, &config);

    let undeclared = require_success(
        quoin_command(&quoin, &repo, &config)
            .args(["profile", "evaluate"])
            .output()
            .unwrap(),
        "evaluate undeclared repository",
    );
    assert!(String::from_utf8_lossy(&undeclared.stdout).contains("no source profile is selected"));

    for selection in [
        format!("profile: {NAME}\ncontext:\n  sector: cloud-computing\n"),
        format!("profile: {NAME}\ncontext:\n  entity-type: unknown\n  sector: cloud-computing\n"),
    ] {
        fs::write(repo.join(".ix/source-profile.yaml"), selection).unwrap();
        let evaluation = require_success(
            quoin_command(&quoin, &repo, &config)
                .args(["profile", "evaluate"])
                .output()
                .unwrap(),
            "evaluate incomplete entity context",
        );
        let parsed: Value = serde_json::from_slice(&evaluation.stdout).unwrap();
        let binding = binding_outcomes(&parsed["sets"][0]["report"]);
        assert!(binding.values().all(|outcome| outcome != "binding"));
        assert_eq!(binding["21.1"], "unresolved");
        assert_eq!(binding["2690.Art7"], "unresolved");
    }

    for (entity, sector, expected) in [
        ("important", "other", "does not apply"),
        ("essential", "cloud-computing", "applies"),
    ] {
        fs::write(
            repo.join(".ix/source-profile.yaml"),
            format!("profile: {NAME}\ncontext:\n  entity-type: {entity}\n  sector: {sector}\n"),
        )
        .unwrap();
        let evaluation = require_success(
            quoin_command(&quoin, &repo, &config)
                .args(["profile", "evaluate"])
                .output()
                .unwrap(),
            "evaluate source profile",
        );
        let parsed: Value =
            serde_json::from_slice(&evaluation.stdout).expect("source-profile evaluation");
        assert_eq!(parsed["schemaVersion"], "source-profile-evaluation-v1");
        assert_eq!(parsed["profile"], NAME);
        assert_eq!(
            parsed["context"],
            serde_json::json!({"entity-type":entity,"sector":sector})
        );
        let sets = parsed["sets"].as_array().unwrap();
        assert_eq!(sets.len(), 1);
        assert_eq!(sets[0]["status"], "evaluated");
        let binding = binding_outcomes(&sets[0]["report"]);
        assert_eq!(binding["21.2.a"], "binding");
        assert_eq!(
            binding["2690.Annex.6"],
            if sector == "other" {
                "not_binding"
            } else {
                "binding"
            }
        );
        assert_eq!(binding["2690.Art5"], "not_binding");
        let applicability = work.join("applicability.json");
        fs::write(&applicability, evaluation.stdout).unwrap();
        let generated = consume(&quoin, &repo, &config, &modules, &applicability, None);
        assert_service_gaps(&generated, sector == "cloud-computing");
        let body = fs::read_to_string(repo.join("dossier/DOS-PKG.md")).unwrap();
        assert_row(
            &body,
            "governance-and-scope",
            "Entity scope and organisation-wide governance",
            "applies",
        );
        assert_row(
            &body,
            "implementing-technical-measures",
            "Implementing Regulation technical and methodological measures",
            expected,
        );
        assert_row(
            &body,
            "cloud-significance",
            "Cloud service significance",
            expected,
        );
        assert_row(
            &body,
            "dns-significance",
            "DNS service significance",
            "does not apply",
        );
        if sector == "cloud-computing" {
            git(&repo, &["add", ".ix", "spec", "dossier"]);
            git(
                &repo,
                &[
                    "-c",
                    "commit.gpgsign=false",
                    "commit",
                    "-qm",
                    "Record fictional NIS2 dossier",
                ],
            );
            let archive = work.join("nis2.docx");
            let exported = consume(
                &quoin,
                &repo,
                &config,
                &modules,
                &applicability,
                Some(&archive),
            );
            assert_service_gaps(&exported, true);
            let xml = require_success(
                Command::new("unzip")
                    .args(["-p"])
                    .arg(&archive)
                    .arg("word/document.xml")
                    .output()
                    .unwrap(),
                "read exported document",
            );
            let document = String::from_utf8(xml.stdout).unwrap();
            for (title, applicability) in [
                (
                    "Implementing Regulation technical and methodological measures",
                    "applies",
                ),
                ("Cloud service significance", "applies"),
                ("DNS service significance", "does not apply"),
            ] {
                let row = document
                    .split("</w:tr>")
                    .find(|cell| cell.contains(title))
                    .expect("exported section row");
                assert!(
                    row.contains(&format!(">{applicability}</w:t>")),
                    "exported applicability for {title}: {row}"
                );
            }
            for expected in [
                "Implementing Regulation technical and methodological measures",
                "Cloud service significance",
                "DNS service significance",
                "does not apply",
                "DOS-TM",
                "DOS-SOUP",
                "DOS-REL",
                "machine-readable-sbom",
                "DOS-SEC",
                "all-hazards-protection",
                "vulnerability-findings",
                "change-records",
                "supplier-risk-programme",
                "entity-registration-and-governance",
            ] {
                assert!(document.contains(expected), "export lacks {expected}");
            }
        }
    }
    fs::remove_dir_all(work).expect("remove consumer scratch");
}
