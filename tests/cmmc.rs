//! The CMMC Level 2 clause set and report profile (FR-069).

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use ix_trace_rs::trace;
use saphyr::{LoadableYamlNode, Yaml};
use serde_json::{Value, json};
use support::consumer::package_consumer;
use support::{quire, root, scratch};

const MODULE: &str = "spec_objects_security";
const NAME: &str = "dod-cmmc-level-2";
const DEVELOPMENT: &str = "Development evidence: ";
const OTHER: &str = "Other evidence: ";
const IMPLEMENTATION: &str = "implementation-evidence";
const OTHER_SYSTEMS: &str = "other-systems-evidence";

/// The practices that depend on something an assessment scope can lack.
const CONDITIONAL: [(&str, &[&str]); 10] = [
    ("alternate-work-sites", &["PE.L2-3.10.6"]),
    ("collaborative-devices", &["SC.L2-3.13.12"]),
    ("media-transport", &["MP.L2-3.8.5", "MP.L2-3.8.6"]),
    ("mobile-devices", &["AC.L2-3.1.18", "AC.L2-3.1.19"]),
    ("nonlocal-maintenance", &["MA.L2-3.7.5"]),
    ("off-site-maintenance", &["MA.L2-3.7.3"]),
    ("public-systems", &["AC.L2-3.1.22", "SC.L2-3.13.5"]),
    (
        "remote-access",
        &[
            "AC.L2-3.1.12",
            "AC.L2-3.1.13",
            "AC.L2-3.1.14",
            "AC.L2-3.1.15",
            "SC.L2-3.13.7",
        ],
    ),
    ("voip", &["SC.L2-3.13.14"]),
    ("wireless-access", &["AC.L2-3.1.16", "AC.L2-3.1.17"]),
];

fn text(path: &str) -> String {
    let file = root().join(MODULE).join(path);
    fs::read_to_string(&file).unwrap_or_else(|error| panic!("{}: {error}", file.display()))
}

fn set(name: &str) -> Value {
    serde_json::from_str(&text(&format!("clauses/{name}.json"))).expect("clause set JSON")
}

fn yaml(text: &str) -> Yaml<'static> {
    let docs = Yaml::load_from_str(text).expect("valid YAML");
    docs.into_iter().next().expect("one YAML document")
}

fn clauses(set: &Value) -> &[Value] {
    set["clauses"].as_array().expect("clauses")
}

fn id(clause: &Value) -> &str {
    clause["id"].as_str().expect("clause id")
}

fn source_ids() -> BTreeSet<String> {
    let file = root().join(format!("tests/data/clause-source-ids/{NAME}.txt"));
    fs::read_to_string(file)
        .expect("source ids")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(str::to_owned)
        .collect()
}

