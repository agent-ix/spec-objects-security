//! The NERC CIP access and logging clause set (FR-071). The expected clauses
//! come from the applicable systems of each part of the four standards.

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use ix_trace_rs::trace;
use serde_json::Value;
use support::{quire, root, scratch};

const FILE: &str = "nerc-cip-access-logging-2026.json";
const VERSION: &str = "2026-12-23";

/// High impact systems, and medium impact systems.
const HIGH_AND_MEDIUM: [&str; 6] = [
    "CIP-005-7-R1.1",
    "CIP-005-7-R1.3",
    "CIP-007-6-R4.1",
    "CIP-007-6-R5.2",
    "CIP-007-6-R5.4",
    "CIP-007-6-R5.5",
];

/// High and medium impact systems, each only with external routable
/// connectivity.
const HIGH_AND_MEDIUM_WITH_CONNECTIVITY: [&str; 1] = ["CIP-005-7-R1.2"];

/// High impact systems, and medium impact systems with external routable
/// connectivity.
const HIGH_OR_CONNECTED_MEDIUM: [&str; 18] = [
    "CIP-004-7-R4.1",
    "CIP-004-7-R4.2",
    "CIP-004-7-R4.3",
    "CIP-004-7-R5.1",
    "CIP-004-7-R5.2",
    "CIP-004-7-R6.1",
    "CIP-004-7-R6.2",
    "CIP-004-7-R6.3",
    "CIP-005-7-R2.1",
    "CIP-005-7-R2.2",
    "CIP-005-7-R2.3",
    "CIP-005-7-R2.4",
    "CIP-005-7-R2.5",
    "CIP-005-7-R3.1",
    "CIP-005-7-R3.2",
    "CIP-007-6-R4.2",
    "CIP-007-6-R5.3",
    "CIP-007-6-R5.6",
];

/// High impact systems, and medium impact systems at a control center.
const HIGH_OR_MEDIUM_AT_CONTROL_CENTER: [&str; 3] =
    ["CIP-005-7-R1.5", "CIP-007-6-R4.3", "CIP-007-6-R5.7"];

/// High impact systems, and medium impact systems at a control center or with
/// external routable connectivity.
const HIGH_OR_MEDIUM_AT_EITHER: [&str; 1] = ["CIP-007-6-R5.1"];

const HIGH_ONLY: [&str; 3] = ["CIP-004-7-R5.3", "CIP-004-7-R5.4", "CIP-007-6-R4.4"];

/// High and medium impact systems with dial-up connectivity.
const HIGH_AND_MEDIUM_WITH_DIAL_UP: [&str; 1] = ["CIP-005-7-R1.4"];

const LOW: [&str; 5] = [
    "CIP-003-9-R1.2",
    "CIP-003-9-A1-3.1",
    "CIP-003-9-A1-6.1",
    "CIP-003-9-A1-6.2",
    "CIP-003-9-A1-6.3",
];

const LOW_WITH_DIAL_UP: [&str; 1] = ["CIP-003-9-A1-3.2"];

fn every_id() -> BTreeSet<&'static str> {
    [
        &HIGH_AND_MEDIUM[..],
        &HIGH_AND_MEDIUM_WITH_CONNECTIVITY,
        &HIGH_OR_CONNECTED_MEDIUM,
        &HIGH_OR_MEDIUM_AT_CONTROL_CENTER,
        &HIGH_OR_MEDIUM_AT_EITHER,
        &HIGH_ONLY,
        &HIGH_AND_MEDIUM_WITH_DIAL_UP,
        &LOW,
        &LOW_WITH_DIAL_UP,
    ]
    .concat()
    .into_iter()
    .collect()
}

