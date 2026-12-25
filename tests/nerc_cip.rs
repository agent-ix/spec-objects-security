//! Citation-only NERC CIP software clauses and evidence-profile contract.
mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::process::Command;

use ix_trace_rs::trace;
use saphyr::{LoadableYamlNode, Yaml};
use serde_json::Value;
use support::consumer::{Workspace, client_gaps, document, docx_row, gaps, index_row, outcomes};
use support::{docx, quire, root, scratch};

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

/// Each clause of the set with its outcome and the dimensions its reasons name.
fn evaluate(context: &[(&str, &str)]) -> BTreeMap<String, (String, Vec<String>)> {
    let directory = scratch("nerc-rating");
    let file = "nerc-cip-software-2026.json";
    fs::create_dir_all(directory.join("clauses")).expect("clauses directory");
    fs::copy(
        root().join(MODULE).join("clauses").join(file),
        directory.join("clauses").join(file),
    )
    .expect("copy the set");
    fs::write(
        directory.join("manifest.yaml"),
        format!(
            "manifest_version: 1.0.0\nname: staged-clause-sets\nversion: 0.0.1\nclause_sets:\n- clauses/{file}\n"
        ),
    )
    .expect("manifest");
    let mut command = Command::new(quire());
    command
        .args(["clauses", "evaluate", "--json", "--module"])
        .arg(&directory)
        .args(["--authority", "nerc", "--set", SET])
        .args(["--version", "2026-12-23-data2"]);
    for (dimension, value) in context {
        command.arg("--context").arg(format!("{dimension}={value}"));
    }
    let output = command.output().expect("run Quire; run `make modules`");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: Value = serde_json::from_slice(&output.stdout).expect("evaluation JSON");
    report["clauses"]
        .as_array()
        .expect("clauses")
        .iter()
        .map(|clause| {
            let dimensions = clause["reasons"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|reason| reason["dimension"].as_str().expect("dimension").to_owned())
                .collect();
            (
                clause["clauseId"].as_str().expect("id").to_owned(),
                (
                    clause["outcome"].as_str().expect("outcome").to_owned(),
                    dimensions,
                ),
            )
        })
        .collect()
}

#[trace("FR-049-AC-7")]
#[test]
fn the_impact_rating_decides_which_cip_clauses_bind_a_utility() {
    let utility =
        |rating| evaluate(&[("responsible-entity", "utility"), ("impact-rating", rating)]);
    let count = |outcomes: &BTreeMap<String, (String, Vec<String>)>, wanted: &str| {
        outcomes
            .values()
            .filter(|(outcome, _)| outcome == wanted)
            .count()
    };

    let unrated = evaluate(&[("responsible-entity", "utility")]);
    assert_eq!(count(&unrated, "unresolved"), 20, "{unrated:?}");
    for (id, (_, dimensions)) in &unrated {
        assert_eq!(dimensions, &["impact-rating"], "{id}");
    }
    assert_eq!(count(&utility("high"), "binding"), 20);
    let medium = utility("medium");
    assert_eq!(count(&medium, "binding"), 18, "{medium:?}");
    for id in HIGH_IMPACT_ONLY {
        assert_eq!(medium[id].0, "not_binding", "{id}");
    }
    for rating in ["low", "none"] {
        assert_eq!(count(&utility(rating), "not_binding"), 20, "{rating}");
    }
    for context in [
        &[("responsible-entity", "supplier")][..],
        &[
            ("responsible-entity", "supplier"),
            ("impact-rating", "high"),
        ],
    ] {
        assert_eq!(count(&evaluate(context), "not_binding"), 20, "{context:?}");
    }
}