fn success(output: Output, action: &str) -> Vec<u8> {
    assert!(
        output.status.success(),
        "{action}: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output.stdout
}

/// A module that holds only the CMMC clause set and its two profiles.
fn module(name: &str) -> PathBuf {
    let dir = scratch(name);
    for path in ["clauses", "profiles", "submissions"] {
        fs::create_dir_all(dir.join(path)).expect("module directory");
    }
    for path in [
        format!("clauses/{NAME}.json"),
        format!("profiles/{NAME}.yaml"),
        format!("submissions/{NAME}.yaml"),
    ] {
        fs::write(dir.join(&path), text(&path)).expect("module file");
    }
    fs::write(
        dir.join("manifest.yaml"),
        format!(
            "manifest_version: 1.0.0\nname: cmmc-fixture\nversion: 0.0.1\nclause_sets:\n- clauses/{NAME}.json\n"
        ),
    )
    .expect("manifest");
    dir
}

/// The binding report of the set for a context.
fn evaluate(module: &Path, context: &BTreeMap<String, String>) -> Value {
    let mut command = Command::new(quire());
    command
        .args(["clauses", "evaluate", "--module"])
        .arg(module);
    command.args(["--authority", "dod", "--set", "cmmc-level-2"]);
    command.args(["--version", "2024-12-16", "--json"]);
    for (dimension, value) in context {
        command.args(["--context", &format!("{dimension}={value}")]);
    }
    let output = command.output().expect("quire runs; see `make modules`");
    serde_json::from_slice(&success(output, "clauses evaluate")).expect("binding report")
}

fn with_outcome(report: &Value, outcome: &str) -> BTreeSet<String> {
    let clauses = report["clauses"].as_array().expect("clauses");
    clauses
        .iter()
        .filter(|clause| clause["outcome"] == outcome)
        .map(|clause| clause["clauseId"].as_str().expect("clause id").to_owned())
        .collect()
}

/// The context that the source profile gives.
fn default_context() -> BTreeMap<String, String> {
    let profile = yaml(&text(&format!("profiles/{NAME}.yaml")));
    profile["context"]
        .as_mapping()
        .expect("context")
        .iter()
        .map(|(dimension, value)| {
            let string = |node: &Yaml<'_>| node.as_str().expect("context string").to_owned();
            (string(dimension), string(value))
        })
        .collect()
}

#[trace("FR-069-AC-1")]
#[test]
fn the_set_holds_each_requirement_with_its_domain_and_an_own_summary() {
    let set = set(NAME);
    let ids: BTreeSet<String> = clauses(&set).iter().map(|c| id(c).to_owned()).collect();
    assert_eq!(clauses(&set).len(), 110);
    assert_eq!(ids, source_ids());
    for clause in clauses(&set) {
        let id = id(clause);
        let domain = id.split_once(".L2-").expect("id form").0.to_lowercase();
        assert_eq!(clause["force"], "mandatory", "{id}");
        assert_eq!(clause["subjects"], json!([domain]), "{id}");
        assert!(clause.get("text").is_none(), "{id} has text");
        let title = clause["title"].as_str().expect("title");
        assert!((1..=60).contains(&title.chars().count()), "{id}: {title}");
    }
}

#[trace("FR-069-AC-2")]
#[test]
fn a_practice_leaves_the_report_only_when_the_scope_lacks_its_subject() {
    let module = module("cmmc-applicability");
    let present = default_context();
    let dimensions: BTreeSet<&str> = present.keys().map(String::as_str).collect();
    assert_eq!(
        dimensions,
        CONDITIONAL.iter().map(|(name, _)| *name).collect()
    );
    let all = evaluate(&module, &present);
    assert_eq!(with_outcome(&all, "binding"), source_ids());

    let mut conditional = BTreeSet::new();
    for (dimension, practices) in CONDITIONAL {
        let practices: BTreeSet<String> = practices.iter().map(|id| (*id).to_owned()).collect();
        let mut context = present.clone();
        context.insert(dimension.to_owned(), "absent".to_owned());
        let report = evaluate(&module, &context);
        assert_eq!(
            with_outcome(&report, "not_binding"),
            practices,
            "{dimension}"
        );
        assert_eq!(
            with_outcome(&report, "binding").len(),
            110 - practices.len()
        );
        conditional.extend(practices);
    }
    let none = evaluate(&module, &BTreeMap::new());
    assert_eq!(with_outcome(&none, "unresolved"), conditional);
}

#[trace("FR-069-AC-3")]
#[test]
fn every_practice_relates_to_the_shipped_controls_by_an_own_mapping() {
    let set = set(NAME);
    let controls = self::set("nist-sp800-53-5.2.0");
    let controls: BTreeSet<&str> = clauses(&controls).iter().map(id).collect();
    let mut related = BTreeSet::new();
    let mut pairs = BTreeSet::new();
    for entry in set["crosswalks"].as_array().expect("crosswalks") {
        let practice = entry["sourceClause"].as_str().expect("source clause");
        let control = entry["target"]["clause"].as_str().expect("target clause");
        assert_eq!(
            entry["target"]["set"],
            json!({"authority": "nist", "id": "sp800-53", "version": "5.2.0"})
        );
        assert!(controls.contains(control), "{practice}: {control}");
        assert!(pairs.insert((practice, control)), "{practice}: {control}");
        let relation = entry["relation"].as_str().expect("relation");
        assert!(
            ["partial", "informative"].contains(&relation),
            "{practice}: {relation}"
        );
        let rationale = entry["rationale"].as_str().expect("rationale");
        assert!(
            rationale.starts_with("Own mapping of this module, not a mapping by NIST or the DoD."),
            "{practice}: {rationale}"
        );
        related.insert(practice.to_owned());
    }
    assert_eq!(related, source_ids());
}

/// What is wrong with the split of the practices over the two kinds of section.
fn split_findings(profile: &Yaml<'_>, set: &Value) -> Vec<String> {
    let from_development: BTreeSet<&str> = clauses(set)
        .iter()
        .filter(|clause| clause["expectedOutputs"] == json!([IMPLEMENTATION, OTHER_SYSTEMS]))
        .map(id)
        .collect();
    let count = |section: &Yaml<'_>, key: &str| {
        section
            .as_mapping_get(key)
            .and_then(Yaml::as_sequence)
            .map_or(0, Vec::len)
    };
    let mut findings = Vec::new();
    for section in profile["sections"].as_sequence().expect("sections") {
        let name = section["id"].as_str().expect("section id");
        let title = section["title"].as_str().expect("section title");
        if count(section, "clientProvided") == 0 {
            findings.push(format!("{name}: no item of the supplier"));
        }
        let Some(references) = section
            .as_mapping_get("clauses")
            .and_then(Yaml::as_sequence)
        else {
            continue;
        };
        let development = title.starts_with(DEVELOPMENT);
        if !development && !title.starts_with(OTHER) {
            findings.push(format!("{name}: neither kind of evidence"));
        }
        // `incidents` lists the recorded incidents (FR-066). It is no development
        // record that supports a practice.
        let records = section
            .as_mapping_get("documents")
            .and_then(Yaml::as_sequence)
            .into_iter()
            .flatten()
            .filter(|kind| kind.as_str() != Some("incidents"))
            .count();
        if development != (records > 0) {
            findings.push(format!("{name}: documents do not fit the title"));
        }
        for practice in references
            .iter()
            .flat_map(|reference| reference["ids"].as_sequence().expect("ids"))
        {
            let practice = practice.as_str().expect("practice id");
            if development != from_development.contains(practice) {
                findings.push(format!("{name}: {practice} expects the other kind"));
            }
        }
    }
    findings
}

