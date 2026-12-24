//! The audit question list format (FR-073) and its example list.

mod support;

use std::collections::BTreeSet;

use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::monitoring::{read_json, validator};
use support::{files, root};

const EXAMPLE: &str = "spec_objects_security/examples/audit-question-list.json";

fn example() -> Value {
    read_json(&root().join(EXAMPLE))
}

/// The example with `value` at `pointer`, or without that member when `None`.
fn changed(pointer: &str, value: Option<Value>) -> Value {
    let mut list = example();
    let (parent, key) = pointer.rsplit_once('/').expect("pointer");
    let object = list
        .pointer_mut(parent)
        .and_then(Value::as_object_mut)
        .unwrap_or_else(|| panic!("no object at {parent}"));
    match value {
        Some(value) => object.insert(key.to_owned(), value),
        None => object.remove(key),
    };
    list
}

fn refuses(changes: impl IntoIterator<Item = (&'static str, Option<Value>)>) {
    let list = validator("AuditQuestionListV1");
    for (pointer, value) in changes {
        let document = changed(pointer, value.clone());
        assert!(!list.is_valid(&document), "{pointer} = {value:?} is valid");
    }
}

#[test]
#[trace("FR-073-AC-1")]
fn the_example_list_is_valid() {
    let list = validator("AuditQuestionListV1");
    let errors: Vec<_> = list
        .iter_errors(&example())
        .map(|error| format!("{}: {error}", error.instance_path()))
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
#[trace("FR-073-AC-2")]
fn a_list_without_its_members_or_with_a_bad_id_is_refused() {
    let question = example()["questions"]["EX-GOV-1"].clone();
    let long = "a".repeat(65);
    refuses([
        ("/schema", None),
        ("/schema", Some(json!("audit-question-list/v2"))),
        ("/title", None),
        ("/title", Some(json!(" "))),
        ("/regulation", None),
        ("/regulation", Some(json!(""))),
        ("/questions", None),
        ("/questions", Some(json!({}))),
        ("/questions", Some(json!([question]))),
        ("/questions", Some(json!({ "": question }))),
        ("/questions", Some(json!({ "-A": question }))),
        ("/questions", Some(json!({ "A 1": question }))),
        ("/questions", Some(json!({ long: question }))),
    ]);
}

#[test]
#[trace("FR-073-AC-3")]
fn a_question_that_is_incomplete_or_carries_an_answer_is_refused() {
    let clause = example()["questions"]["EX-GOV-1"]["clauses"][0].clone();
    refuses([
        ("/questions/EX-GOV-1/text", None),
        ("/questions/EX-GOV-1/text", Some(json!("  "))),
        ("/questions/EX-GOV-1/clauses", None),
        ("/questions/EX-GOV-1/clauses", Some(json!([]))),
        ("/questions/EX-GOV-1/clauses", Some(json!(["20.1"]))),
        (
            "/questions/EX-GOV-1/clauses",
            Some(json!([{ "set": "nis2", "clause": "20.1" }])),
        ),
        ("/questions/EX-GOV-1/clauses", Some(json!([clause, clause]))),
        ("/questions/EX-GOV-1/evidence", None),
        ("/questions/EX-GOV-1/evidence", Some(json!([]))),
        ("/questions/EX-GOV-1/evidence", Some(json!([""]))),
        ("/questions/EX-GOV-1/evidence", Some(json!([" run"]))),
        ("/questions/EX-GOV-1/evidence", Some(json!(["run "]))),
        ("/questions/EX-GOV-1/evidence", Some(json!(["run", "run"]))),
        ("/questions/EX-GOV-1/verdict", Some(json!("conforms"))),
        ("/questions/EX-GOV-1/score", Some(json!(1))),
        ("/score", Some(json!(1))),
    ]);
}

/// The clause sets of this module, by `authority/id@version`.
fn clause_sets() -> Vec<(String, Value)> {
    let dir = root().join("spec_objects_security/clauses");
    files(&dir)
        .iter()
        .map(|file| {
            let set = read_json(&dir.join(file));
            let member = |name: &str| set[name].as_str().expect("clause set key").to_owned();
            let key = format!(
                "{}/{}@{}",
                member("authority"),
                member("id"),
                member("version")
            );
            (key, set)
        })
        .collect()
}

#[test]
#[trace("FR-073-AC-4")]
fn the_example_names_held_clauses_and_their_producer_kinds() {
    let sets = clause_sets();
    let example = example();
    for (id, question) in example["questions"].as_object().expect("questions") {
        let mut producers = BTreeSet::new();
        for reference in question["clauses"].as_array().expect("clauses") {
            let (_, set) = sets
                .iter()
                .find(|(key, _)| reference["set"] == json!(key))
                .unwrap_or_else(|| panic!("{id}: no clause set {}", reference["set"]));
            let clause = set["clauses"]
                .as_array()
                .expect("clauses")
                .iter()
                .find(|clause| clause["id"] == reference["clause"])
                .unwrap_or_else(|| panic!("{id}: no clause {}", reference["clause"]));
            for output in clause["expectedOutputs"].as_array().expect("outputs") {
                let output = output.as_str().expect("output id");
                producers.extend(
                    set["outputCatalog"][output]["producers"]
                        .as_array()
                        .expect("producers")
                        .iter()
                        .filter_map(Value::as_str),
                );
            }
        }
        for kind in question["evidence"].as_array().expect("evidence") {
            let kind = kind.as_str().expect("kind");
            assert!(producers.contains(kind), "{id}: {kind} produces no output");
        }
    }
}
