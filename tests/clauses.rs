//! The clause sets the module ships, as `quire clauses evaluate` and
//! `quire publish-check` read them.
//!
//! `quire clauses` loads the closed module set strictly, and the edge
//! vocabulary this module's object types use comes from other modules, so the
//! sets are evaluated from a scratch module that holds only the committed set
//! files. Every other fixture here is synthetic (`example.invalid`).

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use ix_trace_rs::trace;
use serde_json::Value;
use support::consumer::package_consumer;
use support::{quire, quoin, root, scratch};

const NIST: (&str, &str, &str) = ("nist", "sp800-53", "5.2.0");
const ASVS: (&str, &str, &str) = ("owasp", "asvs", "5.0.0");
const CSF: (&str, &str, &str) = ("nist", "csf", "2.0");
const SSDF: (&str, &str, &str) = ("nist", "ssdf", "1.1");
const SSDA: (&str, &str, &str) = ("cisa", "ssd-attestation", "1.0");

fn clause_dir() -> std::path::PathBuf {
    root().join("spec_objects_security/clauses")
}

fn run(args: &[&str]) -> Output {
    Command::new(quire())
        .args(args)
        .output()
        .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", quire().display()))
}

/// A module holding only the shipped clause-set files.
fn clause_only_module(name: &str) -> std::path::PathBuf {
    let dir = scratch(name);
    fs::create_dir_all(dir.join("clauses")).expect("clauses dir");
    let mut listing = String::new();
    let mut files: Vec<_> = fs::read_dir(clause_dir())
        .expect("clauses/")
        .map(|entry| entry.expect("entry").file_name())
        .collect();
    files.sort();
    for file in files {
        let file = file.to_string_lossy().into_owned();
        fs::copy(clause_dir().join(&file), dir.join("clauses").join(&file)).expect("copy set");
        listing.push_str(&format!("- clauses/{file}\n"));
    }
    fs::write(
        dir.join("manifest.yaml"),
        format!(
            "manifest_version: 1.0.0\nname: staged-clause-sets\nversion: 0.0.1\nclause_sets:\n{listing}"
        ),
    )
    .expect("manifest");
    dir
}

fn evaluate(module: &Path, set: (&str, &str, &str), context: Option<&str>) -> Value {
    let module = module.display().to_string();
    let mut args = vec![
        "clauses",
        "evaluate",
        "--module",
        &module,
        "--authority",
        set.0,
        "--set",
        set.1,
        "--version",
        set.2,
        "--json",
    ];
    if let Some(context) = context {
        args.push("--context");
        args.push(context);
    }
    let output = run(&args);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("clause-binding JSON")
}

fn outcomes(report: &Value) -> BTreeMap<String, String> {
    report["clauses"]
        .as_array()
        .expect("clauses")
        .iter()
        .map(|clause| {
            (
                clause["clauseId"].as_str().expect("id").to_string(),
                clause["outcome"].as_str().expect("outcome").to_string(),
            )
        })
        .collect()
}

fn binding(report: &Value) -> usize {
    outcomes(report)
        .values()
        .filter(|outcome| *outcome == "binding")
        .count()
}

/// Implements: FR-017-AC-1, FR-017-AC-7.
#[test]
#[trace("FR-017-AC-7")]
fn a_profile_binds_only_the_nist_baseline_it_needs() {
    let module = clause_only_module("clauses-nist");
    let low = evaluate(&module, NIST, Some("baseline=low"));
    assert_eq!(
        low["clauseSet"],
        serde_json::json!({ "authority": "nist", "id": "sp800-53", "version": "5.2.0" })
    );
    let counts: Vec<usize> = ["low", "moderate", "high"]
        .iter()
        .map(|baseline| {
            binding(&evaluate(
                &module,
                NIST,
                Some(&format!("baseline={baseline}")),
            ))
        })
        .collect();
    assert_eq!(counts, [149, 287, 370]);
    let low = outcomes(&low);
    let high = outcomes(&evaluate(&module, NIST, Some("baseline=high")));
    assert_eq!(low["AC-2"], "binding");
    assert_eq!(low["AC-2(1)"], "not_binding");
    assert_eq!(high["AC-2(1)"], "binding");
    assert_eq!(low["PM-1"], "not_binding");
    assert_eq!(high["PM-1"], "not_binding");
    let unresolved = outcomes(&evaluate(&module, NIST, None));
    assert!(unresolved.values().all(|outcome| outcome == "unresolved"));
    let _ = fs::remove_dir_all(&module);
}