#[trace("FR-069-AC-4")]
#[test]
fn the_profile_separates_development_evidence_from_other_evidence() {
    let set = set(NAME);
    let profile = text(&format!("submissions/{NAME}.yaml"));
    assert_eq!(split_findings(&yaml(&profile), &set), Vec::<String>::new());

    let moved = profile
        .replace("          - AC.L2-3.1.1\n", "")
        .replace("          - AT.L2-3.2.1\n", "          - AC.L2-3.1.1\n");
    assert_ne!(moved, profile);
    assert_eq!(
        split_findings(&yaml(&moved), &set),
        ["training: AC.L2-3.1.1 expects the other kind"]
    );
    for (output, entry) in set["outputCatalog"].as_object().expect("catalog") {
        let producers = entry["producers"].as_array().expect("producers");
        assert_eq!(producers, &[json!("customer-artifact")], "{output}");
    }
    for clause in clauses(&set) {
        let outputs = clause["expectedOutputs"].as_array().expect("outputs");
        assert_eq!(
            outputs.contains(&json!(IMPLEMENTATION)),
            outputs.contains(&json!(OTHER_SYSTEMS)),
            "{}",
            id(clause)
        );
    }
}

#[trace("FR-069-AC-5")]
#[test]
fn the_profile_gives_no_score_and_leaves_certification_to_the_assessor() {
    let submission = text(&format!("submissions/{NAME}.yaml"));
    let profile = yaml(&submission);
    let description = profile["description"].as_str().expect("description");
    for statement in [
        "gives no score and is no assessment",
        "Only an authorized assessor, a CMMC third-party assessment organization (C3PAO), gives a Level 2 certification",
        "is an own mapping of the module that ships this profile, not a mapping by NIST or the DoD",
        "No test run and no scan closes a practice by itself",
        "The word attested in the matrix means only that a recorded customer artifact is linked, and its content is not judged",
    ] {
        assert!(description.contains(statement), "missing: {statement}");
    }
    let source = text(&format!("profiles/{NAME}.yaml"));
    for text in [submission, source] {
        let text = text.to_lowercase();
        for claim in [
            "is met",
            "are met",
            "is compliant",
            "in compliance",
            "is certified",
        ] {
            assert!(!text.contains(claim), "claims: {claim}");
        }
    }
}

