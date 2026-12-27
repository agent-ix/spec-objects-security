//! Reader profiles for enterprise audit and regulatory evidence packages.

use ix_trace_rs::trace;
use saphyr::{LoadableYamlNode, Yaml};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

mod support;

use support::consumer::{engineering_assurance, mmdr, package_consumer, pandoc};
use support::docx;

const ROOT: &str = "spec_objects_security/submissions";
const KNOWN_DOCUMENTS: &[&str] = &[
    "architecture",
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
    "rmm",
];

fn profile(name: &str) -> Yaml<'static> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(ROOT)
        .join(format!("{name}.yaml"));
    parse(&fs::read_to_string(path).expect("profile file"))
}

fn parse(text: &str) -> Yaml<'static> {
    let docs = Yaml::load_from_str(text).expect("valid YAML");
    assert_eq!(docs.len(), 1, "one profile document");
    docs.into_iter().next().unwrap()
}

/// The members of an optional sequence. None when the key is missing.
fn members<'a, 'input>(
    node: &'a Yaml<'input>,
    key: &str,
) -> impl Iterator<Item = &'a Yaml<'input>> {
    node.as_mapping_get(key)
        .and_then(Yaml::as_sequence)
        .into_iter()
        .flatten()
}

fn ids(section: &Yaml, key: &str) -> BTreeSet<String> {
    members(section, key)
        .map(|item| {
            item.as_str()
                .or_else(|| item["id"].as_str())
                .expect("string item or item id")
                .to_owned()
        })
        .collect()
}

fn section<'a>(profile: &'a Yaml<'static>, id: &str) -> &'a Yaml<'static> {
    profile["sections"]
        .as_sequence()
        .expect("sections")
        .iter()
        .find(|item| item["id"].as_str() == Some(id))
        .unwrap_or_else(|| panic!("missing section {id}"))
}

/// A section id, its documents and its client inputs.
type SectionExpectation<'a> = (&'a str, &'a [&'a str], &'a [&'a str]);

