//! Citation-only NERC CIP software clauses and evidence-profile contract.
mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::Command;

use ix_trace_rs::trace;
use saphyr::{LoadableYamlNode, Yaml};
use serde_json::Value;
use support::{copy_tree, root, scratch};

const MODULE: &str = "spec_objects_security";
const SET: &str = "cip-software";
const PROFILE_FILE: &str = "submissions/nerc-cip-software-2026.yaml";

fn clause_set() -> Value {
    serde_json::from_str(include_str!(
        "../spec_objects_security/clauses/nerc-cip-software-2026.json"
    ))
    .expect("NERC CIP clause set")
}

fn profile() -> Yaml<'static> {
    let contents = fs::read_to_string(root().join(MODULE).join(PROFILE_FILE))
        .expect("read NERC CIP report profile");
    let mut docs = Yaml::load_from_str(&contents).expect("parse NERC CIP profile");
    assert_eq!(docs.len(), 1);
    docs.remove(0)
}

fn run(command: &mut Command, action: &str) -> std::process::Output {
    let output = command
        .output()
        .unwrap_or_else(|error| panic!("{action}: {error}"));
    assert!(
        output.status.success(),
        "{action}: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

fn isolated<'a>(command: &'a mut Command, home: &Path) -> &'a mut Command {
    fs::create_dir_all(home).expect("create isolated command home");
    command
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("HOME", home)
        .env("TMPDIR", home)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
}

#[trace("FR-049-AC-2")]
#[test]
fn declared_utility_and_supplier_contexts_keep_cip_duties_with_utility() {
    let set = clause_set();
    let dimensions = set["classificationDimensions"]
        .as_object()
        .expect("dimensions");
    assert_eq!(
        dimensions["responsible-entity"]["values"],
        serde_json::json!(["utility", "supplier"])
    );
    let clauses = set["clauses"].as_array().expect("clauses");
    let cip013_integrity = clauses
        .iter()
        .find(|clause| clause["id"] == "CIP-013-2-R1.2.5")
        .expect("utility CIP software integrity clause");
    assert!(
        cip013_integrity["subjects"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v == "utility")
    );
    assert!(
        !cip013_integrity["subjects"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v == "supplier")
    );
    assert!(clauses.iter().all(|clause| {
        !clause["subjects"]
            .as_array()
            .expect("clause subjects")
            .iter()
            .any(|subject| subject == "supplier")
    }));
    let utility = clauses
        .iter()
        .find(|clause| clause["id"] == "CIP-007-6-R2.2")
        .expect("utility patch clause");
    assert!(
        utility["subjects"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v == "utility")
    );
    assert!(
        !utility["subjects"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v == "supplier")
    );
}