/// The clauses that bind a utility with these values.
fn expected(rating: &str, connected: bool, center: bool, dial_up: bool) -> BTreeSet<&'static str> {
    let high = rating == "high";
    let medium = rating == "medium";
    let mut ids: Vec<&'static str> = Vec::new();
    if high || medium {
        ids.extend(HIGH_AND_MEDIUM);
        if connected {
            ids.extend(HIGH_AND_MEDIUM_WITH_CONNECTIVITY);
        }
        if high || connected {
            ids.extend(HIGH_OR_CONNECTED_MEDIUM);
        }
        if high || center {
            ids.extend(HIGH_OR_MEDIUM_AT_CONTROL_CENTER);
        }
        if high || center || connected {
            ids.extend(HIGH_OR_MEDIUM_AT_EITHER);
        }
        if high {
            ids.extend(HIGH_ONLY);
        }
        if dial_up {
            ids.extend(HIGH_AND_MEDIUM_WITH_DIAL_UP);
        }
    }
    if rating == "low" {
        ids.extend(LOW);
        if dial_up {
            ids.extend(LOW_WITH_DIAL_UP);
        }
    }
    ids.into_iter().collect()
}

fn set() -> Value {
    let path = root().join("spec_objects_security/clauses").join(FILE);
    let text =
        fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    serde_json::from_str(&text).expect("clause set JSON")
}

/// A module that holds only the shipped set.
fn module(name: &str) -> PathBuf {
    let directory = scratch(name);
    fs::create_dir_all(directory.join("clauses")).expect("clauses directory");
    fs::copy(
        root().join("spec_objects_security/clauses").join(FILE),
        directory.join("clauses").join(FILE),
    )
    .expect("copy the set");
    fs::write(
        directory.join("manifest.yaml"),
        format!(
            "manifest_version: 1.0.0\nname: staged-clause-sets\nversion: 0.0.1\nclause_sets:\n- clauses/{FILE}\n"
        ),
    )
    .expect("manifest");
    directory
}

/// Each clause with its outcome and the dimensions that its reasons name.
fn evaluate(module: &Path, context: &[(&str, &str)]) -> BTreeMap<String, (String, Vec<String>)> {
    let mut command = Command::new(quire());
    command
        .args(["clauses", "evaluate", "--json", "--module"])
        .arg(module)
        .args(["--authority", "nerc", "--set", "cip-access-logging"])
        .args(["--version", VERSION]);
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

fn with_outcome<'a>(
    outcomes: &'a BTreeMap<String, (String, Vec<String>)>,
    wanted: &str,
) -> BTreeSet<&'a str> {
    outcomes
        .iter()
        .filter(|(_, (outcome, _))| outcome == wanted)
        .map(|(id, _)| id.as_str())
        .collect()
}

#[trace("FR-071-AC-1")]
#[test]
fn the_set_holds_each_part_of_the_selection() {
    let set = set();
    let clauses = set["clauses"].as_array().expect("clauses");
    let ids: BTreeSet<&str> = clauses
        .iter()
        .map(|clause| clause["id"].as_str().expect("clause id"))
        .collect();
    assert_eq!(ids, every_id());
    assert_eq!(ids.len(), clauses.len(), "a clause id twice");
    assert_eq!(ids.len(), 39);
    for clause in clauses {
        assert!(clause["text"].is_null(), "quoted standard text");
    }
}

#[trace("FR-071-AC-2")]
#[test]
fn each_value_binds_the_parts_that_apply_to_it() {
    let module = module("nerc-access-values");
    let yes_no = |value: bool| if value { "yes" } else { "no" };
    for rating in ["high", "medium", "low", "none"] {
        for connected in [false, true] {
            for center in [false, true] {
                for dial_up in [false, true] {
                    let context = [
                        ("responsible-entity", "utility"),
                        ("impact-rating", rating),
                        ("external-routable-connectivity", yes_no(connected)),
                        ("control-center", yes_no(center)),
                        ("dial-up-connectivity", yes_no(dial_up)),
                    ];
                    let outcomes = evaluate(&module, &context);
                    assert_eq!(
                        with_outcome(&outcomes, "binding"),
                        expected(rating, connected, center, dial_up),
                        "{context:?}"
                    );
                    assert_eq!(
                        with_outcome(&outcomes, "unresolved"),
                        BTreeSet::new(),
                        "{context:?}"
                    );
                }
            }
        }
    }

    // A high impact system needs no control center value, and needs the
    // connectivity value only for the parts that the standards limit by it.
    let outcomes = evaluate(
        &module,
        &[("responsible-entity", "utility"), ("impact-rating", "high")],
    );
    assert_eq!(
        with_outcome(&outcomes, "unresolved"),
        BTreeSet::from(["CIP-005-7-R1.2", "CIP-005-7-R1.4"])
    );
    assert_eq!(
        with_outcome(&outcomes, "binding"),
        expected("high", false, false, false)
    );
}