#[trace(
    "FR-052-AC-1",
    "FR-052-AC-2",
    "FR-052-AC-3",
    "FR-052-AC-4",
    "FR-052-AC-6"
)]
#[test]
fn enterprise_profiles_have_exact_reader_sections_documents_and_client_inputs() {
    let expectations: [(&str, &[SectionExpectation<'_>]); 3] = [
        (
            "sox-itgc-audit-period",
            &[
                (
                    "control-population",
                    &["security-controls"],
                    &["control-period-and-scope"],
                ),
                (
                    "samples-and-operation",
                    &["security-controls", "verification-report"],
                    &["sample-selection-and-evidence"],
                ),
                (
                    "deficiencies-and-fixes",
                    &["anomalies", "incidents", "release-record"],
                    &["deficiency-register-and-remediation"],
                ),
            ],
        ),
        (
            "soc2-iso27001-audit-period",
            &[
                (
                    "audit-boundary",
                    &["architecture", "security-controls"],
                    &[
                        "audit-period-and-system-boundary",
                        "external-audit-material",
                    ],
                ),
                ("clause-state", &["rmm"], &[]),
                (
                    "change-management",
                    &["release-record", "verification-report", "anomalies"],
                    &["change-population-and-exceptions"],
                ),
                (
                    "secure-development",
                    &[
                        "srs",
                        "architecture",
                        "threat-model",
                        "security-controls",
                        "verification-report",
                        "soup",
                        "vulnerability-management-plan",
                        "release-record",
                    ],
                    &["secure-development-practices"],
                ),
                (
                    "findings-and-remediation",
                    &["anomalies", "incidents", "release-record"],
                    &["audit-findings-and-management-response"],
                ),
            ],
        ),
        (
            "dora-ict-change-management",
            &[
                (
                    "change-governance",
                    &["security-controls"],
                    &["ict-change-policy-and-period"],
                ),
                (
                    "implementation-and-release",
                    &["release-record", "verification-report", "anomalies"],
                    &["change-implementation-records"],
                ),
                (
                    "operational-risk-and-follow-up",
                    &[
                        "threat-model",
                        "risk-management",
                        "risk-management-plan",
                        "incidents",
                    ],
                    &["ict-risk-and-resilience-context"],
                ),
            ],
        ),
    ];

    for (name, expected_sections) in expectations {
        let doc = profile(name);
        assert_eq!(doc["schemaVersion"].as_str(), Some("submission-profile-v1"));
        assert_eq!(doc["name"].as_str(), Some(name));
        let actual_ids: Vec<_> = doc["sections"]
            .as_sequence()
            .expect("sections")
            .iter()
            .map(|item| item["id"].as_str().expect("section id"))
            .collect();
        assert_eq!(
            actual_ids,
            expected_sections
                .iter()
                .map(|(id, _, _)| *id)
                .collect::<Vec<_>>()
        );
        for (id, expected_documents, expected_client) in expected_sections {
            let row = section(&doc, id);
            assert_eq!(
                ids(row, "documents"),
                expected_documents.iter().map(|v| (*v).to_owned()).collect()
            );
            assert_eq!(
                ids(row, "clientProvided"),
                expected_client.iter().map(|v| (*v).to_owned()).collect()
            );
            assert!(
                expected_documents
                    .iter()
                    .all(|kind| KNOWN_DOCUMENTS.contains(kind))
            );
            assert!(
                row.as_mapping()
                    .and_then(|map| map.get(&Yaml::value_from_str("clauses")))
                    .is_none(),
                "enterprise reader layouts do not claim a legal clause set"
            );
        }
    }
}

/// One clause set: its file name and its authority, id and version.
type LegalSet = (&'static str, [&'static str; 3]);

/// The shipped files of the module that describe legal clause sets.
struct LegalProfile {
    /// The file name of the submission profile and of the source profile.
    name: &'static str,
    /// The clause sets of the profile, in the order of the source profile.
    sets: &'static [LegalSet],
}

const LEGAL_PROFILES: [LegalProfile; 5] = [
    LegalProfile {
        name: "dod-cmmc-level-2",
        sets: &[("dod-cmmc-level-2", ["dod", "cmmc-level-2", "2024-12-16"])],
    },
    LegalProfile {
        name: "eu-cra-2024-2847",
        sets: &[(
            "eu-cra-2024-2847",
            ["eu", "cra-2024-2847", "2024-11-20-data2"],
        )],
    },
    LegalProfile {
        name: "nis2-2024-2690",
        sets: &[(
            "nis2-2024-2690",
            ["eu", "nis2-2024-2690", "2024-10-17-data2"],
        )],
    },
    LegalProfile {
        name: "nerc-cip-software-2026",
        sets: &[
            (
                "nerc-cip-software-2026",
                ["nerc", "cip-software", "2026-12-23-data2"],
            ),
            (
                "nerc-cip-access-logging-2026",
                ["nerc", "cip-access-logging", "2026-12-23"],
            ),
        ],
    },
    LegalProfile {
        name: "nerc-cip-recovery-6",
        sets: &[("nerc-cip-recovery-6", ["nerc", "cip-009-recovery", "6"])],
    },
];

fn module_text(path: &str) -> String {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("spec_objects_security")
        .join(path);
    fs::read_to_string(&file).unwrap_or_else(|error| panic!("{}: {error}", file.display()))
}

fn clause_set(name: &str) -> serde_json::Value {
    serde_json::from_str(&module_text(&format!("clauses/{name}.json"))).expect("clause set JSON")
}

/// `authority/id@version` of a clause set, from the set itself.
fn set_key(set: &serde_json::Value) -> String {
    let [authority, id, version] =
        ["authority", "id", "version"].map(|key| set[key].as_str().expect("clause set key"));
    format!("{authority}/{id}@{version}")
}

/// `authority/id@version` of a reference to a clause set in a profile.
fn reference_key(reference: &Yaml<'_>) -> String {
    let [authority, id, version] = ["authority", "id", "version"]
        .map(|key| reference[key].as_str().expect("clause set reference"));
    format!("{authority}/{id}@{version}")
}

/// Every difference between the clauses of the sets and the clauses that a
/// submission profile references. Empty when each clause of each exact set
/// version is referenced once.
fn coverage_findings(submission: &Yaml<'_>, sets: &[serde_json::Value]) -> Vec<String> {
    let keys: Vec<String> = sets.iter().map(set_key).collect();
    let clauses: BTreeSet<&str> = sets
        .iter()
        .flat_map(|set| set["clauses"].as_array().expect("clauses"))
        .map(|clause| clause["id"].as_str().expect("clause id"))
        .collect();
    let mut referenced = BTreeSet::new();
    let mut findings = Vec::new();
    for section in submission["sections"].as_sequence().expect("sections") {
        for reference in members(section, "clauses") {
            let named = reference_key(&reference["set"]);
            if !keys.contains(&named) {
                findings.push(format!("names {named}, not {}", keys.join(" or ")));
            }
            for id in reference["ids"].as_sequence().expect("clause ids") {
                let id = id.as_str().expect("clause id");
                if !referenced.insert(id) {
                    findings.push(format!("references {id} twice"));
                }
            }
        }
    }
    findings.extend(
        clauses
            .difference(&referenced)
            .map(|id| format!("does not reference {id}")),
    );
    findings.extend(
        referenced
            .difference(&clauses)
            .map(|id| format!("references {id}, which is no clause")),
    );
    findings
}

/// Every difference between the clause sets that a source profile selects and
/// the sets.
fn selection_findings(source: &Yaml<'_>, sets: &[serde_json::Value]) -> Vec<String> {
    let selected: Vec<_> = source["clauseSets"]
        .as_sequence()
        .expect("clauseSets")
        .iter()
        .map(reference_key)
        .collect();
    let keys: Vec<String> = sets.iter().map(set_key).collect();
    if selected == keys {
        Vec::new()
    } else {
        vec![format!("selects {selected:?}, not {keys:?}")]
    }
}

#[trace("FR-041-AC-1", "FR-049-AC-5", "FR-069-AC-4")]
#[test]
fn legal_profiles_keep_exact_clause_set_identity_and_complete_unique_clause_coverage() {
    for LegalProfile { name, sets } in LEGAL_PROFILES {
        let sets: Vec<_> = sets
            .iter()
            .map(|(file, [authority, id, version])| {
                let set = clause_set(file);
                assert_eq!(set_key(&set), format!("{authority}/{id}@{version}"));
                set
            })
            .collect();
        assert_eq!(
            coverage_findings(&profile(name), &sets),
            Vec::<String>::new(),
            "submission profile {name}"
        );
        let source = parse(&module_text(&format!("profiles/{name}.yaml")));
        assert_eq!(
            selection_findings(&source, &sets),
            Vec::<String>::new(),
            "source profile {name}"
        );
    }
}

/// `text` with every `from` replaced. Fails when the text has no `from`.
fn altered(text: &str, from: &str, to: &str) -> Yaml<'static> {
    assert!(text.contains(from), "nothing to change: {from}");
    parse(&text.replace(from, to))
}