#[trace("FR-049-AC-2", "FR-049-AC-3")]
#[test]
#[ignore = "requires a source-built Quoin CLI supplied via QUOIN and isolated defaults/modules"]
fn utility_consumer_exports_applicability_and_missing_evidence() {
    let scratch = scratch("nerc-consumer");
    let staged = scratch.join("spec-objects-security");
    let source = root().join(MODULE);
    copy_tree(&source, &staged);
    let manifest = fs::read_to_string(staged.join("manifest.yaml")).expect("manifest");
    assert!(
        manifest.contains("  path_families:\n"),
        "staged module includes the current traceability path-family schema"
    );
    assert_eq!(
        manifest
            .lines()
            .filter(|line| line.trim() == "- clauses/nerc-cip-software-2026.json")
            .count(),
        1,
        "staged module ships exactly one NERC clause-set declaration"
    );

    let config_root = scratch.join("config");
    let quoin = std::env::var_os("QUOIN")
        .map(std::path::PathBuf::from)
        .expect("set QUOIN to the pinned source-built Quoin CLI");
    let quire = std::env::var_os("QUIRE")
        .map(std::path::PathBuf::from)
        .expect("set QUIRE to the matching installed Quire CLI");
    let command_home = scratch.join("command-home");
    run(
        isolated(
            Command::new(&quoin)
                .args(["module", "ensure-defaults", "--config-root"])
                .arg(&config_root),
            &command_home,
        ),
        "install default Quoin modules",
    );
    run(
        isolated(
            Command::new(&quoin)
                .args(["module", "install"])
                .arg(format!("path:{}", staged.display()))
                .args(["--config-root"])
                .arg(&config_root),
            &command_home,
        ),
        "install staged NERC module",
    );

    let repository = scratch.join("utility-repository");
    fs::create_dir_all(repository.join(".ix")).expect("create repository config");
    fs::create_dir_all(repository.join("spec")).expect("create repository spec");
    fs::write(
        repository.join(".ix/source-profile.yaml"),
        "profile: nerc-cip-software-2026\ncontext:\n  responsible-entity: utility\n",
    )
    .expect("declare NERC context");
    let applicability = repository.join("nerc-applicability.json");
    let evaluation = run(
        isolated(
            Command::new(&quoin)
                .args(["profile", "evaluate", "--config-root"])
                .arg(&config_root)
                .current_dir(&repository),
            &command_home,
        ),
        "evaluate NERC source profile",
    );
    fs::write(&applicability, &evaluation.stdout).expect("retain source-profile evaluation");
    let report: Value =
        serde_json::from_slice(&evaluation.stdout).expect("source-profile evaluation JSON");
    assert_eq!(report["schemaVersion"], "source-profile-evaluation-v1");
    let sets = report["sets"].as_array().expect("evaluated clause sets");
    let nerc_set = sets
        .iter()
        .find(|set| set["key"]["id"] == SET)
        .unwrap_or_else(|| panic!("NERC clause-set applicability missing from {report}"));
    let clauses = nerc_set["report"]["clauses"]
        .as_array()
        .expect("evaluated clauses");
    let binding: Vec<_> = clauses
        .iter()
        .filter(|item| item["outcome"] == "binding")
        .map(|item| item["clauseId"].as_str().unwrap_or_default())
        .collect();
    assert!(binding.contains(&"CIP-010-4-R1.1"));
    assert!(binding.contains(&"CIP-010-4-R1.6"));
    assert!(binding.contains(&"CIP-010-4-R2.1"));
    assert!(binding.contains(&"CIP-007-6-R2.2"));
    assert!(binding.contains(&"CIP-010-4-R3"));
    assert!(binding.contains(&"CIP-013-2-R1.2.5"));
    assert!(binding.contains(&"CIP-013-2-R2"));
    assert!(binding.contains(&"CIP-008-6-R4"));

    fs::write(
        repository.join(".ix/source-profile.yaml"),
        "profile: nerc-cip-software-2026\ncontext:\n  responsible-entity: supplier\n",
    )
    .expect("declare supplier NERC context");
    let supplier_output = run(
        isolated(
            Command::new(&quoin)
                .args(["profile", "evaluate", "--config-root"])
                .arg(&config_root)
                .current_dir(&repository),
            &command_home,
        ),
        "evaluate supplier NERC source profile",
    );
    let supplier_report: Value =
        serde_json::from_slice(&supplier_output.stdout).expect("supplier evaluation JSON");
    let supplier_applicability = repository.join("supplier-applicability.json");
    fs::write(&supplier_applicability, &supplier_output.stdout)
        .expect("retain supplier source-profile evaluation");
    let supplier_sets = supplier_report["sets"]
        .as_array()
        .expect("supplier clause sets");
    let supplier_set = supplier_sets
        .iter()
        .find(|set| set["key"]["id"] == SET)
        .expect("supplier NERC set");
    let supplier_clauses = supplier_set["report"]["clauses"]
        .as_array()
        .expect("supplier clauses");
    assert!(
        supplier_clauses
            .iter()
            .all(|item| item["outcome"] == "not_binding"),
        "supplier context receives no utility CIP duties: {supplier_report}"
    );
    assert!(supplier_clauses.iter().any(|item| {
        item["clauseId"] == "CIP-013-2-R1.2.5" && item["outcome"] == "not_binding"
    }));
    assert!(
        supplier_clauses.iter().any(|item| {
            item["clauseId"] == "CIP-007-6-R2.2" && item["outcome"] == "not_binding"
        }),
        "{supplier_report}"
    );
    fs::write(
        repository.join(".ix/source-profile.yaml"),
        "profile: nerc-cip-software-2026\ncontext:\n  responsible-entity: utility\n",
    )
    .expect("restore utility NERC context");

    let generated = repository.join("dossier");
    let output = isolated(&mut Command::new(&quoin), &command_home)
        .args([
            "dossier",
            "generate",
            "--submission",
            "nerc-cip-software-2026",
            "--version",
            "1.0",
        ])
        .args(["--config-root"])
        .arg(&config_root)
        .args(["--scope"])
        .arg(&repository)
        .args(["--applicability"])
        .arg(&applicability)
        .args(["--out"])
        .arg(&generated)
        .arg("--json")
        .current_dir(&repository)
        .output()
        .expect("generate NERC dossier package");
    assert!(
        output.status.success() || output.status.code() == Some(1),
        "generate NERC dossier package: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let generation: Value = serde_json::from_slice(&output.stdout).expect("generation report");
    let documents = generation["documents"]
        .as_array()
        .unwrap_or_else(|| panic!("generation report shape: {generation}"));
    let gaps: Vec<_> = documents
        .iter()
        .flat_map(|document| document["gaps"].as_array().into_iter().flatten())
        .collect();
    assert!(gaps.iter().any(|gap| gap["gap_kind"] == "no_snapshot"));
    assert!(
        gaps.iter()
            .any(|gap| gap["gap_kind"] == "no_release_verify_input")
    );
    assert!(gaps.iter().any(|gap| {
        gap["gap_kind"] == "client_item_unconfirmed"
            && gap["detail"].as_str().unwrap_or_default().contains("sbom")
    }));
    for expected in [
        "controlled-system-scope",
        "signed-release-evidence",
        "utility-supply-chain-plan",
        "supplier-product-evidence",
    ] {
        assert!(
            gaps.iter().any(|gap| {
                gap["gap_kind"] == "client_item_unconfirmed"
                    && gap["detail"]
                        .as_str()
                        .unwrap_or_default()
                        .contains(expected)
            }),
            "expected client evidence gap {expected}: {generation}"
        );
    }
    let missing: Vec<_> = gaps
        .iter()
        .map(|finding| finding["gap_kind"].as_str().unwrap_or_default())
        .collect();
    assert!(!missing.is_empty(), "missing inputs produce report gaps");
    for path in ["DOS-PKG.md", "DOS-REL.md"] {
        assert!(generated.join(path).is_file(), "generated {path}");
    }
    assert_eq!(documents[0]["id"], "DOS-PKG");
    assert_eq!(documents[0]["status"], "incomplete");
    let package_gaps: Vec<_> = documents[0]["gaps"]
        .as_array()
        .expect("DOS-PKG gaps")
        .iter()
        .collect();
    for expected in [
        "controlled-system-scope",
        "signed-release-evidence",
        "utility-supply-chain-plan",
        "supplier-product-evidence",
        "sbom-and-vulnerability-findings",
    ] {
        assert!(
            package_gaps.iter().any(|gap| {
                gap["gap_kind"] == "client_item_unconfirmed"
                    && gap["detail"]
                        == format!("{expected} is provided by the client and is not checked here")
            }),
            "DOS-PKG missing client evidence gap {expected}: {generation}"
        );
    }
    let package = fs::read_to_string(generated.join("DOS-PKG.md")).expect("submission package");
    for section in [
        "| configuration | Configuration changes and baselines | applies |",
        "| patch-management | Security patch management | applies |",
        "| supply-chain | CIP-013 supplier security and response | applies |",
        "| incident-reporting | Cyber security incident reporting and response planning | applies |",
    ] {
        assert!(
            package.contains(section),
            "package missing applicability {section}: {package}"
        );
    }
    for clause_id in [
        "CIP-010-4-R1.4",
        "CIP-010-4-R1.5",
        "CIP-007-6-R2.4",
        "CIP-010-4-R1.6",
        "CIP-010-4-R2.1",
        "CIP-010-4-R3",
        "CIP-013-2-R2",
        "CIP-013-2-R1.2.2",
        "CIP-013-2-R1.2.4",
        "CIP-013-2-R1.2.5",
    ] {
        assert!(
            package.contains(clause_id),
            "package missing clause {clause_id}: {package}"
        );
    }
    assert!(
        package.contains("None: every binding clause of the named clause sets is in a section."),
        "package omits clause coverage result: {package}"
    );

    let supplier_generated = repository.join("supplier-dossier");
    let supplier_generation_output = isolated(&mut Command::new(&quoin), &command_home)
        .args([
            "dossier",
            "generate",
            "--submission",
            "nerc-cip-software-2026",
            "--version",
            "1.0",
        ])
        .args(["--config-root"])
        .arg(&config_root)
        .args(["--scope"])
        .arg(&repository)
        .args(["--applicability"])
        .arg(&supplier_applicability)
        .args(["--out"])
        .arg(&supplier_generated)
        .arg("--json")
        .current_dir(&repository)
        .output()
        .expect("generate supplier NERC dossier package");
    assert!(
        supplier_generation_output.status.success()
            || supplier_generation_output.status.code() == Some(1),
        "generate supplier NERC dossier package: {}{}",
        String::from_utf8_lossy(&supplier_generation_output.stdout),
        String::from_utf8_lossy(&supplier_generation_output.stderr)
    );
    let supplier_generation: Value = serde_json::from_slice(&supplier_generation_output.stdout)
        .expect("supplier generation report");
    let supplier_documents = supplier_generation["documents"]
        .as_array()
        .unwrap_or_else(|| panic!("supplier generation report shape: {supplier_generation}"));
    let supplier_package_gaps = supplier_documents[0]["gaps"]
        .as_array()
        .expect("supplier DOS-PKG gaps");
    for expected in [
        "supplier-product-evidence",
        "supplier-signed-release-evidence",
        "supplier-sbom-and-vulnerability-findings",
    ] {
        assert!(
            supplier_package_gaps.iter().any(|gap| {
                gap["gap_kind"] == "client_item_unconfirmed"
                    && gap["subject"] == "supplier-product-input"
                    && gap["detail"]
                        == format!("{expected} is provided by the client and is not checked here")
            }),
            "supplier DOS-PKG includes supplier evidence prompt {expected}: {supplier_generation}"
        );
    }
    for utility_only in ["utility-supply-chain-plan", "signed-release-evidence"] {
        assert!(
            supplier_package_gaps.iter().all(|gap| {
                gap["detail"]
                    != format!("{utility_only} is provided by the client and is not checked here")
            }),
            "supplier DOS-PKG excludes utility-only evidence {utility_only}: {supplier_generation}"
        );
    }
    let supplier_package =
        fs::read_to_string(supplier_generated.join("DOS-PKG.md")).expect("supplier package");
    assert!(
        supplier_package
            .contains("| supplier-product-input | Supplier-provided product evidence | applies |"),
        "supplier DOS-PKG exposes the evidence-only section: {supplier_package}"
    );
    assert!(
        !supplier_package
            .contains("| supply-chain | CIP-013 supplier security and response | applies |"),
        "supplier DOS-PKG does not mark utility CIP clauses as applicable: {supplier_package}"
    );
    run(
        isolated(
            Command::new("git")
                .args(["init", "--quiet"])
                .current_dir(&repository),
            &command_home,
        ),
        "initialize temporary dossier repository",
    );
    run(
        isolated(
            Command::new("git")
                .args(["add", "dossier"])
                .current_dir(&repository),
            &command_home,
        ),
        "stage generated NERC dossier documents",
    );
    run(
        isolated(
            Command::new("git")
                .args([
                    "-c",
                    "user.name=Test",
                    "-c",
                    "user.email=test@example.invalid",
                    "commit",
                    "--quiet",
                    "-m",
                    "NERC dossier fixture",
                ])
                .current_dir(&repository),
            &command_home,
        ),
        "commit generated NERC dossier documents",
    );
    let exported = repository.join("nerc-dossier.docx");
    let export = isolated(&mut Command::new(&quoin), &command_home)
        .args([
            "dossier",
            "export",
            "--doc",
            "release-record",
            "--version",
            "1.0",
        ])
        .args(["--config-root"])
        .arg(&config_root)
        .args(["--scope"])
        .arg(&repository)
        .args(["--applicability"])
        .arg(&applicability)
        .args(["--out"])
        .arg(&generated)
        .args(["--to", "docx", "--output"])
        .arg(&exported)
        .args(["--quire"])
        .arg(&quire)
        .current_dir(&repository)
        .output()
        .expect("export NERC dossier DOCX");
    assert!(
        export.status.success() || export.status.code() == Some(1),
        "export NERC dossier DOCX: {}{}",
        String::from_utf8_lossy(&export.stdout),
        String::from_utf8_lossy(&export.stderr)
    );
    let signature = fs::read(&exported).expect("read exported DOCX");
    assert!(signature.starts_with(b"PK"), "release-record DOCX is a ZIP");
}

#[trace("FR-049-AC-1")]
#[test]
fn nerc_set_cites_active_versions_with_original_summaries() {
    let set = clause_set();
    assert_eq!(set["schemaVersion"], "clause-set-v1");
    assert_eq!(set["authority"], "nerc");
    assert_eq!(set["id"], SET);
    assert_eq!(set["rights"]["structure"], "citation_only");
    assert_eq!(set["rights"]["text"], "original");
    assert_eq!(
        set["source"]["officialUrl"],
        "https://www.nerc.com/standards/reliability-standards/cip"
    );
    let clauses = set["clauses"].as_array().expect("clause array");
    let ids: BTreeSet<_> = clauses
        .iter()
        .map(|clause| clause["id"].as_str().expect("clause id"))
        .collect();
    let required = [
        "CIP-010-4-R1.1",
        "CIP-010-4-R1.2",
        "CIP-010-4-R1.3",
        "CIP-010-4-R1.4",
        "CIP-010-4-R1.5",
        "CIP-010-4-R1.6",
        "CIP-010-4-R2.1",
        "CIP-010-4-R3",
        "CIP-007-6-R2.1",
        "CIP-007-6-R2.2",
        "CIP-007-6-R2.3",
        "CIP-007-6-R2.4",
        "CIP-013-2-R1.1",
        "CIP-013-2-R1.2",
        "CIP-013-2-R2",
        "CIP-013-2-R1.2.2",
        "CIP-013-2-R1.2.4",
        "CIP-013-2-R1.2.5",
        "CIP-008-6-R1",
        "CIP-008-6-R4",
    ];
    assert_eq!(ids, BTreeSet::from(required));
    let requirement = include_str!("../spec/functional/FR-049-nerc-cip-software-evidence.md");
    for citation in [
        "https://www.nerc.com/standards/reliability-standards/cip/cip-010-4",
        "https://prod.nerc.com/standards/reliability-standards/cip/cip-007-6",
        "https://prod.nerc.com/standards/reliability-standards/cip/cip-013-2",
        "https://prod.nerc.com/standards/reliability-standards/cip/cip-008-6",
    ] {
        assert!(
            requirement.contains(citation),
            "missing official citation {citation}"
        );
    }
    for clause in clauses {
        assert!(clause["text"].is_null(), "quoted standard text");
        assert!(!clause["title"].as_str().unwrap_or_default().is_empty());
    }
}

/// The clauses that the standards limit to high impact systems. Every other
/// clause of the set applies to high and medium impact systems.
const HIGH_IMPACT_ONLY: [&str; 2] = ["CIP-010-4-R1.5", "CIP-010-4-R2.1"];

/// Requirements outside the selection, each with the limits of its parts that
/// its reason has to state besides high and medium impact.
const OUTSIDE_THE_SELECTION: [(&str, &[&str]); 8] = [
    ("CIP-010-4-R4", &["their protected cyber assets"]),
    (
        "CIP-007-6-R1",
        &[
            "Part 1.1 covers only those with external routable connectivity",
            "Part 1.2 only those at control centers",
        ],
    ),
    ("CIP-007-6-R3", &[]),
    (
        "CIP-007-6-R4",
        &[
            "Part 4.2 covers only those with external routable connectivity",
            "Part 4.3 only those at control centers",
            "Part 4.4 covers only high impact systems",
        ],
    ),
    (
        "CIP-007-6-R5",
        &[
            "Part 5.1 covers only those at control centers or with external routable connectivity",
            "Parts 5.3 and 5.6 only those with external routable connectivity",
            "Part 5.7 only those at control centers",
        ],
    ),
    ("CIP-013-2-R3", &[]),
    ("CIP-008-6-R2", &[]),
    ("CIP-008-6-R3", &[]),
];

#[trace("FR-049-AC-6", "FR-065-AC-6")]
#[test]
fn nerc_scope_states_the_applicable_systems_and_the_exemption() {
    let set = clause_set();
    let selection = set["scope"]["selection"].as_str().expect("selection");
    for condition in [
        "does not apply the impact rating of a system or its external routable connectivity",
        "neither high nor medium impact systems is exempt from all four standards",
        "duties for low impact systems are in CIP-003",
    ] {
        assert!(selection.contains(condition), "{condition}: {selection}");
    }
    let omissions = set["scope"]["omissions"].as_array().expect("omissions");
    let reason = |id: &str| {
        omissions
            .iter()
            .find(|omission| {
                omission["ids"]
                    .as_array()
                    .expect("omitted ids")
                    .iter()
                    .any(|omitted| omitted == id)
            })
            .unwrap_or_else(|| panic!("{id} is not omitted"))["reason"]
            .as_str()
            .expect("reason")
    };
    for (id, limits) in OUTSIDE_THE_SELECTION {
        let reason = reason(id);
        assert!(
            reason.contains("binds the utility for its high and medium impact systems"),
            "{id}: {reason}"
        );
        for limit in limits {
            assert!(reason.contains(limit), "{id}: {limit}: {reason}");
        }
    }
    let binding = omissions
        .iter()
        .filter(|omission| omission["heldBy"].is_null())
        .count();
    assert_eq!(binding, OUTSIDE_THE_SELECTION.len(), "a reason unchecked");
    let assessments = reason("CIP-010-4-R3.2");
    assert!(
        assessments.contains("Parts 3.2 and 3.3 apply only to high impact systems"),
        "{assessments}"
    );
}

#[trace("FR-049-AC-6")]
#[test]
fn nerc_titles_state_the_impact_ratings_and_the_approver_of_an_extension() {
    let set = clause_set();
    for clause in set["clauses"].as_array().expect("clauses") {
        let id = clause["id"].as_str().expect("clause id");
        let title = clause["title"].as_str().expect("title");
        if HIGH_IMPACT_ONLY.contains(&id) {
            assert!(title.contains("high impact systems"), "{id}: {title}");
            assert!(!title.contains("medium"), "{id}: {title}");
        } else {
            assert!(
                title.contains("high and medium impact systems"),
                "{id}: {title}"
            );
        }
        if id == "CIP-007-6-R2.4" {
            assert!(title.contains("timeframe in the plan"), "{title}");
            assert!(title.contains("CIP Senior Manager or delegate"), "{title}");
        }
    }
    let profile = profile();
    let evidence = |section: &str, item: &str| {
        let sections = profile["sections"].as_sequence().expect("sections");
        let section = sections
            .iter()
            .find(|entry| entry["id"].as_str() == Some(section))
            .expect("section");
        section["clientProvided"]
            .as_sequence()
            .expect("client items")
            .iter()
            .find(|entry| entry["id"].as_str() == Some(item))
            .expect("client item")["description"]
            .as_str()
            .expect("description")
            .to_owned()
    };
    let configuration = evidence("configuration", "controlled-system-scope");
    assert!(
        configuration.contains("For high impact systems only"),
        "{configuration}"
    );
    let patches = evidence("patch-management", "patch-source-and-disposition");
    for statement in [
        "the timeframe that the plan states",
        "approved by the CIP Senior Manager or delegate",
        "For high impact systems only",
    ] {
        assert!(patches.contains(statement), "{statement}: {patches}");
    }
}

#[trace("FR-049-AC-2")]
#[test]
fn utility_and_supplier_profiles_keep_client_decisions_explicit() {
    let profile = profile();
    assert_eq!(
        profile["schemaVersion"].as_str(),
        Some("submission-profile-v1")
    );
    assert_eq!(profile["name"].as_str(), Some("nerc-cip-software-2026"));
    let sections = profile["sections"].as_sequence().expect("sections");
    assert_eq!(sections.len(), 5);
    let mut titles = BTreeMap::new();
    for section in sections {
        titles.insert(
            section["id"].as_str().expect("section id"),
            section["title"].as_str().expect("section title"),
        );
        assert!(section["clientProvided"].as_sequence().is_some());
        assert!(!section["clientProvided"].as_sequence().unwrap().is_empty());
    }
    assert!(titles.contains_key("supply-chain"));
    assert!(titles.contains_key("incident-reporting"));
    let supply_chain = sections
        .iter()
        .find(|section| section["id"].as_str() == Some("supply-chain"))
        .expect("supply-chain section");
    let supplied: Vec<_> = supply_chain["clientProvided"]
        .as_sequence()
        .expect("client-provided supply-chain items")
        .iter()
        .map(|item| item["id"].as_str().expect("client item id"))
        .collect();
    assert!(supplied.contains(&"utility-supply-chain-plan"));
    let supplier_input = sections
        .iter()
        .find(|section| section["id"].as_str() == Some("supplier-product-input"))
        .expect("supplier evidence-only section");
    assert!(
        matches!(supplier_input, Yaml::Mapping(mapping) if mapping.keys().all(|key| key.as_str() != Some("clauses"))),
        "supplier evidence section has no legal clause references"
    );
    let supplier_items: Vec<_> = supplier_input["clientProvided"]
        .as_sequence()
        .expect("supplier client-provided items")
        .iter()
        .map(|item| item["id"].as_str().expect("supplier client item id"))
        .collect();
    for expected in [
        "supplier-product-evidence",
        "supplier-signed-release-evidence",
        "supplier-sbom-and-vulnerability-findings",
    ] {
        assert!(supplier_items.contains(&expected));
    }
}
