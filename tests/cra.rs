//! CRA data contracts, applicability through the real Quire CLI, and npm payload.

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use ix_trace_rs::trace;
use saphyr::{LoadableYamlNode, Yaml};
use serde_json::Value;
use support::{quire, root, scratch};

const MODULE: &str = "spec_objects_security";
const CLAUSES: &str = "clauses/eu-cra-2024-2847.json";
const SOURCE_PROFILE: &str = "profiles/eu-cra-2024-2847.yaml";
const SUBMISSION: &str = "submissions/eu-cra-2024-2847.yaml";
const DECLARATION: &str = "submissions/eu-cra-2024-2847-declaration-of-conformity.md";
const NAME: &str = "eu-cra-2024-2847";
const KEY: [&str; 3] = ["eu", "cra-2024-2847", "2024-11-20-data2"];
const CLASSES: [&str; 4] = [
    "ordinary",
    "important-class-i",
    "important-class-ii",
    "critical",
];

fn clause_set() -> Value {
    serde_json::from_str(include_str!(
        "../spec_objects_security/clauses/eu-cra-2024-2847.json"
    ))
    .expect("CRA clause set")
}

fn module_yaml(path: &str) -> Yaml<'static> {
    let yaml = fs::read_to_string(root().join(MODULE).join(path)).expect("read module YAML");
    let mut docs = Yaml::load_from_str(&yaml).expect("parse module YAML");
    assert_eq!(docs.len(), 1, "{path}");
    docs.remove(0)
}

fn yaml_key<'a>(reference: &'a Yaml<'_>) -> [Option<&'a str>; 3] {
    [
        reference["authority"].as_str(),
        reference["id"].as_str(),
        reference["version"].as_str(),
    ]
}

fn ids(set: &Value) -> BTreeSet<&str> {
    let clauses = set["clauses"].as_array().expect("clauses");
    let ids: BTreeSet<_> = clauses
        .iter()
        .map(|clause| clause["id"].as_str().expect("clause id"))
        .collect();
    assert_eq!(ids.len(), clauses.len(), "duplicate clause id");
    ids
}

#[trace("FR-040-AC-1")]
#[test]
fn cra_manifest_and_source_profile_select_pinned_official_set() {
    let manifest = module_yaml("manifest.yaml");
    assert!(
        manifest["clause_sets"]
            .as_sequence()
            .expect("manifest clause sets")
            .iter()
            .any(|entry| entry.as_str() == Some(CLAUSES))
    );
    let set = clause_set();
    assert_eq!(
        [&set["authority"], &set["id"], &set["version"]].map(|v| v.as_str()),
        KEY.map(Some)
    );
    assert_eq!(set["rights"]["structure"], "citation_only");
    assert_eq!(set["rights"]["text"], "original");
    let licence = set["rights"]["licence"].as_str().expect("source licence");
    assert!(licence.contains("Decision 2011/833/EU"));
    assert!(
        licence
            .contains("https://eur-lex.europa.eu/content/legal-notice/legal-notice.html?locale=en")
    );
    assert_eq!(set["source"]["identifier"], "CELEX:32024R2847");
    assert_eq!(
        set["source"]["officialUrl"],
        "https://eur-lex.europa.eu/eli/reg/2024/2847/oj/eng"
    );
    for clause in set["clauses"].as_array().expect("clauses") {
        let title = clause["title"].as_str().expect("title");
        assert!(!title.is_empty() && title.len() <= 60, "{title}");
        assert!(clause.get("text").is_none(), "{}", clause["id"]);
    }

    let source = module_yaml(SOURCE_PROFILE);
    assert_eq!(source["schemaVersion"].as_str(), Some("source-profile-v1"));
    assert_eq!(source["name"].as_str(), Some(NAME));
    let references = source["clauseSets"].as_sequence().expect("clauseSets");
    assert_eq!(references.len(), 1);
    assert_eq!(yaml_key(&references[0]), KEY.map(Some));
    assert!(source.as_mapping_get("context").is_none());
}

