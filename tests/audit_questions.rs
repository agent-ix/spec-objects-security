//! The audit question list format (FR-073), its example and the shipped lists.

mod support;

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::monitoring::{read_json, validator};
use support::{files, root, scratch};

const EXAMPLE: &str = "spec_objects_security/examples/audit-question-list.json";
const QUESTIONS: &str = "spec_objects_security/questions";
/// The lists FR-073 says the module has.
const SHIPPED: [&str; 3] = ["cra.json", "nerc-cip.json", "nis2.json"];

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

/// The example and every shipped list.
fn lists() -> Vec<PathBuf> {
    let dir = root().join(QUESTIONS);
    let shipped = files(&dir);
    let names: Vec<_> = shipped.iter().map(|file| file.to_string_lossy()).collect();
    assert_eq!(names, SHIPPED);
    let mut lists: Vec<_> = shipped.iter().map(|file| dir.join(file)).collect();
    lists.push(root().join(EXAMPLE));
    lists
}

#[test]
#[trace("FR-073-AC-4")]
fn every_list_names_held_clauses_and_their_producer_kinds() {
    let sets = clause_sets();
    let format = validator("AuditQuestionListV1");
    for path in lists() {
        let name = path.display();
        let list = read_json(&path);
        let errors: Vec<_> = format
            .iter_errors(&list)
            .map(|error| format!("{}: {error}", error.instance_path()))
            .collect();
        assert!(errors.is_empty(), "{name}: {errors:?}");
        let questions = list["questions"].as_object().expect("questions");
        // A parser keeps one of two equal ids, so count what the file states.
        let text = fs::read_to_string(&path).expect("list");
        assert_eq!(
            text.matches("\"text\":").count(),
            questions.len(),
            "{name}: an id is repeated"
        );
        for (id, question) in questions {
            let mut producers = BTreeSet::new();
            for reference in question["clauses"].as_array().expect("clauses") {
                let (_, set) = sets
                    .iter()
                    .find(|(key, _)| reference["set"] == json!(key))
                    .unwrap_or_else(|| panic!("{name} {id}: no set {}", reference["set"]));
                let clause = set["clauses"]
                    .as_array()
                    .expect("clauses")
                    .iter()
                    .find(|clause| clause["id"] == reference["clause"])
                    .unwrap_or_else(|| panic!("{name} {id}: no clause {}", reference["clause"]));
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
                assert!(
                    producers.contains(kind),
                    "{name} {id}: {kind} produces no output"
                );
            }
        }
    }
}

#[test]
#[trace("FR-073-AC-5")]
fn the_npm_package_carries_every_shipped_list() {
    // The pack hooks stage files in the package root, so pack a copy.
    let work = scratch("questions-npm");
    let mut copy = Command::new("cp");
    copy.arg("-R");
    for input in [
        "spec_objects_security",
        "scripts",
        "package.json",
        "README.md",
        "LICENSE",
        ".gitignore",
    ] {
        copy.arg(root().join(input));
    }
    assert!(copy.arg(&work).status().expect("cp").success());
    let output = Command::new("npm")
        .args(["pack", "--dry-run", "--json"])
        .env_remove("GITHUB_REF_NAME")
        .current_dir(&work)
        .output()
        .expect("run npm pack");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let packed: Value = serde_json::from_slice(&output.stdout).expect("npm pack JSON");
    let paths: BTreeSet<_> = packed[0]["files"]
        .as_array()
        .expect("packed files")
        .iter()
        .filter_map(|file| file["path"].as_str())
        .collect();
    for name in SHIPPED {
        let path = format!("questions/{name}");
        assert!(paths.contains(path.as_str()), "{path} is not packaged");
    }
    fs::remove_dir_all(work).expect("remove the copy");
}
