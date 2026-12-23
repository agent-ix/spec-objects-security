//! Reader profiles for enterprise audit and regulatory evidence packages.

use ix_trace_rs::trace;
use saphyr::{LoadableYamlNode, Yaml};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

mod support;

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

#[trace("FR-052-AC-1", "FR-052-AC-2", "FR-052-AC-3", "FR-052-AC-4")]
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

/// The shipped files of the module that describe one legal clause set.
struct LegalProfile {
    /// The file name of the submission profile and of the source profile.
    name: &'static str,
    /// Authority, id and version of the clause set.
    key: [&'static str; 3],
}

const LEGAL_PROFILES: [LegalProfile; 4] = [
    LegalProfile {
        name: "dod-cmmc-level-2",
        key: ["dod", "cmmc-level-2", "2024-12-16"],
    },
    LegalProfile {
        name: "eu-cra-2024-2847",
        key: ["eu", "cra-2024-2847", "2024-11-20"],
    },
    LegalProfile {
        name: "nis2-2024-2690",
        key: ["eu", "nis2-2024-2690", "2024-10-17"],
    },
    LegalProfile {
        name: "nerc-cip-software-2026",
        key: ["nerc", "cip-software", "2026-12-22"],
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

/// Every difference between the clauses of a set and the clauses that a
/// submission profile references. Empty when each clause of the exact set
/// version is referenced once.
fn coverage_findings(submission: &Yaml<'_>, set: &serde_json::Value) -> Vec<String> {
    let key = set_key(set);
    let clauses: BTreeSet<&str> = set["clauses"]
        .as_array()
        .expect("clauses")
        .iter()
        .map(|clause| clause["id"].as_str().expect("clause id"))
        .collect();
    let mut referenced = BTreeSet::new();
    let mut findings = Vec::new();
    for section in submission["sections"].as_sequence().expect("sections") {
        for reference in members(section, "clauses") {
            let named = reference_key(&reference["set"]);
            if named != key {
                findings.push(format!("names {named}, not {key}"));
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

/// Every difference between the one clause set that a source profile selects
/// and the set.
fn selection_findings(source: &Yaml<'_>, set: &serde_json::Value) -> Vec<String> {
    let selected: Vec<_> = source["clauseSets"]
        .as_sequence()
        .expect("clauseSets")
        .iter()
        .map(reference_key)
        .collect();
    let key = set_key(set);
    if selected == [key.as_str()] {
        Vec::new()
    } else {
        vec![format!("selects {selected:?}, not {key}")]
    }
}

#[trace("FR-041-AC-1", "FR-049-AC-5", "FR-069-AC-4")]
#[test]
fn legal_profiles_keep_exact_clause_set_identity_and_complete_unique_clause_coverage() {
    for LegalProfile { name, key } in LEGAL_PROFILES {
        let set = clause_set(name);
        let [authority, id, version] = key;
        assert_eq!(set_key(&set), format!("{authority}/{id}@{version}"));
        assert_eq!(
            coverage_findings(&profile(name), &set),
            Vec::<String>::new(),
            "submission profile {name}"
        );
        let source = parse(&module_text(&format!("profiles/{name}.yaml")));
        assert_eq!(
            selection_findings(&source, &set),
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
    let set = clause_set(name);
    let submission = module_text(&format!("submissions/{name}.yaml"));
    let source = module_text(&format!("profiles/{name}.yaml"));
    let old = "names nerc/cip-software@2026-12-21, not nerc/cip-software@2026-12-22";

    assert_eq!(
        coverage_findings(&altered(&submission, "CIP-010-4-R1.4, ", ""), &set),
        ["does not reference CIP-010-4-R1.4"]
    );
    assert_eq!(
        coverage_findings(
            &altered(&submission, "CIP-010-4-R1.4, ", "CIP-010-4-R1.3, "),
            &set
        ),
        [
            "references CIP-010-4-R1.3 twice",
            "does not reference CIP-010-4-R1.4"
        ]
    );
    assert_eq!(
        coverage_findings(&altered(&submission, "2026-12-22", "2026-12-21"), &set),
        [old; 4],
        "one finding for each section with clauses"
    );
    assert_eq!(
        selection_findings(&altered(&source, "2026-12-22", "2026-12-21"), &set),
        [r#"selects ["nerc/cip-software@2026-12-21"], not nerc/cip-software@2026-12-22"#]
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

fn module_args() -> Vec<String> {
    if let Some(roots) = std::env::var_os("DOSSIER_MODULES") {
        // Dossier treats --module as a closed set (FR-191), so this list must
        // include every dependency declared by the security module: process,
        // architecture, safety and ISO. Architecture also needs the business
        // role registry. The security root is added below.
        let mut args = Vec::new();
        for root in std::env::split_paths(&roots) {
            args.push("--module".to_owned());
            args.push(root.display().to_string());
        }
        args.push("--module".to_owned());
        args.push(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("spec_objects_security")
                .display()
                .to_string(),
        );
        args
    } else {
        support::module_args()
    }
}

fn evaluate(quoin: &Path, repo: &Path, config: &Path) -> serde_json::Value {
    let output = require_success(
        Command::new(quoin)
            .current_dir(repo)
            .args(["profile", "evaluate"])
            .arg("--config-root")
            .arg(config)
            .output()
            .expect("evaluate example source profile"),
        "Dossier profile evaluation",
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
    dossier: &Path,
    repo: &Path,
    out: &Path,
    modules: &[String],
    name: &str,
    applicability: Option<&Path>,
) -> (serde_json::Value, String) {
    let mut command = Command::new(dossier);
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
        serde_json::from_slice(&output.stdout).expect("Dossier JSON report");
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
    let pandoc = PathBuf::from(std::env::var_os("PANDOC").expect("set PANDOC"));
    let ea = PathBuf::from(
        std::env::var_os("ENGINEERING_ASSURANCE").expect("set ENGINEERING_ASSURANCE"),
    );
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
        .arg(&pandoc)
        .args(["--engineering-assurance"])
        .arg(ea)
        .args(modules);
    let result = command.output().expect("export DOCX");
    assert!(
        result.status.success(),
        "Dossier DOCX export for {name}: {}{}",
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
    let rendered = Command::new(pandoc)
        .arg(&path)
        .args(["--to", "json"])
        .output()
        .expect("render exported DOCX as Pandoc AST");
    assert!(
        rendered.status.success(),
        "Pandoc could not parse {name} DOCX: {}",
        String::from_utf8_lossy(&rendered.stderr)
    );
    let ast: serde_json::Value =
        serde_json::from_slice(&rendered.stdout).expect("Pandoc JSON document AST");
    assert_docx_package_rows(&ast, expected_rows, expected_gaps, name);
}

type PackageRowExpectation<'a> = (&'a str, &'a str, &'a [&'a str], &'a [&'a str]);

fn pandoc_text(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::String(text) => text.clone(),
        serde_json::Value::Array(items) => items
            .iter()
            .map(pandoc_text)
            .filter(|text| !text.is_empty())
            .collect::<Vec<_>>()
            .join(" "),
        serde_json::Value::Object(fields) => match fields.get("t").and_then(|tag| tag.as_str()) {
            Some("Space" | "SoftBreak" | "LineBreak") => " ".to_owned(),
            Some("Str") => fields
                .get("c")
                .and_then(|content| content.as_str())
                .unwrap_or_default()
                .to_owned(),
            Some("Code") => fields
                .get("c")
                .and_then(|content| content.as_array())
                .and_then(|parts| parts.get(1))
                .and_then(|text| text.as_str())
                .unwrap_or_default()
                .to_owned(),
            _ => fields.get("c").map(pandoc_text).unwrap_or_default(),
        },
        _ => String::new(),
    }
}

fn append_pandoc_rows(value: &serde_json::Value, rows: &mut Vec<Vec<String>>) {
    for row in value.as_array().into_iter().flatten() {
        let cells = row
            .as_array()
            .and_then(|parts| parts.get(1))
            .and_then(serde_json::Value::as_array)
            .expect("Pandoc positional Row cell list");
        rows.push(
            cells
                .iter()
                .map(|cell| {
                    cell.as_array()
                        .and_then(|parts| parts.get(4))
                        .map(pandoc_text)
                        .unwrap_or_default()
                        .split_whitespace()
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .collect(),
        );
    }
}

fn pandoc_rows(value: &serde_json::Value, rows: &mut Vec<Vec<String>>) {
    if value["t"] == "Table" {
        let table = value["c"].as_array().expect("Pandoc Table contents");
        let head_rows = table
            .get(3)
            .and_then(serde_json::Value::as_array)
            .and_then(|parts| parts.get(1))
            .expect("Pandoc TableHead rows");
        append_pandoc_rows(head_rows, rows);
        for body in table
            .get(4)
            .and_then(serde_json::Value::as_array)
            .into_iter()
            .flatten()
        {
            let parts = body.as_array().expect("Pandoc TableBody contents");
            if let Some(head_rows) = parts.get(2) {
                append_pandoc_rows(head_rows, rows);
            }
            if let Some(body_rows) = parts.get(3) {
                append_pandoc_rows(body_rows, rows);
            }
        }
        if let Some(foot_rows) = table
            .get(5)
            .and_then(serde_json::Value::as_array)
            .and_then(|parts| parts.get(1))
        {
            append_pandoc_rows(foot_rows, rows);
        }
        return;
    }
    match value {
        serde_json::Value::Array(items) => {
            for item in items {
                pandoc_rows(item, rows);
            }
        }
        serde_json::Value::Object(fields) => {
            for item in fields.values() {
                pandoc_rows(item, rows);
            }
        }
        _ => {}
    }
}

fn pandoc_gap_items(ast: &serde_json::Value) -> BTreeSet<(String, String)> {
    fn scan_blocks(blocks: &[serde_json::Value], result: &mut BTreeSet<(String, String)>) {
        let mut in_gaps = false;
        for block in blocks {
            if block["t"] == "Header" {
                in_gaps = block["c"]
                    .as_array()
                    .and_then(|parts| parts.get(2))
                    .map(pandoc_text)
                    .unwrap_or_default()
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
                    == "Gaps";
            } else if in_gaps
                && block["t"] == "BulletList"
                && let Some(items) = block["c"].as_array()
            {
                for item in items {
                    let text = pandoc_text(item);
                    if let Some((_, detail)) = text.split_once("client_item_unconfirmed ")
                        && let Some((section, rest)) = detail.split_once(':')
                        && let Some(item_id) = rest.split_whitespace().next()
                    {
                        result.insert((section.trim().to_owned(), item_id.to_owned()));
                    }
                }
            }
        }
    }
    fn visit(value: &serde_json::Value, result: &mut BTreeSet<(String, String)>) {
        match value {
            serde_json::Value::Object(fields) => {
                if let Some(blocks) = fields.get("blocks").and_then(serde_json::Value::as_array) {
                    scan_blocks(blocks, result);
                }
                for child in fields.values() {
                    visit(child, result);
                }
            }
            serde_json::Value::Array(items) => {
                for child in items {
                    visit(child, result);
                }
            }
            _ => {}
        }
    }
    let mut result = BTreeSet::new();
    visit(ast, &mut result);
    result
}

fn item_ids(cell: &str) -> BTreeSet<String> {
    cell.split(';')
        .filter_map(|part| part.trim().split_once(':').map(|(id, _)| id.trim()))
        .filter(|id| {
            !id.is_empty()
                && id.chars().all(|character| {
                    character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
                })
        })
        .map(str::to_owned)
        .collect()
}

fn document_ids(cell: &str) -> BTreeSet<String> {
    cell.split_whitespace()
        .map(|token| {
            token.trim_matches(|character: char| {
                !character.is_ascii_alphanumeric() && character != '-'
            })
        })
        .filter(|token| token.starts_with("DOS-"))
        .map(str::to_owned)
        .collect()
}

fn assert_docx_package_rows(
    ast: &serde_json::Value,
    expected: &[PackageRowExpectation<'_>],
    expected_gaps: &[(&str, &str)],
    profile: &str,
) {
    let mut rows = Vec::new();
    pandoc_rows(ast, &mut rows);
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
            document_ids(&row[4]),
            documents.iter().map(|id| (*id).to_owned()).collect(),
            "{profile} {section_id} mapped Dossier documents"
        );
        assert_eq!(
            item_ids(&row[5]),
            client_items.iter().map(|id| (*id).to_owned()).collect(),
            "{profile} {section_id} named client evidence"
        );
    }
    let actual_gaps = pandoc_gap_items(ast);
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
#[ignore = "requires compatible Dossier/Quoin and real DOCX export tools"]
fn example_repository_generation_reports_sections_applicability_and_gaps() {
    let dossier = PathBuf::from(std::env::var_os("DOSSIER").expect("set DOSSIER"));
    let quoin = PathBuf::from(std::env::var_os("QUOIN").unwrap_or_else(|| "quoin".into()));
    let modules = module_args();
    let root = support::scratch("plat2377-packages");
    let config = root.join("config");
    install_modules(&quoin, &config, &modules);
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
        let (report, body) = generate(&dossier, &repo, &repo.join("out"), &modules, name, None);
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
        let applicability = evaluate(&quoin, &repo, &config);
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
            &dossier,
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

#[trace("FR-021-AC-2")]
#[test]
fn the_us_device_profile_lists_the_current_hipaa_clause_set() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("spec_objects_security/profiles/us-device-cybersecurity-hipaa.yaml");
    let profile = parse(&fs::read_to_string(path).expect("source profile"));
    let hipaa: Vec<_> = members(&profile, "clauseSets")
        .filter(|set| set["authority"].as_str() == Some("us-hhs"))
        .map(|set| set["version"].as_str().expect("version"))
        .collect();
    assert_eq!(hipaa, ["2026-12-21"]);
}