#[trace("FR-040-AC-2")]
#[test]
fn cra_set_holds_exactly_the_selected_provisions() {
    let set = clause_set();
    let actual = ids(&set);
    let mut required = vec!["Annex-I.I.1".to_owned()];
    required.extend(('a'..='m').map(|letter| format!("Annex-I.I.2({letter})")));
    required.extend((1..=8).map(|number| format!("Annex-I.II.{number}")));
    required.extend((1..=8).map(|number| format!("Annex-V.{number}")));
    required.extend(('a'..='d').map(|letter| format!("Annex-VII.1({letter})")));
    required.extend(('a'..='c').map(|letter| format!("Annex-VII.2({letter})")));
    required.extend((3..=8).map(|number| format!("Annex-VII.{number}")));
    required.extend(
        (1..=9)
            .chain(12..=23)
            .map(|number| format!("Art13({number})")),
    );
    required.extend([1, 3, 5, 6, 7, 8].map(|number| format!("Art14({number})")));
    for (article, last) in [(28, 4), (31, 4), (32, 5)] {
        required.extend((1..=last).map(|number| format!("Art{article}({number})")));
    }
    required.push("Art32(5a)".to_owned());
    for paragraph in [2, 4] {
        required.extend(('a'..='c').map(|letter| format!("Art14({paragraph})({letter})")));
    }
    let required: BTreeSet<_> = required.iter().map(String::as_str).collect();
    assert_eq!(actual, required);
    let catalog = set["outputCatalog"].as_object().expect("output catalog");
    for clause in set["clauses"].as_array().expect("clauses") {
        let id = clause["id"].as_str().expect("id");
        let force = if id == "Art32(5)" {
            "permitted"
        } else {
            "mandatory"
        };
        assert_eq!(clause["force"], force, "{id}");
        match id {
            "Annex-I.I.2(a)" => assert_eq!(
                clause["title"],
                "Market release free of known exploitable vulnerabilities"
            ),
            "Art14(2)(c)" => assert_eq!(
                clause["title"],
                "Final report due 14 days from available fix or mitigation"
            ),
            _ => {}
        }
        let outputs = clause["expectedOutputs"].as_array().expect("outputs");
        assert!(!outputs.is_empty(), "{id}");
        for output in outputs {
            assert!(
                catalog.contains_key(output.as_str().expect("output id")),
                "{id} {output}"
            );
        }
    }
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

fn outcomes(module: &Path, class: Option<&str>) -> BTreeMap<String, String> {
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
    if let Some(class) = class {
        command.args(["--context", &format!("cra-product-class={class}")]);
    }
    let output = require_success(
        command.output().expect("evaluate CRA clauses"),
        "Quire evaluate",
    );
    let report: Value = serde_json::from_slice(&output.stdout).expect("binding report");
    assert_eq!(
        report["clauseSet"],
        serde_json::json!({"authority": KEY[0], "id": KEY[1], "version": KEY[2]})
    );
    report["clauses"]
        .as_array()
        .expect("reported clauses")
        .iter()
        .map(|clause| {
            (
                clause["clauseId"].as_str().expect("id").to_owned(),
                clause["outcome"].as_str().expect("outcome").to_owned(),
            )
        })
        .collect()
}

#[trace("FR-040-AC-3")]
#[test]
fn cra_product_classes_select_only_their_assessment_routes() {
    let set = clause_set();
    assert_eq!(
        set["classificationDimensions"]["cra-product-class"]["values"],
        serde_json::json!(CLASSES)
    );
    let module = scratch("cra-clauses");
    fs::create_dir(module.join("clauses")).expect("clauses directory");
    fs::copy(root().join(MODULE).join(CLAUSES), module.join(CLAUSES)).expect("copy clause set");
    fs::write(
        module.join("manifest.yaml"),
        format!("manifest_version: 1.0.0\nname: cra-fixture\nversion: 0.0.1\nclause_sets:\n- {CLAUSES}\n"),
    )
    .expect("fixture manifest");
    let ids = ids(&set);
    let routes = [
        ("Art32(2)", &[CLASSES[1]][..]),
        ("Art32(3)", &[CLASSES[2]][..]),
        ("Art32(4)", &[CLASSES[3]][..]),
        ("Art32(5)", &[CLASSES[1], CLASSES[2]][..]),
    ];
    for class in CLASSES.map(Some).into_iter().chain([None, Some("unknown")]) {
        let actual = outcomes(&module, class);
        assert_eq!(actual.len(), ids.len(), "{class:?}");
        for id in &ids {
            let route = routes.iter().find(|(route, _)| route == id);
            let expected = match (route, class) {
                (None, _) => "binding",
                (Some(_), None) => "unresolved",
                (Some((_, classes)), Some(class)) if classes.contains(&class) => "binding",
                (Some(_), Some(class)) if CLASSES.contains(&class) => "not_binding",
                (Some(_), Some(_)) => "unresolved",
            };
            assert_eq!(actual[*id], expected, "{class:?}: {id}");
        }
    }
    fs::remove_dir_all(module).expect("remove clause fixture");
}

#[trace("FR-040-AC-4")]
#[test]
fn cra_pack_passes_publish_check() {
    require_success(
        Command::new(quire())
            .args(["publish-check", "--module"])
            .arg(root().join(MODULE))
            .output()
            .expect("publish-check"),
        "publish-check",
    );
}

#[trace("FR-041-AC-1")]
#[test]
fn cra_submission_covers_every_clause_and_identifies_evidence() {
    let set = clause_set();
    let profile = module_yaml(SUBMISSION);
    assert_eq!(
        profile["schemaVersion"].as_str(),
        Some("submission-profile-v1")
    );
    assert_eq!(profile["name"].as_str(), Some(NAME));
    assert_eq!(profile["bundleId"].as_str(), Some("EU-CRA"));

    let mut seen = BTreeSet::new();
    let mut sections = BTreeSet::new();
    let mut document_kinds = BTreeSet::new();
    let mut client_items = BTreeSet::new();
    for section in profile["sections"].as_sequence().expect("sections") {
        let section_id = section["id"].as_str().expect("section id");
        assert!(sections.insert(section_id), "duplicate {section_id}");
        let documents = section
            .as_mapping_get("documents")
            .map(|node| node.as_sequence().expect("document list"));
        let items = section
            .as_mapping_get("clientProvided")
            .map(|node| node.as_sequence().expect("client item list"));
        assert!(
            documents.is_some_and(|docs| !docs.is_empty())
                || items.is_some_and(|items| !items.is_empty()),
            "{section_id} lacks evidence"
        );
        for document in documents.into_iter().flatten() {
            document_kinds.insert(document.as_str().expect("document kind"));
        }
        for item in items.into_iter().flatten() {
            let id = item["id"].as_str().expect("client item id");
            let description = item["description"]
                .as_str()
                .expect("client item description");
            assert!(!description.is_empty());
            match id {
                "component-risk-and-release-review" => {
                    assert!(
                        description.contains("applicability decision for Annex I Part I(2)(a)")
                    );
                    assert!(
                        description.contains(
                            "free of known exploitable vulnerabilities at market placement"
                        )
                    );
                }
                "actively-exploited-vulnerability-notices" => {
                    assert!(description.contains("Unless the relevant information was already supplied, provide the final report within 14 days after a corrective or mitigating measure becomes available"));
                }
                _ => {}
            }
            assert!(client_items.insert(id));
        }
        for reference in section["clauses"].as_sequence().expect("clause references") {
            assert_eq!(yaml_key(&reference["set"]), KEY.map(Some), "{section_id}");
            let mut references = BTreeSet::new();
            for id in reference["ids"].as_sequence().expect("ids") {
                let id = id.as_str().expect("clause id");
                assert!(seen.insert(id), "{id} occurs twice");
                references.insert(id);
            }
            let route = match section_id {
                "class-i" => Some("Art32(2)"),
                "class-ii" => Some("Art32(3)"),
                "critical" => Some("Art32(4)"),
                "ehr-route" => Some("Art32(5a)"),
                "open-source-route" => Some("Art32(5)"),
                _ => None,
            };
            if let Some(route) = route {
                assert_eq!(references, BTreeSet::from([route]), "{section_id}");
            }
        }
    }
    assert_eq!(seen, ids(&set));
    assert_eq!(
        document_kinds,
        BTreeSet::from([
            "software-description",
            "release-record",
            "threat-model",
            "anomalies",
            "incidents",
            "exposure-report",
            "architecture",
            "verification-report",
            "soup",
            "vulnerability-management-plan",
        ])
    );
    for item in [
        "machine-readable-sbom",
        "cybersecurity-risk-assessment",
        "signed-declaration",
        "component-risk-and-release-review",
        "actively-exploited-vulnerability-notices",
    ] {
        assert!(client_items.contains(item), "missing client item {item}");
    }
    for section in ["class-i", "class-ii", "critical", "open-source-route"] {
        assert!(sections.contains(section), "missing {section}");
    }
}

#[trace("FR-041-AC-2")]
#[test]
fn cra_declaration_is_a_blank_template_with_annex_v_fields() {
    let template = fs::read_to_string(root().join(MODULE).join(DECLARATION)).expect("declaration");
    assert!(template.contains("unsigned template"));
    for number in 1..=8 {
        assert!(
            template.contains(&format!("## Annex V.{number} —")),
            "Annex V.{number}"
        );
    }
    for field in [
        "Unique identifier and applicable version(s): [enter]",
        "Legal name: [enter]",
        "Address: [enter]",
        "[Enter the declaration of sole responsibility.]",
        "[Describe the identified product, its traceability references",
        "[Enter the conformity statement and identify",
        "[Enter the relevant harmonised standards",
        "Body name and identification number: [enter or record why inapplicable]",
        "Procedure performed: [enter]",
        "Certificate identification: [enter]",
        "Signed on behalf of: [enter]",
        "Place: [enter]",
        "Date: [enter]",
        "Signatory name: [enter]",
        "Function: [enter]",
        "Signature: [sign here]",
    ] {
        assert!(template.contains(field), "missing blank field {field}");
    }
    // Match the entire body of each authorization section. A completed
    // statement or signature inserted alongside a prompt must also fail.
    let sections: Vec<_> = template.split("\n## ").skip(1).map(str::trim).collect();
    assert_eq!(sections.len(), 8, "one section for each Annex V point");
    assert_eq!(
        sections[2],
        "Annex V.3 — Responsibility\n\n[Enter the declaration of sole responsibility.]"
    );
    assert_eq!(
        sections[4],
        "Annex V.5 — Conformity\n\n[Enter the conformity statement and identify the applicable Union harmonisation\nlegislation, including Regulation (EU) 2024/2847 and any other relevant acts with\ntheir publication references.]"
    );
    assert_eq!(
        sections[7],
        "Annex V.8 — Additional information and authorization\n\n- Additional information: [enter]\n- Signed on behalf of: [enter]\n- Place: [enter]\n- Date: [enter]\n- Signatory name: [enter]\n- Function: [enter]\n- Signature: [sign here]"
    );
}

#[trace("FR-041-AC-3")]
#[test]
fn cra_files_are_shipped_in_the_npm_archive() {
    let work = scratch("cra-npm");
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
        copy.arg(&work).output().expect("copy package inputs"),
        "copy package inputs",
    );
    require_success(
        Command::new("npm")
            .arg("pack")
            .env_remove("GITHUB_REF_NAME")
            .current_dir(&work)
            .output()
            .expect("npm pack"),
        "npm pack",
    );
    let archives: Vec<_> = fs::read_dir(&work)
        .expect("pack directory")
        .map(|entry| entry.expect("pack entry").path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "tgz"))
        .collect();
    let [archive] = archives.as_slice() else {
        panic!("expected a single package archive, found {archives:?}");
    };
    for path in [CLAUSES, SOURCE_PROFILE, SUBMISSION, DECLARATION] {
        let entry = require_success(
            Command::new("tar")
                .arg("-xOf")
                .arg(archive)
                .arg(format!("package/{path}"))
                .output()
                .expect("read npm archive"),
            path,
        );
        let original = fs::read(checkout.join(MODULE).join(path)).expect("original");
        assert_eq!(entry.stdout, original, "{path}");
    }
    fs::remove_dir_all(work).expect("remove npm scratch directory");
}