/// Implements: FR-017-AC-1, FR-017-AC-7.
#[test]
#[trace("FR-017-AC-7")]
fn a_profile_binds_only_the_asvs_level_it_needs() {
    let module = clause_only_module("clauses-asvs");
    let counts: Vec<usize> = ["1", "2", "3"]
        .iter()
        .map(|level| binding(&evaluate(&module, ASVS, Some(&format!("level={level}")))))
        .collect();
    assert_eq!(counts, [70, 253, 345]);
    let level_one = evaluate(&module, ASVS, Some("level=1"));
    assert_eq!(level_one["clauses"].as_array().expect("clauses").len(), 345);
    let unresolved = outcomes(&evaluate(&module, ASVS, None));
    assert!(unresolved.values().all(|outcome| outcome == "unresolved"));
    let _ = fs::remove_dir_all(&module);
}

#[trace("FR-033-AC-2")]
#[test]
fn every_csf_outcome_binds_without_context() {
    let module = clause_only_module("clauses-csf");
    let report = evaluate(&module, CSF, None);
    assert_eq!(
        report["clauseSet"],
        serde_json::json!({ "authority": "nist", "id": "csf", "version": "2.0" })
    );
    let outcomes = outcomes(&report);
    assert_eq!(outcomes.len(), 106);
    assert!(outcomes.values().all(|outcome| outcome == "binding"));
    let _ = fs::remove_dir_all(&module);
}

#[trace("FR-033-AC-3")]
#[test]
fn every_csf_outcome_carries_its_function_and_no_outcome_text() {
    let text = fs::read_to_string(clause_dir().join("nist-csf-2.0.json")).expect("csf set");
    let set: Value = serde_json::from_str(&text).expect("json");
    assert_eq!(set["rights"]["text"], "original");
    let functions = set["classificationDimensions"]["function"]["values"]
        .as_array()
        .expect("function values");
    for clause in set["clauses"].as_array().expect("clauses") {
        let id = clause["id"].as_str().expect("id");
        let function = id.split('.').next().expect("function").to_lowercase();
        assert_eq!(clause["subjects"], serde_json::json!([function]), "{id}");
        assert!(functions.iter().any(|value| value == &function), "{id}");
        assert_eq!(clause["force"], "recommended", "{id}");
        assert!(clause.get("text").is_none(), "{id} carries no outcome text");
        let title = clause["title"].as_str().expect("title");
        assert!(title.len() <= 60, "{id} title stays a short label");
    }
}

#[trace("FR-035-AC-2")]
#[test]
fn every_ssdf_task_binds_without_context() {
    let module = clause_only_module("clauses-ssdf");
    let report = evaluate(&module, SSDF, None);
    assert_eq!(
        report["clauseSet"],
        serde_json::json!({ "authority": "nist", "id": "ssdf", "version": "1.1" })
    );
    let outcomes = outcomes(&report);
    assert_eq!(outcomes.len(), 42);
    assert!(outcomes.values().all(|outcome| outcome == "binding"));
    let _ = fs::remove_dir_all(&module);
}

#[trace("FR-035-AC-3")]
#[test]
fn every_ssdf_task_carries_its_group_and_no_task_text() {
    let text = fs::read_to_string(clause_dir().join("nist-ssdf-1.1.json")).expect("ssdf set");
    let set: Value = serde_json::from_str(&text).expect("json");
    assert_eq!(set["rights"]["text"], "original");
    let groups = set["classificationDimensions"]["group"]["values"]
        .as_array()
        .expect("group values");
    for clause in set["clauses"].as_array().expect("clauses") {
        let id = clause["id"].as_str().expect("id");
        let group = id.split('.').next().expect("group").to_lowercase();
        assert_eq!(clause["subjects"], serde_json::json!([group]), "{id}");
        assert!(groups.iter().any(|value| value == &group), "{id}");
        assert_eq!(clause["force"], "recommended", "{id}");
        assert!(clause.get("text").is_none(), "{id} carries no task text");
        assert!(clause["title"].as_str().expect("title").len() <= 60, "{id}");
    }
}

