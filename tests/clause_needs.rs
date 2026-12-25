//! FR-081: the clauses that name the kind of evidence and the facts they need.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use ix_trace_rs::trace;
use serde_json::Value;

/// Clause set, clause, output and kind, with the facts.
type Needs = BTreeMap<[String; 4], BTreeSet<String>>;

fn clause_sets() -> Vec<Value> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("spec_objects_security/clauses");
    let files = fs::read_dir(folder).expect("the clause sets");
    files
        .map(|file| file.unwrap().path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .map(|path| fs::read_to_string(path).unwrap())
        .map(|text| serde_json::from_str(&text).expect("a clause set"))
        .collect()
}

fn text(value: &Value) -> String {
    value.as_str().expect("text").to_owned()
}

/// The code spans of one table cell.
fn names(cell: &str) -> Vec<String> {
    cell.split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect()
}

#[trace("FR-081-AC-1")]
#[test]
fn the_clauses_need_what_the_requirement_lists() {
    let path = "spec/functional/FR-081-clauses-name-the-evidence-they-need.md";
    let requirement = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap();
    let mut listed = Needs::new();
    for row in requirement.lines().filter(|line| line.starts_with("| `")) {
        let cells: Vec<Vec<String>> = row.split('|').skip(1).map(names).collect();
        for clause in &cells[4] {
            let key = [&cells[0][0], clause, &cells[1][0], &cells[2][0]].map(String::clone);
            let facts = cells[3].iter().cloned().collect();
            assert!(
                listed.insert(key, facts).is_none(),
                "{clause} is listed twice"
            );
        }
    }
    assert_eq!(listed.len(), 12);

    let mut declared = Needs::new();
    for set in clause_sets() {
        for clause in set["clauses"].as_array().unwrap() {
            for (output, kinds) in clause["needs"].as_object().into_iter().flatten() {
                for (kind, facts) in kinds.as_object().unwrap() {
                    let key = [
                        text(&set["id"]),
                        text(&clause["id"]),
                        output.clone(),
                        kind.clone(),
                    ];
                    declared.insert(key, facts.as_array().unwrap().iter().map(text).collect());
                }
            }
        }
    }
    assert_eq!(declared, listed);
}

#[trace("FR-081-AC-2")]
#[test]
fn a_clause_needs_facts_only_for_an_output_that_it_expects() {
    for set in clause_sets() {
        for clause in set["clauses"].as_array().unwrap() {
            for output in clause["needs"].as_object().into_iter().flatten() {
                let expected = clause["expectedOutputs"].as_array().unwrap();
                assert!(expected.iter().any(|name| name == output.0), "{clause}");
            }
        }
    }
}