/// The practices and their controls, as `docs/cmmc-level-2.md` lists them.
fn documented_mapping() -> BTreeMap<String, [BTreeSet<String>; 2]> {
    let page = fs::read_to_string(root().join("docs/cmmc-level-2.md")).expect("docs page");
    let table = page
        .split_once("\n| Practice | Summary |")
        .expect("mapping table")
        .1;
    let controls = |cell: &str| {
        cell.split(", ")
            .filter(|control| *control != "none")
            .map(|control| control.trim_matches('`').to_owned())
            .collect()
    };
    table
        .lines()
        .skip(2)
        .map(|line| {
            let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
            let [practice, _, partial, informative] = cells[..] else {
                panic!("four cells: {line}");
            };
            let practice = practice.trim_matches('`').to_owned();
            (practice, [controls(partial), controls(informative)])
        })
        .collect()
}

#[trace("FR-069-AC-3")]
#[test]
fn the_page_lists_the_mapping_of_the_set() {
    let set = set(NAME);
    let mut mapping: BTreeMap<String, [BTreeSet<String>; 2]> = BTreeMap::new();
    for entry in set["crosswalks"].as_array().expect("crosswalks") {
        let practice = entry["sourceClause"].as_str().expect("source clause");
        let control = entry["target"]["clause"].as_str().expect("target clause");
        let column = usize::from(entry["relation"] == "informative");
        mapping.entry(practice.to_owned()).or_default()[column].insert(control.to_owned());
    }
    assert_eq!(documented_mapping(), mapping);
}

struct Tools {
    quoin: PathBuf,
    consumer: PathBuf,
    home: PathBuf,
    repo: PathBuf,
}

impl Tools {
    fn run(&self, program: &Path, args: &[&str]) -> Output {
        Command::new(program)
            .args(args)
            .current_dir(&self.repo)
            .env("IX_HOME", &self.home)
            .output()
            .unwrap_or_else(|error| panic!("{}: {error}", program.display()))
    }

    /// Run the pinned Quoin in the example repository: it installs modules and
    /// records evidence.
    fn quoin(&self, args: &[&str]) -> Output {
        self.run(&self.quoin, args)
    }

    /// Run the package consumer in the example repository.
    fn consumer(&self, args: &[&str]) -> Output {
        self.run(&self.consumer, args)
    }
}

/// An example repository without wireless access that has a separation of duties
/// record.
fn example_repository(work: &Path) -> Tools {
    let tools = Tools {
        quoin: root().join("tools/node_modules/.bin/quoin"),
        consumer: package_consumer(),
        home: work.join("home"),
        repo: work.join("repo"),
    };
    fs::create_dir_all(&tools.home).expect("home");
    fs::create_dir_all(tools.repo.join(".ix")).expect("repository");
    fs::write(
        tools.repo.join(".ix/source-profile.yaml"),
        format!("profile: {NAME}\ncontext:\n  wireless-access: absent\n"),
    )
    .expect("profile selection");
    fs::write(
        tools.repo.join("duties.json"),
        r#"{"artifactId":"duties-1","title":"Separation of duties","location":"offline://duties/1","suppliedBy":"Synthetic supplier","suppliedAt":"2026-12-01T00:00:00Z"}"#,
    )
    .expect("artifact");
    fs::write(
        tools.repo.join("facts.json"),
        json!([{
            "kind": "direct",
            "clauseId": "AC.L2-3.1.4",
            "evidenceRefs": ["evidence://customer-artifacts/duties-1"],
            "attestation": {
                "attestedBy": "synthetic-owner",
                "authority": "security-lead",
                "attestedAt": "2026-12-01T00:00:00Z",
                "expiresAt": "2027-12-01T00:00:00Z"
            }
        }])
        .to_string(),
    )
    .expect("facts");
    let git = Command::new("git")
        .args(["init", "-q"])
        .current_dir(&tools.repo)
        .output()
        .expect("git runs");
    success(git, "git init");
    tools
}