/// NIST pads control and enhancement numbers to two digits. The shipped
/// SP 800-53 set uses unpadded numbers in both positions.
fn shipped_control_id(published: &str) -> String {
    let Some((family, number)) = published.split_once('-') else {
        return published.to_owned();
    };
    match number.split_once('(') {
        Some((control, enhancement)) => format!(
            "{family}-{}({}",
            control.trim_start_matches('0'),
            enhancement.trim_start_matches('0')
        ),
        None => format!("{family}-{}", number.trim_start_matches('0')),
    }
}

#[trace("FR-033-AC-5")]
#[test]
fn csf_crosswalk_equals_the_supported_nist_olir_pairs() {
    let csf: Value = serde_json::from_str(include_str!(
        "../spec_objects_security/clauses/nist-csf-2.0.json"
    ))
    .expect("CSF clause set");
    let sp800_53: Value = serde_json::from_str(include_str!(
        "../spec_objects_security/clauses/nist-sp800-53-5.2.0.json"
    ))
    .expect("SP 800-53 clause set");
    let subcategories: BTreeSet<_> = csf["clauses"]
        .as_array()
        .expect("CSF subcategories")
        .iter()
        .map(|clause| clause["id"].as_str().expect("subcategory id"))
        .collect();
    let controls: BTreeSet<_> = sp800_53["clauses"]
        .as_array()
        .expect("SP 800-53 controls")
        .iter()
        .map(|clause| clause["id"].as_str().expect("control id"))
        .collect();
    let target_set = serde_json::json!({
        "authority": sp800_53["authority"],
        "id": sp800_53["id"],
        "version": sp800_53["version"],
    });
    let mut pairs = BTreeSet::new();
    for entry in csf["crosswalks"].as_array().expect("CSF crosswalk entries") {
        let subcategory = entry["sourceClause"].as_str().expect("source clause");
        let target = &entry["target"];
        let control = target["clause"].as_str().expect("target clause");
        assert_eq!(target["set"], target_set, "{subcategory} -> {control}");
        assert_eq!(
            entry["relation"], "informative",
            "{subcategory} -> {control}"
        );
        assert!(controls.contains(control), "unknown control {control}");
        assert!(
            pairs.insert((subcategory, control.to_owned())),
            "duplicate {subcategory} -> {control}"
        );
    }
    let source_pairs = include_str!("data/nist-olir-186-v1.0.0.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            line.split_once('\t')
                .expect("OLIR source and target columns")
        });
    let expected: BTreeSet<_> = source_pairs
        .map(|(subcategory, control)| (subcategory, shipped_control_id(control)))
        .filter(|(subcategory, control)| {
            subcategories.contains(subcategory) && controls.contains(control.as_str())
        })
        .collect();
    assert_eq!(expected.len(), 736, "supported pairs from OLIR 186 v1.0.0");
    let missing: Vec<_> = expected.difference(&pairs).collect();
    let extra: Vec<_> = pairs.difference(&expected).collect();
    assert!(
        missing.is_empty() && extra.is_empty(),
        "OLIR crosswalk differs: missing {missing:?}, extra {extra:?}"
    );
}