#[trace("FR-049-AC-2", "FR-049-AC-3")]
#[test]
#[ignore = "needs PACKAGE_CONSUMER; run `make consumer-acceptance`"]
fn utility_consumer_exports_applicability_and_missing_evidence() {
    const NAME: &str = "nerc-cip-software-2026";
    const KEY: [&str; 3] = ["nerc", SET, "2026-12-23-data2"];
    let work = scratch("nerc-consumer");
    let workspace = Workspace::new(&work, |repository| {
        fs::create_dir(repository.join("spec")).expect("scope");
        fs::write(repository.join("spec/README.md"), "# Fictional utility\n")
            .expect("write the scope");
    });
    let select =
        |context: &str| workspace.evaluate(&format!("profile: {NAME}\ncontext:\n{context}"));
    let utility = "  responsible-entity: utility\n";

    let (evaluation, _) = select(utility);
    for (clause, outcome) in outcomes(&evaluation, KEY) {
        assert_eq!(outcome, "unresolved", "{clause} without a rating");
    }
    for rating in ["low", "\"none\""] {
        let (evaluation, _) = select(&format!("{utility}  impact-rating: {rating}\n"));
        for (clause, outcome) in outcomes(&evaluation, KEY) {
            assert_eq!(outcome, "not_binding", "{clause} at {rating}");
        }
    }

    let (evaluation, applicability) = select(&format!(
        "{utility}  impact-rating: high\n  external-routable-connectivity: \"yes\"\n  control-center: \"no\"\n  dial-up-connectivity: \"no\"\n"
    ));
    assert_eq!(evaluation["schemaVersion"], "source-profile-evaluation-v1");
    let set = clause_set();
    let clauses = set["clauses"].as_array().expect("clauses");
    let binding = outcomes(&evaluation, KEY);
    assert_eq!(binding.len(), clauses.len());
    for (clause, outcome) in binding {
        assert_eq!(outcome, "binding", "{clause} for a high impact utility");
    }

    let (report, index) = workspace.generate(NAME, &applicability);
    let package = document(&report, "DOS-PKG");
    assert_eq!(package["status"], "incomplete");
    let release: Vec<_> = gaps(document(&report, "DOS-REL"))
        .iter()
        .map(|gap| gap["gap_kind"].as_str().expect("gap kind"))
        .collect();
    assert!(release.contains(&"no_snapshot"), "{report}");
    assert!(release.contains(&"no_release_verify_input"), "{report}");
    let missing: BTreeSet<_> = client_gaps(package)
        .into_iter()
        .map(|(_, item)| item)
        .collect();
    for item in [
        "controlled-system-scope",
        "signed-release-evidence",
        "utility-supply-chain-plan",
        "supplier-product-evidence",
        "sbom-and-vulnerability-findings",
    ] {
        assert!(missing.contains(item), "no gap for {item}: {package}");
    }
    let sections = [
        "configuration",
        "patch-management",
        "supply-chain",
        "access-management",
        "electronic-access",
        "system-access-and-logging",
        "incident-reporting",
    ];
    for section in sections {
        assert_eq!(index_row(&index, section)[2], "applies", "{section}");
    }
    for clause in clauses {
        let id = clause["id"].as_str().expect("clause id");
        assert!(index.contains(id), "no clause {id} in {index}");
    }
    assert_eq!(index_row(&index, "low-impact-access")[2], "does not apply");
    let docx = workspace.export(NAME, &applicability);
    for section in sections {
        assert_eq!(docx_row(&docx, section)[2], "applies", "{section}");
    }
    let exported: BTreeSet<_> = docx::client_gaps(&docx)
        .into_iter()
        .map(|(_, item)| item)
        .collect();
    assert_eq!(
        exported,
        missing.iter().map(|item| (*item).to_owned()).collect(),
        "client gaps in the DOCX"
    );

    let (evaluation, applicability) = select("  responsible-entity: supplier\n");
    for (clause, outcome) in outcomes(&evaluation, KEY) {
        assert_eq!(outcome, "not_binding", "{clause} for a supplier");
    }
    let (report, index) = workspace.generate(NAME, &applicability);
    let missing: BTreeSet<_> = client_gaps(document(&report, "DOS-PKG"))
        .into_iter()
        .collect();
    assert_eq!(
        missing,
        BTreeSet::from([
            ("supplier-product-input", "supplier-product-evidence"),
            ("supplier-product-input", "supplier-signed-release-evidence"),
            (
                "supplier-product-input",
                "supplier-sbom-and-vulnerability-findings"
            ),
        ])
    );
    assert_eq!(index_row(&index, "supplier-product-input")[2], "applies");
    for section in sections {
        assert_eq!(index_row(&index, section)[2], "does not apply", "{section}");
    }
    fs::remove_dir_all(work).expect("remove consumer scratch");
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
        "does not apply the external routable connectivity of a system",
        "nerc/cip-access-logging",
        "neither high nor medium impact systems is exempt from all four standards",
        "duties for low impact systems are in CIP-003",
        "must also name a CIP Senior Manager (CIP-003-9 R3)",
        "document any delegation of that authority (R4)",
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
    assert_eq!(sections.len(), 9);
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

/// Each clause of the set: identifier, title, expected outputs, and whether the
/// standard limits it to high impact systems.
const CLAUSES: [(&str, &str, &[&str], bool); 20] = [
    (
        "CIP-010-4-R1.1",
        "Establish a baseline configuration for high and medium impact systems",
        &["baseline-records"],
        false,
    ),
    (
        "CIP-010-4-R1.2",
        "Authorize and document changes from the baseline of high and medium impact systems",
        &["baseline-records", "release-records"],
        false,
    ),
    (
        "CIP-010-4-R1.3",
        "Update the baseline of high and medium impact systems within 30 days of completing a change",
        &["baseline-records"],
        false,
    ),
    (
        "CIP-010-4-R1.4",
        "Determine and verify the security controls that a change to high and medium impact systems could affect",
        &["baseline-records"],
        false,
    ),
    (
        "CIP-010-4-R1.5",
        "Test changes to high impact systems before production where technically feasible",
        &["baseline-records"],
        true,
    ),
    (
        "CIP-010-4-R1.6",
        "Verify software source identity and integrity before a change to high and medium impact systems when the source offers a method",
        &["baseline-records", "release-records"],
        false,
    ),
    (
        "CIP-010-4-R2.1",
        "Monitor high impact systems for baseline changes at least every 35 days and investigate unauthorized changes",
        &["baseline-records"],
        true,
    ),
    (
        "CIP-010-4-R3",
        "Assess high and medium impact systems for vulnerabilities, with active assessments for high impact systems",
        &["vulnerability-assessment-records"],
        false,
    ),
    (
        "CIP-007-6-R2.1",
        "Run a patch management process with identified patch sources for high and medium impact systems",
        &["patch-source-records"],
        false,
    ),
    (
        "CIP-007-6-R2.2",
        "Evaluate released security patches at least every 35 days for high and medium impact systems",
        &["patch-evaluation-records"],
        false,
    ),
    (
        "CIP-007-6-R2.3",
        "Apply applicable patches or plan their mitigation within 35 days of the evaluation for high and medium impact systems",
        &["patch-action-records", "release-records"],
        false,
    ),
    (
        "CIP-007-6-R2.4",
        "Implement each patch mitigation plan for high and medium impact systems within the timeframe in the plan, unless the CIP Senior Manager or delegate approves a revision or extension",
        &["patch-plan-records"],
        false,
    ),
    (
        "CIP-013-2-R1.1",
        "Identify and assess supply-chain risks when planning procurement for high and medium impact systems",
        &["supplier-evidence"],
        false,
    ),
    (
        "CIP-013-2-R1.2",
        "Address applicable supply-chain risks in procurement processes for high and medium impact systems",
        &["supplier-evidence"],
        false,
    ),
    (
        "CIP-013-2-R2",
        "Implement the supply-chain risk management plan for high and medium impact systems",
        &["supplier-evidence"],
        false,
    ),
    (
        "CIP-013-2-R1.2.2",
        "Address coordinated responses to vendor-identified incidents in procurement for high and medium impact systems",
        &["supplier-evidence", "incident-notices"],
        false,
    ),
    (
        "CIP-013-2-R1.2.4",
        "Address vendor disclosure of known vulnerabilities in procurement for high and medium impact systems",
        &["supplier-evidence"],
        false,
    ),
    (
        "CIP-013-2-R1.2.5",
        "Address verification of software and patch integrity and authenticity in procurement for high and medium impact systems",
        &["supplier-evidence", "release-records"],
        false,
    ),
    (
        "CIP-008-6-R1",
        "Document incident response plans for high and medium impact systems, with criteria for reportable incidents and attempts to compromise",
        &["incident-notices"],
        false,
    ),
    (
        "CIP-008-6-R4",
        "Notify required recipients of reportable incidents and of attempts to compromise high and medium impact systems",
        &["incident-notices"],
        false,
    ),
];

#[trace("FR-049-AC-2", "FR-049-AC-7")]
#[test]
fn every_cip_clause_binds_a_utility_not_a_supplier_and_waits_for_an_answer() {
    type Outcome = (&'static str, &'static [&'static str]);
    let expected = |outcome: fn(bool) -> Outcome| {
        CLAUSES
            .iter()
            .map(|(id, _, _, high_only)| {
                let (state, dimensions) = outcome(*high_only);
                let dimensions: Vec<_> = dimensions.iter().map(|d| (*d).to_owned()).collect();
                ((*id).to_owned(), (state.to_owned(), dimensions))
            })
            .collect::<BTreeMap<_, _>>()
    };
    assert_eq!(
        evaluate(&[]),
        expected(|_| ("unresolved", &["responsible-entity", "impact-rating"])),
        "no answer"
    );
    assert_eq!(
        evaluate(&[("responsible-entity", "utility")]),
        expected(|_| ("unresolved", &["impact-rating"])),
        "utility without a rating"
    );
    assert_eq!(
        evaluate(&[("responsible-entity", "utility"), ("impact-rating", "high")]),
        expected(|_| ("binding", &[])),
        "high impact utility"
    );
    assert_eq!(
        evaluate(&[
            ("responsible-entity", "utility"),
            ("impact-rating", "medium")
        ]),
        expected(|high_only| if high_only {
            ("not_binding", &["impact-rating"])
        } else {
            ("binding", &[])
        }),
        "medium impact utility"
    );
    assert_eq!(
        evaluate(&[("responsible-entity", "supplier")]),
        expected(|_| ("not_binding", &["responsible-entity"])),
        "supplier"
    );
}

#[trace("FR-049-AC-1")]
#[test]
fn each_cip_clause_has_its_own_title() {
    let set = clause_set();
    let titles: Vec<_> = set["clauses"]
        .as_array()
        .expect("clauses")
        .iter()
        .map(|clause| (clause["id"].as_str(), clause["title"].as_str()))
        .collect();
    let expected: Vec<_> = CLAUSES
        .iter()
        .map(|(id, title, _, _)| (Some(*id), Some(*title)))
        .collect();
    assert_eq!(titles, expected);
}

#[trace("FR-049-AC-9")]
#[test]
fn every_cip_clause_is_mandatory_with_its_expected_outputs() {
    let set = clause_set();
    let declared: Vec<_> = set["clauses"]
        .as_array()
        .expect("clauses")
        .iter()
        .map(|clause| serde_json::json!([clause["id"], clause["force"], clause["expectedOutputs"]]))
        .collect();
    let expected: Vec<_> = CLAUSES
        .iter()
        .map(|(id, _, outputs, _)| serde_json::json!([id, "mandatory", outputs]))
        .collect();
    assert_eq!(declared, expected);
}

/// The sections of the submission profile that hold clauses of this set: the
/// section, its clauses and its client items.
const SECTIONS: [(&str, &[&str], &[&str]); 4] = [
    (
        "configuration",
        &[
            "CIP-010-4-R1.1",
            "CIP-010-4-R1.2",
            "CIP-010-4-R1.3",
            "CIP-010-4-R1.4",
            "CIP-010-4-R1.5",
            "CIP-010-4-R1.6",
            "CIP-010-4-R2.1",
        ],
        &["controlled-system-scope"],
    ),
    (
        "patch-management",
        &[
            "CIP-010-4-R3",
            "CIP-007-6-R2.1",
            "CIP-007-6-R2.2",
            "CIP-007-6-R2.3",
            "CIP-007-6-R2.4",
        ],
        &["patch-source-and-disposition", "signed-release-evidence"],
    ),
    (
        "supply-chain",
        &[
            "CIP-013-2-R1.1",
            "CIP-013-2-R1.2",
            "CIP-013-2-R2",
            "CIP-013-2-R1.2.2",
            "CIP-013-2-R1.2.4",
            "CIP-013-2-R1.2.5",
        ],
        &[
            "utility-supply-chain-plan",
            "sbom-and-vulnerability-findings",
        ],
    ),
    (
        "incident-reporting",
        &["CIP-008-6-R1", "CIP-008-6-R4"],
        &["qualifying-incident-decisions-and-notices"],
    ),
];

/// The `id` of each entry of a YAML sequence.
fn ids_of(sequence: &Yaml) -> Vec<String> {
    sequence
        .as_sequence()
        .expect("sequence")
        .iter()
        .map(|entry| entry["id"].as_str().expect("id").to_owned())
        .collect()
}

/// The section `id` of the submission profile.
fn section<'a>(profile: &'a Yaml<'static>, id: &str) -> &'a Yaml<'static> {
    profile["sections"]
        .as_sequence()
        .expect("sections")
        .iter()
        .find(|section| section["id"].as_str() == Some(id))
        .unwrap_or_else(|| panic!("no section {id}"))
}

#[trace("FR-049-AC-10")]
#[test]
fn each_cip_clause_sits_in_its_section() {
    let profile = profile();
    for (id, clauses, _) in SECTIONS {
        let held: Vec<_> = section(&profile, id)["clauses"]
            .as_sequence()
            .expect("clause references")
            .iter()
            .filter(|reference| reference["set"]["id"].as_str() == Some(SET))
            .flat_map(|reference| reference["ids"].as_sequence().expect("ids"))
            .map(|clause| clause.as_str().expect("clause id"))
            .collect();
        assert_eq!(held, clauses, "{id}");
    }
}

#[trace("FR-049-AC-10")]
#[test]
fn each_cip_section_asks_for_its_client_items() {
    let profile = profile();
    for (id, _, items) in SECTIONS {
        assert_eq!(
            ids_of(&section(&profile, id)["clientProvided"]),
            items,
            "{id}"
        );
    }
}