/// The matrix rows by practice, as their cells.
fn matrix_rows(matrix: &str) -> BTreeMap<String, Vec<String>> {
    matrix
        .lines()
        .filter(|line| line.contains(".L2-3."))
        .filter_map(|line| line.strip_prefix("| "))
        .map(|line| {
            let cells: Vec<String> = line.split(" | ").map(str::to_owned).collect();
            (cells[0].clone(), cells)
        })
        .collect()
}

#[trace("FR-069-AC-6")]
#[test]
#[ignore = "needs PACKAGE_CONSUMER; run `make consumer-acceptance`"]
fn the_package_shows_a_covered_an_open_and_a_not_applicable_practice() {
    let work = scratch("cmmc-package");
    let tools = example_repository(&work);
    let module = module("cmmc-package-module");
    let install = format!("path:{}", module.display());
    success(tools.quoin(&["module", "install", &install]), "install");
    let applicability = success(
        tools.consumer(&["profile", "evaluate", "--out-dir", "binding"]),
        "profile evaluate",
    );
    fs::write(tools.repo.join("applicability.json"), applicability).expect("applicability");
    let binding = "binding/01-cmmc-level-2.json";
    success(
        tools.quoin(&[
            "evidence",
            "record-customer-artifact",
            "--repo",
            ".",
            "--artifact",
            "duties.json",
        ]),
        "record artifact",
    );
    success(
        tools.consumer(&[
            "evidence",
            "record-discharge",
            "--repo",
            ".",
            "--binding",
            binding,
            "--facts",
            "facts.json",
        ]),
        "record evidence",
    );
    let modules = support::module_args();
    let mut args = vec![
        "generate",
        "--submission",
        NAME,
        "--version",
        "1.0",
        "--clause-binding",
        binding,
        "--applicability",
        "applicability.json",
        "--as-of",
        "2026-12-15T00:00:00Z",
    ];
    args.extend(modules.iter().map(String::as_str));
    let output = tools.consumer(&args);
    assert_eq!(
        output.status.code(),
        Some(1),
        "the example lacks evidence: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let read = |name: &str| fs::read_to_string(tools.repo.join("dossier").join(name)).expect(name);
    let rows = matrix_rows(&read("DOS-RMM.md"));
    let practices: BTreeSet<String> = rows.keys().cloned().collect();
    assert_eq!(practices, source_ids());
    let holds = |practice: &str, cell: &str| {
        assert!(
            rows[practice].iter().any(|value| value.contains(cell)),
            "{practice}: {cell}: {:?}",
            rows[practice]
        );
    };
    holds("AC.L2-3.1.4", "attested");
    holds("AC.L2-3.1.4", "its content is not judged");
    holds("AC.L2-3.1.4", "evidence://customer-artifacts/duties-1");
    holds("AC.L2-3.1.1", "undischarged");
    holds("AC.L2-3.1.16", "not_applicable");
    holds("AC.L2-3.1.16", "Not applicable per binding derivation");

    let package = read("DOS-PKG.md");
    for statement in [
        "gives no score and is no assessment",
        "Only an authorized assessor",
        "108 of the 108 binding clauses of this pack are in a section",
        "practice-state: assessment-scope is not confirmed",
        "practice-state: not-applicable-reasons is not confirmed",
    ] {
        assert!(package.contains(statement), "missing: {statement}");
    }
}
/// The result of the package consumer's discharge when every practice of the set names one
/// piece of evidence. A fact of a practice with more than one expected output names that
/// evidence in `evidenceFor` for the first `named` of them.
fn discharge_each_practice(tools: &Tools, reference: &str, named: usize) -> Value {
    let set = set(NAME);
    let facts: Vec<Value> = clauses(&set)
        .iter()
        .map(|clause| {
            let mut fact = json!({
                "kind": "direct",
                "clauseId": id(clause),
                "evidenceRefs": [reference],
                "attestation": {
                    "attestedBy": "synthetic-owner",
                    "authority": "security-lead",
                    "attestedAt": "2026-12-01T00:00:00Z",
                    "expiresAt": "2027-12-01T00:00:00Z"
                }
            });
            let outputs = clause["expectedOutputs"].as_array().expect("outputs");
            if named > 0 && outputs.len() > 1 {
                fact["evidenceFor"] = outputs
                    .iter()
                    .take(named)
                    .map(|output| {
                        let output = output.as_str().expect("output name");
                        (output.to_owned(), json!([reference]))
                    })
                    .collect::<serde_json::Map<_, _>>()
                    .into();
            }
            fact
        })
        .collect();
    fs::write(tools.repo.join("each.json"), json!(facts).to_string()).expect("facts");
    let output = tools.consumer(&[
        "discharge",
        "--binding",
        "binding.json",
        "--repo",
        ".",
        "--facts",
        "each.json",
        "--as-of",
        "2026-12-15T00:00:00Z",
        "--json",
    ]);
    serde_json::from_slice(&success(output, "discharge")).expect("discharge JSON")
}

/// The practices that the discharge result lists under `state`.
fn listed<'a>(result: &'a Value, state: &str) -> impl Iterator<Item = &'a Value> {
    result["binding"][state].as_array().into_iter().flatten()
}