#[trace("FR-017-AC-3", "FR-033-AC-4", "FR-035-AC-4")]
#[test]
fn publish_check_accepts_the_module() {
    let module = root().join("spec_objects_security").display().to_string();
    let output = run(&["publish-check", "--module", &module]);
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Implements: FR-017-AC-4.
#[test]
#[trace("FR-017-AC-4")]
fn publish_check_refuses_a_licensed_set_without_echoing_its_text() {
    let module = scratch("clauses-licensed");
    fs::write(
        module.join("manifest.yaml"),
        "name: licensed-mod\nversion: 0.1.0\nclause_sets:\n  - rules.yaml\n",
    )
    .expect("manifest");
    fs::write(
        module.join("rules.yaml"),
        "schemaVersion: clause-set-v1\nauthority: example.invalid\nid: rules\n\
         title: Rules\nversion: '2'\nrights:\n  structure: original\n  text: licensed\n\
         clauses:\n  - id: C-1\n    force: mandatory\n    text: synthetic sentinel text\n",
    )
    .expect("rules");
    let output = run(&["publish-check", "--module", &module.display().to_string()]);
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    // Exit 2 is the "restricted" verdict; 3 would be a usage or I/O error.
    assert_eq!(output.status.code(), Some(2), "{text}");
    assert!(text.contains("example.invalid/rules@2"), "{text}");
    assert!(!text.contains("sentinel"), "{text}");
    let _ = fs::remove_dir_all(&module);
}

#[trace("FR-051-AC-6")]
#[test]
fn reporting_extensions_leave_quire_clause_outcomes_unchanged_and_marker_is_optional() {
    let full = clause_only_module("reporting-parity-full");
    let markerless = clause_only_module("reporting-parity-markerless");
    let directory = markerless.join("clauses");
    for entry in fs::read_dir(&directory).expect("markerless clause sets") {
        let path = entry.expect("clause entry").path();
        let mut set: Value = serde_json::from_slice(&fs::read(&path).expect("read clause set"))
            .expect("parse clause set");
        if let Some(object) = set.as_object_mut() {
            object.remove("reportingObligationSchema");
        }
        for clause in set["clauses"].as_array_mut().expect("clause array") {
            if let Some(object) = clause.as_object_mut() {
                object.remove("reportingObligations");
            }
        }
        fs::write(
            &path,
            serde_json::to_vec_pretty(&set).expect("encode markerless set"),
        )
        .expect("write markerless set");
    }

    for (set, clause_id, expected_outcome) in [
        (
            ("eu", "cra-2024-2847", "2024-11-20-data2"),
            "Art14(2)(a)",
            "binding",
        ),
        (
            ("eu", "nis2-2024-2690", "2024-10-17-data2"),
            "23.4(a)",
            "unresolved",
        ),
        (
            ("nerc", "cip-software", "2026-12-23-data2"),
            "CIP-008-6-R4",
            "unresolved",
        ),
    ] {
        let full_result = evaluate(&full, set, None);
        let markerless_result = evaluate(&markerless, set, None);
        assert_eq!(outcomes(&full_result), outcomes(&markerless_result));
        assert_eq!(outcomes(&full_result)[clause_id], expected_outcome);
    }

    let _ = fs::remove_dir_all(full);
    let _ = fs::remove_dir_all(markerless);
}

/// Implements: FR-037-AC-1.
#[trace("FR-037-AC-1")]
#[test]
fn every_attestation_item_binds_without_context() {
    let module = clause_only_module("clauses-ssda");
    let report = evaluate(&module, SSDA, None);
    assert_eq!(
        report["clauseSet"],
        serde_json::json!({ "authority": "cisa", "id": "ssd-attestation", "version": "1.0" })
    );
    let outcomes = outcomes(&report);
    let expected: std::collections::BTreeSet<_> = [
        "1a", "1b", "1c", "1d", "1e", "1f", "2", "3", "4", "4a", "4b", "4c",
    ]
    .into_iter()
    .collect();
    assert_eq!(
        outcomes
            .keys()
            .map(String::as_str)
            .collect::<std::collections::BTreeSet<_>>(),
        expected
    );
    assert!(outcomes.values().all(|outcome| outcome == "binding"));
    let _ = fs::remove_dir_all(&module);
}

/// Implements: FR-037-AC-2.
#[trace("FR-037-AC-2")]
#[test]
fn every_attestation_item_carries_its_group_and_no_form_text() {
    let text = fs::read_to_string(clause_dir().join("cisa-ssd-attestation-1.0.json"))
        .expect("attestation set");
    let set: Value = serde_json::from_str(&text).expect("json");
    assert_eq!(set["rights"]["text"], "original");
    assert_eq!(set["crosswalks"], serde_json::json!([]));
    for clause in set["clauses"].as_array().expect("clauses") {
        assert!(
            clause.get("text").is_none(),
            "{} carries copied form text",
            clause["id"]
        );
        let id = clause["id"].as_str().expect("id");
        let group = match id.chars().next().expect("item number") {
            '1' => "environment",
            '2' => "supply-chain",
            '3' => "provenance",
            _ => "vulnerabilities",
        };
        assert_eq!(clause["subjects"], serde_json::json!([group]), "{id}");
        let title = clause["title"].as_str().expect("title");
        assert!(
            title.chars().count() <= 60,
            "{id}: title must be at most 60 characters"
        );
    }
}

#[trace("FR-058-AC-1")]
#[test]
fn every_security_output_catalog_declares_supported_evidence_producers() {
    fn verify_catalog(file: &str, expected: &[(&str, &[&str])], clause_outputs: &[(&str, &str)]) {
        let text = fs::read_to_string(clause_dir().join(file)).expect("clause set");
        let set: Value = serde_json::from_str(&text).expect("json");
        let catalog = set["outputCatalog"].as_object().expect("output catalog");
        let actual_keys: Vec<&str> = catalog.keys().map(String::as_str).collect();
        let mut expected_keys: Vec<&str> = expected.iter().map(|(name, _)| *name).collect();
        expected_keys.sort_unstable();
        assert_eq!(actual_keys, expected_keys, "{file} output keys are stable");
        for (output_name, required) in expected {
            let producers: Vec<&str> = catalog[*output_name]["producers"]
                .as_array()
                .unwrap_or_else(|| panic!("{file} output {output_name} must declare producers"))
                .iter()
                .map(|producer| producer.as_str().expect("producer kind"))
                .collect();
            assert_eq!(&producers, required, "{file} output {output_name}");
        }

        let clauses = set["clauses"].as_array().expect("clauses");
        assert!(!clauses.is_empty(), "{file} clauses are non-empty");
        let actual_clause_ids: BTreeSet<&str> = clauses
            .iter()
            .map(|clause| clause["id"].as_str().expect("clause id"))
            .collect();
        for (clause_id, output_name) in clause_outputs {
            assert!(
                actual_clause_ids.contains(clause_id),
                "{file} clause {clause_id} remains present"
            );
            let clause = clauses
                .iter()
                .find(|clause| clause["id"] == *clause_id)
                .expect("named stable clause");
            let expected_outputs = clause["expectedOutputs"]
                .as_array()
                .expect("expected outputs");
            assert_eq!(
                expected_outputs,
                &[Value::String((*output_name).to_string())],
                "{file} clause {clause_id} has only its expected output"
            );
        }
        for clause in clauses {
            let expected_outputs = clause["expectedOutputs"]
                .as_array()
                .expect("expected outputs");
            assert!(
                !expected_outputs.is_empty(),
                "{file} clause {} expectedOutputs is non-empty",
                clause["id"]
            );
            for output in expected_outputs {
                let output_name = output.as_str().expect("output name");
                assert!(
                    catalog.contains_key(output_name),
                    "{file} clause {} names missing output {output_name}",
                    clause["id"]
                );
            }
        }
    }

    verify_catalog(
        "nist-ssdf-1.1.json",
        &[("practice-implementation", &["run", "customer-artifact"])],
        &[
            ("PO.2.2", "practice-implementation"),
            ("PW.8.2", "practice-implementation"),
        ],
    );
    verify_catalog(
        "cisa-ssd-attestation-1.0.json",
        &[("attestation-evidence", &["run", "customer-artifact"])],
        &[
            ("1a", "attestation-evidence"),
            ("4c", "attestation-evidence"),
        ],
    );
    verify_catalog(
        "nist-csf-2.0.json",
        &[
            (
                "control-implementation",
                &["run", "scan", "customer-artifact"],
            ),
            ("policy-documentation", &["customer-artifact"]),
        ],
        &[
            ("GV.OC-01", "control-implementation"),
            ("GV.PO-01", "policy-documentation"),
            ("GV.PO-02", "policy-documentation"),
        ],
    );
    verify_catalog(
        "nist-sp800-53-5.2.0.json",
        &[
            (
                "control-implementation",
                &["run", "scan", "customer-artifact"],
            ),
            ("policy-documentation", &["customer-artifact"]),
        ],
        &[
            ("AC-2", "control-implementation"),
            ("PL-1", "policy-documentation"),
            ("AT-1", "policy-documentation"),
        ],
    );
    verify_catalog(
        "eu-cra-2024-2847.json",
        &[
            ("risk-assessment", &["customer-artifact"]),
            ("product-security", &["run", "scan", "customer-artifact"]),
            ("component-inventory", &["run", "scan", "customer-artifact"]),
            (
                "vulnerability-handling",
                &["run", "scan", "customer-artifact"],
            ),
            ("vulnerability-disclosure-policy", &["customer-artifact"]),
            ("release-evidence", &["run", "scan", "customer-artifact"]),
            ("reporting-evidence", &["customer-artifact"]),
            ("technical-documentation", &["customer-artifact"]),
            ("conformity-assessment", &["customer-artifact"]),
            ("signed-declaration", &["customer-artifact"]),
            ("market-surveillance-records", &["customer-artifact"]),
        ],
        &[
            ("Art13(3)", "risk-assessment"),
            ("Art13(21)", "market-surveillance-records"),
            ("Art14(5)", "reporting-evidence"),
            ("Art14(2)(a)", "reporting-evidence"),
            ("Annex-I.II.5", "vulnerability-disclosure-policy"),
        ],
    );
    verify_catalog(
        "nis2-2024-2690.json",
        &[
            (
                "risk-management-evidence",
                &["run", "scan", "customer-artifact"],
            ),
            ("risk-policy", &["customer-artifact"]),
            ("governance-records", &["customer-artifact"]),
            ("incident-report", &["customer-artifact"]),
        ],
        &[
            ("20.1", "governance-records"),
            ("20.2", "governance-records"),
            ("21.2.a", "risk-policy"),
            ("23.1", "incident-report"),
            ("2690.Annex.1", "risk-policy"),
        ],
    );
    verify_catalog(
        "nerc-cip-software-2026.json",
        &[
            ("baseline-records", &["customer-artifact"]),
            ("release-records", &["run", "scan", "customer-artifact"]),
            (
                "patch-source-records",
                &[
                    "run",
                    "scan",
                    "customer-artifact",
                    "repository-record:patch_source",
                ],
            ),
            (
                "patch-evaluation-records",
                &[
                    "run",
                    "scan",
                    "customer-artifact",
                    "repository-record:patch_evaluation",
                ],
            ),
            (
                "patch-action-records",
                &[
                    "run",
                    "scan",
                    "customer-artifact",
                    "repository-record:patch_decision",
                ],
            ),
            (
                "patch-plan-records",
                &[
                    "run",
                    "scan",
                    "customer-artifact",
                    "repository-record:patch_decision",
                ],
            ),
            (
                "vulnerability-assessment-records",
                &[
                    "run",
                    "scan",
                    "customer-artifact",
                    "repository-record:vulnerability_assessment",
                ],
            ),
            ("supplier-evidence", &["customer-artifact"]),
            ("incident-notices", &["customer-artifact"]),
        ],
        &[
            ("CIP-013-2-R2", "supplier-evidence"),
            ("CIP-010-4-R1.4", "baseline-records"),
            ("CIP-010-4-R1.5", "baseline-records"),
            ("CIP-007-6-R2.1", "patch-source-records"),
            ("CIP-007-6-R2.2", "patch-evaluation-records"),
            ("CIP-007-6-R2.4", "patch-plan-records"),
            ("CIP-010-4-R3", "vulnerability-assessment-records"),
        ],
    );
    // CIP-007-6 R2.3 lists release records beside its patch output.
    let text = fs::read_to_string(clause_dir().join("nerc-cip-software-2026.json")).expect("set");
    let set: Value = serde_json::from_str(&text).expect("set JSON");
    let apply = set["clauses"]
        .as_array()
        .expect("clauses")
        .iter()
        .find(|clause| clause["id"] == "CIP-007-6-R2.3")
        .expect("CIP-007-6-R2.3");
    assert_eq!(
        apply["expectedOutputs"],
        serde_json::json!(["patch-action-records", "release-records"])
    );
    verify_catalog(
        "dod-cmmc-level-2.json",
        &[
            ("implementation-evidence", &["customer-artifact"]),
            ("access-administration-records", &["customer-artifact"]),
            ("assessment-records", &["customer-artifact"]),
            (
                "configuration-administration-records",
                &["customer-artifact"],
            ),
            ("incident-records", &["customer-artifact"]),
            ("log-review-records", &["customer-artifact"]),
            ("maintenance-records", &["customer-artifact"]),
            ("media-protection-records", &["customer-artifact"]),
            ("network-protection-records", &["customer-artifact"]),
            ("other-systems-evidence", &["customer-artifact"]),
            ("personnel-records", &["customer-artifact"]),
            ("physical-protection-records", &["customer-artifact"]),
            ("system-monitoring-records", &["customer-artifact"]),
            ("training-records", &["customer-artifact"]),
        ],
        &[
            ("CA.L2-3.12.4", "assessment-records"),
            ("SC.L2-3.13.6", "network-protection-records"),
        ],
    );
    verify_catalog(
        "owasp-asvs-5.0.0.json",
        &[("verification-record", &["run", "scan", "customer-artifact"])],
        &[("V1.1.1", "verification-record")],
    );
}

#[trace("FR-058-AC-3")]
#[test]
fn a_patch_clause_lists_only_the_record_type_that_can_show_it() {
    let text = fs::read_to_string(clause_dir().join("nerc-cip-software-2026.json")).expect("set");
    let set: Value = serde_json::from_str(&text).expect("set JSON");
    let catalog = &set["outputCatalog"];
    let mut listed = Vec::new();
    for clause in set["clauses"].as_array().expect("clauses") {
        for output in clause["expectedOutputs"].as_array().expect("outputs") {
            let output = output.as_str().expect("output id");
            for producer in catalog[output]["producers"].as_array().expect("producers") {
                let producer = producer.as_str().expect("producer");
                if let Some(kind) = producer.strip_prefix("repository-record:") {
                    listed.push((clause["id"].as_str().expect("clause id"), kind));
                }
            }
        }
    }
    assert_eq!(
        listed,
        [
            ("CIP-010-4-R3", "vulnerability_assessment"),
            ("CIP-007-6-R2.1", "patch_source"),
            ("CIP-007-6-R2.2", "patch_evaluation"),
            ("CIP-007-6-R2.3", "patch_decision"),
            ("CIP-007-6-R2.4", "patch_decision"),
        ]
    );
}

#[trace("FR-058-AC-2")]
#[test]
#[ignore = "needs PACKAGE_CONSUMER; run `make consumer-acceptance`"]
fn discharge_accepts_declared_kind_and_refuses_wrong_kind() {
    let consumer = package_consumer();
    let module = clause_only_module("clauses-producer-discharge");
    let binding = evaluate(&module, ("eu", "cra-2024-2847", "2024-11-20-data2"), None);
    let work = scratch("producer-discharge");
    let home = work.join("ix-home");
    let repo = work.join("repo");
    let set_module = work.join("security-module");
    fs::create_dir_all(home.join("modules")).expect("IX home");
    fs::create_dir_all(&repo).expect("repository");
    fs::create_dir_all(set_module.join("clauses")).expect("module clause directory");
    for (source, name) in [
        ("eu-cra-2024-2847.json", "cra.json"),
        ("nis2-2024-2690.json", "nis2.json"),
        ("nist-csf-2.0.json", "csf.json"),
        ("nist-sp800-53-5.2.0.json", "sp800-53.json"),
    ] {
        fs::copy(
            clause_dir().join(source),
            set_module.join("clauses").join(name),
        )
        .expect("copy clause set");
    }
    fs::write(
        set_module.join("manifest.yaml"),
        "name: test-security-producers\nversion: 0.1.0\nclause_sets:\n  - clauses/cra.json\n  - clauses/nis2.json\n  - clauses/csf.json\n  - clauses/sp800-53.json\n",
    )
    .expect("module manifest");
    let quoin = quoin();
    let installed = Command::new(&quoin)
        .args(["module", "install"])
        .arg(format!("path:{}", set_module.display()))
        .env("IX_HOME", &home)
        .output()
        .expect("run Quoin");
    assert!(
        installed.status.success(),
        "{}",
        String::from_utf8_lossy(&installed.stderr)
    );

    let artifact = repo.join("artifact.json");
    fs::write(
        &artifact,
        r#"{"artifactId":"CRA-Report-1","title":"Synthetic CRA report","location":"offline://cra/report-1","suppliedBy":"Synthetic product owner","suppliedAt":"2026-12-01T00:00:00Z"}"#,
    )
    .expect("artifact fixture");
    let retained = Command::new(&quoin)
        .args(["evidence", "record-customer-artifact", "--repo"])
        .arg(&repo)
        .arg("--artifact")
        .arg(&artifact)
        .env("IX_HOME", &home)
        .output()
        .expect("retain fixture");
    assert!(
        retained.status.success(),
        "{}",
        String::from_utf8_lossy(&retained.stderr)
    );
    let customer_artifacts = repo.join("spec/evidence/customer-artifacts");
    let stored_artifact = fs::read_dir(&customer_artifacts)
        .expect("Quoin customer-artifact store")
        .map(|entry| entry.expect("customer artifact entry").path())
        .find(|path| path.is_file())
        .expect("Quoin retained the customer artifact");
    let evidence_ref = format!(
        "evidence://customer-artifacts/{}",
        stored_artifact
            .file_stem()
            .expect("retained artifact filename")
            .to_string_lossy()
    );

    let run_dir = repo.join("spec/evidence/runs/SUITE-1");
    fs::create_dir_all(&run_dir).expect("run evidence directory");
    fs::write(
        run_dir.join("wrong-kind.json"),
        serde_json::json!({
            "schemaVersion": 1,
            "suite": "SUITE-1",
            "tool": "fixture-runner 1.0.0",
            "evidenceKind": "Unit",
            "timestamp": "2026-12-01T00:00:00Z",
            "entries": [{"symbol": "fixture::checks::one", "outcome": "pass"}]
        })
        .to_string(),
    )
    .expect("valid wrong-kind run record");
    let scan_dir = repo.join("spec/evidence/scans/SUITE-1");
    fs::create_dir_all(&scan_dir).expect("scan evidence directory");
    fs::write(scan_dir.join("policy-scan.json"), "{}").expect("valid scan record");
    let binding_path = work.join("binding.json");
    fs::write(
        &binding_path,
        serde_json::to_vec(&binding).expect("binding JSON"),
    )
    .expect("write binding");

    for (name, reference, expected) in [
        ("accepted", evidence_ref.as_str(), "attested"),
        ("wrong-kind", "evidence://runs/SUITE-1/wrong-kind", "open"),
    ] {
        let facts = work.join(format!("{name}-facts.json"));
        fs::write(
            &facts,
            serde_json::json!([{
                "kind": "direct",
                "clauseId": "Art14(2)(a)",
                "evidenceRefs": [reference],
                "attestation": {"attestedBy":"synthetic-owner", "authority":"quality-lead", "attestedAt":"2026-12-01T00:00:00Z", "expiresAt":"2027-01-01T00:00:00Z"}
            }]).to_string(),
        )
        .expect("write discharge facts");
        let output = Command::new(&consumer)
            .args(["discharge", "--binding"])
            .arg(&binding_path)
            .args(["--repo"])
            .arg(&repo)
            .arg("--facts")
            .arg(&facts)
            .args(["--as-of", "2026-12-15T00:00:00Z", "--json"])
            .env("IX_HOME", &home)
            .output()
            .expect("run the discharge");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let result: Value = serde_json::from_slice(&output.stdout).expect("discharge JSON");
        assert!(
            result["binding"][expected]
                .as_array()
                .is_some_and(|items| !items.is_empty()),
            "{name}: {result}"
        );
        if name == "accepted" {
            assert!(
                result.to_string().contains("its content is not judged"),
                "{result}"
            );
        }
        if name == "wrong-kind" {
            assert!(result.to_string().contains("kind-not-expected"), "{result}");
        }
    }

    for (authority, set, version, clause_id, context) in [
        (
            "eu",
            "cra-2024-2847",
            "2024-11-20-data2",
            "Annex-I.II.5",
            None,
        ),
        (
            "eu",
            "nis2-2024-2690",
            "2024-10-17-data2",
            "21.2.a",
            Some("entity-type=essential"),
        ),
        ("nist", "csf", "2.0", "GV.PO-01", None),
        ("nist", "sp800-53", "5.2.0", "PL-1", Some("baseline=low")),
    ] {
        let policy_binding = evaluate(&module, (authority, set, version), context);
        let policy_binding_path = work.join(format!("{clause_id}-binding.json"));
        fs::write(
            &policy_binding_path,
            serde_json::to_vec(&policy_binding).expect("binding JSON"),
        )
        .expect("write binding");
        let policy_facts = work.join(format!("{clause_id}-facts.json"));
        fs::write(
            &policy_facts,
            serde_json::json!([{
                "kind": "direct",
                "clauseId": clause_id,
                "evidenceRefs": ["evidence://scans/SUITE-1/policy-scan"],
                "attestation": {"attestedBy":"synthetic-owner", "authority":"quality-lead", "attestedAt":"2026-12-01T00:00:00Z", "expiresAt":"2027-01-01T00:00:00Z"}
            }]).to_string(),
        )
        .expect("write policy facts");
        let output = Command::new(&consumer)
            .args(["discharge", "--binding"])
            .arg(&policy_binding_path)
            .args(["--repo"])
            .arg(&repo)
            .arg("--facts")
            .arg(&policy_facts)
            .args(["--as-of", "2026-12-15T00:00:00Z", "--json"])
            .env("IX_HOME", &home)
            .output()
            .expect("run the policy discharge");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let result: Value = serde_json::from_slice(&output.stdout).expect("policy discharge JSON");
        let clause = result["binding"]["open"]
            .as_array()
            .expect("open clauses")
            .iter()
            .find(|entry| entry["clauseId"] == clause_id)
            .unwrap_or_else(|| {
                panic!("{clause_id}: scan must not discharge authored policy: {result}")
            });
        assert!(
            clause["reason"]
                .as_str()
                .expect("open reason")
                .contains("kind-not-expected"),
            "{clause_id}: {result}"
        );
    }
}