#[trace("FR-071-AC-3")]
#[test]
fn without_a_rating_nothing_binds_and_nothing_is_dropped() {
    let module = module("nerc-access-rating");
    let unrated = evaluate(&module, &[("responsible-entity", "utility")]);
    assert_eq!(with_outcome(&unrated, "unresolved"), every_id());
    for (id, (_, dimensions)) in &unrated {
        assert!(
            dimensions.iter().any(|name| name == "impact-rating"),
            "{id}: {dimensions:?}"
        );
    }
    for context in [
        [("responsible-entity", "utility"), ("impact-rating", "none")],
        [
            ("responsible-entity", "supplier"),
            ("impact-rating", "high"),
        ],
    ] {
        let outcomes = evaluate(&module, &context);
        assert_eq!(with_outcome(&outcomes, "not_binding"), every_id());
    }
    let supplier = evaluate(&module, &[("responsible-entity", "supplier")]);
    assert_eq!(with_outcome(&supplier, "not_binding"), every_id());
}

#[trace("FR-071-AC-4")]
#[test]
fn the_set_names_its_sources_and_that_nobody_verified_it() {
    let set = set();
    assert_eq!(set["version"], VERSION);
    assert_eq!(set["rights"]["structure"], "citation_only");
    assert_eq!(set["rights"]["text"], "original");
    assert_eq!(
        set["scope"]["comparison"]["status"],
        "compared_by_maintainer"
    );
    let selection = set["scope"]["selection"].as_str().expect("selection");
    assert!(
        selection.contains("Not independently verified"),
        "{selection}"
    );
    for statement in ["mandatory and subject to enforcement", "2028-06-30"] {
        assert!(selection.contains(statement), "{statement}: {selection}");
    }
    let method = set["scope"]["comparison"]["method"]
        .as_str()
        .expect("method");
    for date in [
        "2026-04-01",
        "2024-01-01",
        "2022-10-01",
        "2016-07-01",
        "2028-06-30",
    ] {
        assert!(method.contains(date), "{date}: {method}");
    }
    let edition = set["scope"]["comparison"]["edition"]
        .as_str()
        .expect("edition");
    for standard in ["CIP-003-9", "CIP-004-7", "CIP-005-7", "CIP-007-6"] {
        let identifier = set["source"]["identifier"].as_str().expect("identifier");
        assert!(identifier.contains(standard), "{identifier}");
        let address = format!(
            "https://www.nerc.com/globalassets/standards/reliability-standards/cip/{}.pdf",
            standard.to_lowercase()
        );
        assert!(edition.contains(&address), "{address}: {edition}");
    }
}

#[trace("FR-071-AC-5")]
#[test]
fn a_title_keeps_the_reach_of_its_requirement() {
    let set = set();
    let expected: [(&str, &[&str]); 5] = [
        (
            "CIP-003-9-R1.2",
            &[
                "awareness",
                "physical security",
                "electronic access",
                "incident response",
                "portable devices and media",
                "vendor electronic remote access",
                "CIP Exceptional Circumstances",
            ],
        ),
        (
            "CIP-005-7-R3.1",
            &[
                "vendor-initiated remote connections",
                "electronic access control or monitoring",
                "physical access control",
            ],
        ),
        (
            "CIP-005-7-R3.2",
            &[
                "vendor-initiated remote connections",
                "electronic access control or monitoring",
                "physical access control",
            ],
        ),
        (
            "CIP-004-7-R5.4",
            &["within 30 days", "within 10 calendar days after"],
        ),
        ("CIP-007-6-R5.6", &["password alone"]),
    ];
    for (id, statements) in expected {
        let title = set["clauses"]
            .as_array()
            .expect("clauses")
            .iter()
            .find(|clause| clause["id"] == id)
            .and_then(|clause| clause["title"].as_str())
            .unwrap_or_else(|| panic!("{id} has a title"));
        for statement in statements {
            assert!(title.contains(statement), "{id}: {statement}: {title}");
        }
    }
}