#[trace("FR-069-AC-7")]
#[test]
#[ignore = "needs PACKAGE_CONSUMER; run `make consumer-acceptance`"]
fn no_test_run_and_no_scan_alone_closes_a_practice() {
    let work = scratch("cmmc-lone-evidence");
    let tools = example_repository(&work);
    let module = module("cmmc-lone-evidence-module");
    let install = format!("path:{}", module.display());
    success(tools.quoin(&["module", "install", &install]), "install");
    let binding = evaluate(&module, &default_context());
    fs::write(tools.repo.join("binding.json"), binding.to_string()).expect("binding");
    success(
        tools.quoin(&[
            "evidence",
            "record-customer-artifact",
            "--repo",
            ".",
            "--artifact",
            "duties.json",
        ]),
        "record artifact",
    );
    let runs = tools.repo.join("spec/evidence/runs/SUITE-1");
    fs::create_dir_all(&runs).expect("run directory");
    let run = json!({
        "schemaVersion": 1,
        "suite": "SUITE-1",
        "tool": "fixture-runner 1.0.0",
        "evidenceKind": "Unit",
        "timestamp": "2026-12-01T00:00:00Z",
        "entries": [{"symbol": "fixture::checks::one", "outcome": "pass"}]
    });
    fs::write(runs.join("pass.json"), run.to_string()).expect("run record");
    let scans = tools.repo.join("spec/evidence/scans/SUITE-1");
    fs::create_dir_all(&scans).expect("scan directory");
    fs::write(scans.join("scan.json"), "{}").expect("scan record");

    for reference in [
        "evidence://runs/SUITE-1/pass",
        "evidence://scans/SUITE-1/scan",
    ] {
        let result = discharge_each_practice(&tools, reference, 0);
        let refused: BTreeSet<String> = listed(&result, "open")
            .filter(|entry| {
                let reason = entry["reason"].as_str().unwrap_or_default();
                reason.contains("kind-not-expected")
            })
            .map(|entry| entry["clauseId"].as_str().expect("clause id").to_owned())
            .collect();
        let accepted: Vec<String> = source_ids().difference(&refused).cloned().collect();
        assert!(accepted.is_empty(), "{reference} closes {accepted:?}");
    }
    // A recorded customer artifact closes every practice, once it is named for each output.
    let artifact = "evidence://customer-artifacts/duties-1";
    let unnamed = discharge_each_practice(&tools, artifact, 0);
    assert_eq!(listed(&unnamed, "open").count(), 48, "{unnamed}");
    // Naming it for only one of the two outputs leaves the practice open.
    let one = discharge_each_practice(&tools, artifact, 1);
    assert_eq!(listed(&one, "open").count(), 48, "{one}");
    assert!(
        listed(&one, "open").all(|entry| entry["reason"]
            .as_str()
            .is_some_and(|reason| reason.contains("other-systems-evidence"))),
        "{one}"
    );
    let result = discharge_each_practice(&tools, artifact, 2);
    assert_eq!(listed(&result, "attested").count(), 110, "{result}");
}