#[trace("FR-049-AC-5")]
#[test]
fn nerc_profiles_with_a_missing_clause_or_an_old_version_are_found() {
    let name = "nerc-cip-software-2026";
    let sets = [clause_set(name), clause_set("nerc-cip-access-logging-2026")];
    let submission = module_text(&format!("submissions/{name}.yaml"));
    let source = module_text(&format!("profiles/{name}.yaml"));
    let keys = "nerc/cip-software@2026-12-23-data2 or nerc/cip-access-logging@2026-12-23";
    let old = format!("names nerc/cip-software@2026-12-21, not {keys}");

    assert_eq!(
        coverage_findings(&altered(&submission, "CIP-010-4-R1.4, ", ""), &sets),
        ["does not reference CIP-010-4-R1.4"]
    );
    assert_eq!(
        coverage_findings(
            &altered(&submission, "CIP-010-4-R1.4, ", "CIP-010-4-R1.3, "),
            &sets
        ),
        [
            "references CIP-010-4-R1.3 twice",
            "does not reference CIP-010-4-R1.4"
        ]
    );
    let software = "id: cip-software, version: \"2026-12-23-data2\"";
    let older = "id: cip-software, version: \"2026-12-21\"";
    assert_eq!(
        coverage_findings(&altered(&submission, software, older), &sets),
        [old.clone(), old.clone(), old.clone(), old],
        "one finding for each section with clauses of the set"
    );
    let selected = "id: cip-software\n    version: \"2026-12-23-data2\"";
    let selected_older = "id: cip-software\n    version: \"2026-12-21\"";
    assert_eq!(
        selection_findings(&altered(&source, selected, selected_older), &sets),
        [
            r#"selects ["nerc/cip-software@2026-12-21", "nerc/cip-access-logging@2026-12-23"], not ["nerc/cip-software@2026-12-23-data2", "nerc/cip-access-logging@2026-12-23"]"#
        ]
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

fn evaluate(consumer: &Path, repo: &Path, config: &Path) -> serde_json::Value {
    let output = require_success(
        Command::new(consumer)
            .current_dir(repo)
            .args(["profile", "evaluate"])
            .arg("--config-root")
            .arg(config)
            .output()
            .expect("evaluate example source profile"),
        "source profile evaluation",
    );
    serde_json::from_slice(&output.stdout).expect("source-profile evaluation JSON")
}

fn install_modules(quoin: &Path, config: &Path, modules: &[String]) {
    let mut pairs: Vec<_> = modules
        .as_chunks::<2>()
        .0
        .iter()
        .map(|[_, path]| path.as_str())
        .collect();
    pairs.sort_by_key(
        |path| match Path::new(path).file_name().and_then(|name| name.to_str()) {
            Some("spec-artifacts-iso") => 0,
            Some("spec-artifacts-process") => 1,
            Some("spec-objects-governance") => 3,
            _ => 2,
        },
    );
    for path in pairs {
        require_success(
            Command::new(quoin)
                .args(["module", "install", "--config-root"])
                .arg(config)
                .arg(format!("path:{path}"))
                .output()
                .expect("install profile module"),
            "Quoin module install",
        );
    }
}

fn generate(
    consumer: &Path,
    repo: &Path,
    out: &Path,
    modules: &[String],
    name: &str,
    applicability: Option<&Path>,
) -> (serde_json::Value, String) {
    let mut command = Command::new(consumer);
    command
        .current_dir(repo)
        .args([
            "generate",
            "--submission",
            name,
            "--version",
            "1.0",
            "--json",
            "--out",
        ])
        .arg(out)
        .args(modules);
    if let Some(path) = applicability {
        command.args(["--applicability"]).arg(path);
    }
    let output = command.output().expect("generate example package");
    assert_eq!(
        output.status.code(),
        Some(1),
        "expected missing evidence for {name}: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("generation report JSON");
    let docs = report["documents"].as_array().expect("documents");
    let package = docs
        .iter()
        .find(|doc| doc["kind"] == "submission-package")
        .expect("DOS-PKG document");
    assert!(
        package["gaps"]
            .as_array()
            .is_some_and(|gaps| !gaps.is_empty()),
        "{name}: report needs explicit document gaps"
    );
    let body = fs::read_to_string(package["path"].as_str().expect("package path"))
        .expect("DOS-PKG output");
    (report, body)
}

#[expect(
    clippy::too_many_arguments,
    reason = "one caller, all parts of one export"
)]
fn export_docx(
    quire: &Path,
    repo: &Path,
    out: &Path,
    input: &Path,
    modules: &[String],
    name: &str,
    expected_rows: &[PackageRowExpectation<'_>],
    expected_gaps: &[(&str, &str)],
) {
    assert!(
        Command::new("git")
            .current_dir(repo)
            .args(["add", out.to_str().unwrap()])
            .status()
            .expect("stage generated dossier")
            .success()
    );
    assert!(
        Command::new("git")
            .current_dir(repo)
            .args(["commit", "-qm", "generated submission dossier"])
            .status()
            .expect("commit generated dossier")
            .success()
    );
    assert!(
        Command::new("git")
            .current_dir(repo)
            .args(["tag", "v1.0.0"])
            .status()
            .expect("tag generated dossier")
            .success()
    );
    let path = repo.join(format!("{name}.docx"));
    let mut command = Command::new(quire);
    command
        .current_dir(repo)
        .arg("export")
        .arg(input)
        .args(["--to", "docx", "--output"])
        .arg(&path)
        .args(["--source-repo"])
        .arg(repo)
        .args(["--source-rev", "HEAD", "--release", "v1.0.0", "--pandoc"])
        .arg(pandoc())
        .args(["--engineering-assurance"])
        .arg(engineering_assurance())
        .arg("--mmdr")
        .arg(mmdr())
        .args(modules);
    let result = command.output().expect("export DOCX");
    assert!(
        result.status.success(),
        "DOCX export for {name}: {}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let bytes = fs::read(&path).unwrap_or_else(|error| {
        panic!(
            "real DOCX output missing ({error}); status={} stdout={} stderr={}",
            result.status,
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        )
    });
    assert!(
        bytes.starts_with(b"PK\x03\x04"),
        "{name}: output is not a DOCX ZIP archive"
    );
    let ast = docx::read(&path);
    assert_docx_package_rows(&ast, expected_rows, expected_gaps, name);
}

type PackageRowExpectation<'a> = (&'a str, &'a str, &'a [&'a str], &'a [&'a str]);

fn assert_docx_package_rows(
    ast: &serde_json::Value,
    expected: &[PackageRowExpectation<'_>],
    expected_gaps: &[(&str, &str)],
    profile: &str,
) {
    let rows = docx::rows(ast);
    for (section_id, status, documents, client_items) in expected {
        let row = rows
            .iter()
            .find(|row| row.first().is_some_and(|id| id == section_id))
            .unwrap_or_else(|| panic!("{profile} DOCX missing section row {section_id}: {rows:?}"));
        assert!(
            row.len() >= 6,
            "{profile} {section_id} row has too few cells: {row:?}"
        );
        assert_eq!(row[2], *status, "{profile} {section_id} applicability");
        assert_eq!(
            docx::document_ids(&row[4]),
            documents.iter().map(|id| (*id).to_owned()).collect(),
            "{profile} {section_id} mapped documents"
        );
        assert_eq!(
            docx::item_ids(&row[5]),
            client_items.iter().map(|id| (*id).to_owned()).collect(),
            "{profile} {section_id} named client evidence"
        );
    }
    let actual_gaps = docx::client_gaps(ast);
    let expected_gaps: BTreeSet<_> = expected_gaps
        .iter()
        .map(|(section, item)| ((*section).to_owned(), (*item).to_owned()))
        .collect();
    assert_eq!(actual_gaps, expected_gaps, "{profile} DOCX evidence gaps");
}

fn assert_section(body: &str, id: &str, status: &str) {
    let row = body
        .lines()
        .find(|line| line.starts_with(&format!("| {id} |")))
        .unwrap_or_else(|| panic!("missing generated section {id}"));
    assert!(row.contains(&format!("| {status} |")), "{row}");
}

fn assert_client_gaps(report: &serde_json::Value, expected: &[(&str, &str)]) {
    let package = report["documents"]
        .as_array()
        .unwrap()
        .iter()
        .find(|doc| doc["kind"] == "submission-package")
        .unwrap();
    let gaps = package["gaps"].as_array().unwrap();
    let actual: BTreeSet<_> = gaps
        .iter()
        .filter(|gap| gap["gap_kind"] == "client_item_unconfirmed")
        .map(|gap| {
            let detail = gap["detail"].as_str().expect("client gap detail");
            let item_id = detail
                .split_whitespace()
                .next()
                .expect("client gap item id");
            (
                gap["subject"]
                    .as_str()
                    .expect("client gap section")
                    .to_owned(),
                item_id.to_owned(),
            )
        })
        .collect();
    let expected: BTreeSet<_> = expected
        .iter()
        .map(|(section, item)| ((*section).to_owned(), (*item).to_owned()))
        .collect();
    assert_eq!(actual, expected, "exact client evidence gaps");
}

fn stage_example(dest: &Path) {
    fs::create_dir_all(dest.join("spec")).expect("spec dir");
    support::copy_tree(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/corporate-governance"),
        &dest.join("spec"),
    );
    assert!(
        Command::new("git")
            .current_dir(dest)
            .args(["init", "-q"])
            .status()
            .expect("init example repository")
            .success()
    );
    for (key, value) in [
        ("user.name", "PLAT-2377 Test"),
        ("user.email", "plat2377-test@example.invalid"),
    ] {
        assert!(
            Command::new("git")
                .current_dir(dest)
                .args(["config", key, value])
                .status()
                .expect("configure example identity")
                .success()
        );
    }
    assert!(
        Command::new("git")
            .current_dir(dest)
            .args(["add", "spec"])
            .status()
            .expect("stage example scope")
            .success()
    );
    assert!(
        Command::new("git")
            .current_dir(dest)
            .args(["commit", "-qm", "synthetic example scope"])
            .status()
            .expect("commit example scope")
            .success()
    );
}

#[trace("FR-052-AC-5", "FR-041-AC-4", "FR-043-AC-4")]
#[test]
#[ignore = "needs PACKAGE_CONSUMER; run `make consumer-acceptance`"]
fn example_repository_generation_reports_sections_applicability_and_gaps() {
    let consumer = package_consumer();
    let modules = support::module_args_with_companions();
    let root = support::scratch("plat2377-packages");
    let config = root.join("config");
    install_modules(&support::quoin(), &config, &modules);
    let mut exports = Vec::new();

    for (name, expected_sections) in [
        (
            "sox-itgc-audit-period",
            vec![
                "control-population",
                "samples-and-operation",
                "deficiencies-and-fixes",
            ],
        ),
        (
            "soc2-iso27001-audit-period",
            vec![
                "audit-boundary",
                "clause-state",
                "change-management",
                "secure-development",
                "findings-and-remediation",
            ],
        ),
        (
            "dora-ict-change-management",
            vec![
                "change-governance",
                "implementation-and-release",
                "operational-risk-and-follow-up",
            ],
        ),
    ] {
        let repo = root.join(name);
        stage_example(&repo);
        let (report, body) = generate(&consumer, &repo, &repo.join("out"), &modules, name, None);
        for id in expected_sections {
            assert_section(&body, id, "applies");
        }
        let (expected_gaps, expected_rows) = match name {
            "sox-itgc-audit-period" => (
                vec![
                    ("control-population", "control-period-and-scope"),
                    ("samples-and-operation", "sample-selection-and-evidence"),
                    (
                        "deficiencies-and-fixes",
                        "deficiency-register-and-remediation",
                    ),
                ],
                vec![
                    (
                        "control-population",
                        "applies",
                        &["DOS-SEC"][..],
                        &["control-period-and-scope"][..],
                    ),
                    (
                        "samples-and-operation",
                        "applies",
                        &["DOS-SEC", "DOS-VR"][..],
                        &["sample-selection-and-evidence"][..],
                    ),
                    (
                        "deficiencies-and-fixes",
                        "applies",
                        &["DOS-ANOM", "DOS-INC", "DOS-REL"][..],
                        &["deficiency-register-and-remediation"][..],
                    ),
                ],
            ),
            "soc2-iso27001-audit-period" => (
                vec![
                    ("audit-boundary", "audit-period-and-system-boundary"),
                    ("audit-boundary", "external-audit-material"),
                    ("change-management", "change-population-and-exceptions"),
                    ("secure-development", "secure-development-practices"),
                    (
                        "findings-and-remediation",
                        "audit-findings-and-management-response",
                    ),
                ],
                vec![
                    (
                        "audit-boundary",
                        "applies",
                        &["DOS-ARCH", "DOS-SEC"][..],
                        &[
                            "audit-period-and-system-boundary",
                            "external-audit-material",
                        ][..],
                    ),
                    ("clause-state", "applies", &["DOS-RMM"][..], &[][..]),
                    (
                        "change-management",
                        "applies",
                        &["DOS-ANOM", "DOS-REL", "DOS-VR"][..],
                        &["change-population-and-exceptions"][..],
                    ),
                    (
                        "secure-development",
                        "applies",
                        &[
                            "DOS-ARCH", "DOS-REL", "DOS-SOUP", "DOS-SRS", "DOS-SEC", "DOS-TM",
                            "DOS-VMP", "DOS-VR",
                        ][..],
                        &["secure-development-practices"][..],
                    ),
                    (
                        "findings-and-remediation",
                        "applies",
                        &["DOS-ANOM", "DOS-INC", "DOS-REL"][..],
                        &["audit-findings-and-management-response"][..],
                    ),
                ],
            ),
            _ => (
                vec![
                    ("change-governance", "ict-change-policy-and-period"),
                    (
                        "implementation-and-release",
                        "change-implementation-records",
                    ),
                    (
                        "operational-risk-and-follow-up",
                        "ict-risk-and-resilience-context",
                    ),
                ],
                vec![
                    (
                        "change-governance",
                        "applies",
                        &["DOS-SEC"][..],
                        &["ict-change-policy-and-period"][..],
                    ),
                    (
                        "implementation-and-release",
                        "applies",
                        &["DOS-ANOM", "DOS-REL", "DOS-VR"][..],
                        &["change-implementation-records"][..],
                    ),
                    (
                        "operational-risk-and-follow-up",
                        "applies",
                        &["DOS-INC", "DOS-RISK", "DOS-RMP", "DOS-TM"][..],
                        &["ict-risk-and-resilience-context"][..],
                    ),
                ],
            ),
        };
        assert_client_gaps(&report, &expected_gaps);
        let package_path = report["documents"]
            .as_array()
            .unwrap()
            .iter()
            .find(|doc| doc["kind"] == "submission-package")
            .unwrap()["path"]
            .as_str()
            .unwrap();
        exports.push((
            name.to_owned(),
            repo,
            root.join(name).join("out"),
            PathBuf::from(package_path),
            expected_rows,
            expected_gaps,
        ));
    }

    for (name, context, included, excluded) in [
        (
            "eu-cra-2024-2847",
            "profile: eu-cra-2024-2847\ncontext:\n  cra-product-class: important-class-ii\n",
            "class-ii",
            "class-i",
        ),
        (
            "nis2-2024-2690",
            "profile: nis2-2024-2690\ncontext:\n  entity-type: essential\n  sector: cloud-computing\n",
            "cloud-significance",
            "dns-significance",
        ),
    ] {
        let repo = root.join(name);
        stage_example(&repo);
        fs::create_dir_all(repo.join(".ix")).expect("project config dir");
        fs::write(repo.join(".ix/source-profile.yaml"), context).expect("source-profile selection");
        let applicability = evaluate(&consumer, &repo, &config);
        assert_eq!(
            applicability["schemaVersion"],
            "source-profile-evaluation-v1"
        );
        let applicability_path = repo.join("applicability.json");
        fs::write(
            &applicability_path,
            serde_json::to_vec(&applicability).unwrap(),
        )
        .unwrap();
        let (report, body) = generate(
            &consumer,
            &repo,
            &repo.join("out"),
            &modules,
            name,
            Some(&applicability_path),
        );
        assert_section(&body, included, "applies");
        assert_section(&body, excluded, "does not apply");
        let (expected_gaps, expected_rows) = if name == "eu-cra-2024-2847" {
            (
                vec![
                    ("class-ii", "class-ii-route"),
                    ("ehr-route", "ehr-system-assessment"),
                    ("product-description", "product-and-user-material"),
                    ("risk-assessment", "cybersecurity-risk-assessment"),
                    ("product-security", "safeguards-and-tests"),
                    ("design", "design-and-integration-details"),
                    ("components", "component-risk-and-release-review"),
                    ("components", "machine-readable-sbom"),
                    ("vulnerability-handling", "vulnerability-handling-records"),
                    ("security-updates", "update-delivery-and-retention"),
                    ("support-period", "support-period-decision"),
                    ("production", "production-and-monitoring"),
                    ("testing", "security-test-and-review-records"),
                    ("technical-file", "technical-file-management"),
                    ("technical-file", "standards-and-solutions"),
                    ("declaration", "signed-declaration"),
                    ("conformity-assessment", "category-and-assessment"),
                    (
                        "vulnerability-reporting",
                        "actively-exploited-vulnerability-notices",
                    ),
                    ("incident-reporting", "severe-incident-notices"),
                    (
                        "corrective-action-and-authorities",
                        "corrective-action-and-authority-records",
                    ),
                    (
                        "reporting-coordination",
                        "reporting-channel-and-user-notices",
                    ),
                    ("open-source-route", "open-source-route-decision"),
                ],
                vec![
                    ("class-i", "does not apply", &[][..], &["class-i-route"][..]),
                    ("class-ii", "applies", &[][..], &["class-ii-route"][..]),
                    (
                        "components",
                        "applies",
                        &["DOS-ANOM", "DOS-REL", "DOS-SOUP"][..],
                        &["component-risk-and-release-review", "machine-readable-sbom"][..],
                    ),
                ],
            )
        } else {
            (
                vec![
                    ("cloud-significance", "cloud-significance-evidence"),
                    ("governance-and-scope", "entity-registration-and-governance"),
                    ("product-and-system-risk", "risk-assessment-and-treatment"),
                    ("product-and-system-risk", "all-hazards-protection"),
                    ("software-inventory", "vulnerability-findings"),
                    ("software-inventory", "change-records"),
                    ("software-inventory", "machine-readable-sbom"),
                    ("supply-chain-security", "supplier-risk-programme"),
                    ("incident-management", "incident-assessment-and-submission"),
                    ("continuity-and-recovery", "continuity-and-crisis-plan"),
                    (
                        "implementing-incident-significance",
                        "common-significance-assessment",
                    ),
                    (
                        "implementing-technical-measures",
                        "implementing-regulation-assessment",
                    ),
                    (
                        "access-and-protection",
                        "organisation-wide-security-practices",
                    ),
                ],
                vec![
                    (
                        "cloud-significance",
                        "applies",
                        &[][..],
                        &["cloud-significance-evidence"][..],
                    ),
                    (
                        "dns-significance",
                        "does not apply",
                        &[][..],
                        &["dns-significance-evidence"][..],
                    ),
                    (
                        "software-inventory",
                        "applies",
                        &["DOS-ANOM", "DOS-REL", "DOS-SOUP", "DOS-VMP"][..],
                        &[
                            "change-records",
                            "machine-readable-sbom",
                            "vulnerability-findings",
                        ][..],
                    ),
                ],
            )
        };
        assert_client_gaps(&report, &expected_gaps);
        let package_path = report["documents"]
            .as_array()
            .unwrap()
            .iter()
            .find(|doc| doc["kind"] == "submission-package")
            .unwrap()["path"]
            .as_str()
            .unwrap();
        exports.push((
            name.to_owned(),
            repo.clone(),
            repo.join("out"),
            PathBuf::from(package_path),
            expected_rows,
            expected_gaps,
        ));
    }

    for (name, repo, out, input, expected_rows, expected_gaps) in exports {
        export_docx(
            &support::quire(),
            &repo,
            &out,
            &input,
            &modules,
            &name,
            &expected_rows,
            &expected_gaps,
        );
    }
}

/// The clause sets of the US health-law pack that `make modules` installs.
fn us_health_sets() -> Vec<serde_json::Value> {
    let pack = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tools/spec-clauses-us-health/spec_clauses_us_health");
    let read = |path: PathBuf| {
        fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", path.display()))
    };
    let manifest = parse(&read(pack.join("manifest.yaml")));
    members(&manifest, "clause_sets")
        .map(|file| {
            let file = file.as_str().expect("clause set file");
            serde_json::from_str(&read(pack.join(file))).expect("clause set JSON")
        })
        .collect()
}

/// Every key that a source profile names and `sets` do not declare.
fn unresolved_keys(source: &Yaml<'_>, sets: &[serde_json::Value]) -> Vec<String> {
    let declared: BTreeSet<String> = sets.iter().map(set_key).collect();
    members(source, "clauseSets")
        .map(reference_key)
        .filter(|key| !declared.contains(key))
        .collect()
}

#[trace("FR-021-AC-2", "FR-021-AC-8")]
#[test]
fn the_us_device_profile_resolves_against_the_us_health_pack() {
    let text = module_text("profiles/us-device-cybersecurity-hipaa.yaml");
    let source = parse(&text);
    let sets = us_health_sets();
    assert_eq!(unresolved_keys(&source, &sets), Vec::<String>::new());

    let older = altered(&text, "\"2026-12-21\"", "\"2026-11-12\"");
    assert_eq!(
        unresolved_keys(&older, &sets),
        ["us-hhs/45-cfr-164-subpart-c@2026-11-12"]
    );

    let selected: BTreeSet<String> = members(&source, "clauseSets").map(reference_key).collect();
    let dimensions: BTreeSet<&str> = sets
        .iter()
        .filter(|set| selected.contains(&set_key(set)))
        .flat_map(|set| {
            set["classificationDimensions"]
                .as_object()
                .expect("classification dimensions")
                .keys()
                .map(String::as_str)
        })
        .collect();
    assert!(dimensions.contains("clearinghouse_in_larger_organization"));
    assert!(dimensions.contains("business_associate_arrangement"));
    let readme = include_str!("../README.md");
    let unnamed: Vec<_> = dimensions
        .iter()
        .filter(|dimension| !readme.contains(&format!("{dimension}:")))
        .collect();
    assert!(unnamed.is_empty(), "README does not name {unnamed:?}");
}
