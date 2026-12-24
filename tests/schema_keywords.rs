//! The two counting keywords of JSON Schema in the shipped schemas: no
//! `minContains`, and `maxContains` only as the upper limit of one link at the
//! three listed places. A validator that does not know `maxContains` must
//! refuse no valid record there, and Quire must refuse the record over the limit.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use ix_trace_rs::trace;
use jsonschema::{Registry, Validator};
use serde_json::{Value, json};
use support::monitoring::{read_json, schemas};
use support::{
    Outcome, copy_tree, corpus_findings, extract_semantic, fixtures, members, module_args, quire,
    root, scratch, validate,
};

const BASE: &str = "https://schemas.agent-ix.org/agent-ix/spec-objects-security/";
const PERMISSION: &str = "security/spec/permission.md";
const DECISION: &str = "security/spec/class_reclassification.md";

/// Every place a shipped schema may use `maxContains`, with the reason it may.
const MAX_CONTAINS: [(&str, &str, &str); 4] = [
    (
        "ClassReclassificationFrontmatter.json",
        "/allOf/0/properties/relationships/allOf/0/anyOf/1/maxContains",
        "a decision names at most one `reclassifies_from` class",
    ),
    (
        "ClassReclassificationFrontmatter.json",
        "/allOf/0/properties/relationships/allOf/1/anyOf/1/maxContains",
        "a decision names at most one `reclassifies_to` class",
    ),
    (
        "ControlFrontmatter.json",
        "/allOf/0/properties/relationships/anyOf/1/maxContains",
        "a control names at most one `owned_by_unit` owner",
    ),
    (
        "Permission.json",
        "/allOf/1/then/properties/relationships/maxContains",
        "a typed permission names at most one `acts_on` asset",
    ),
];

/// `(JSON pointer, value)` of every `keyword` in schema `node`.
fn uses(node: &Value, keyword: &str, at: &str, found: &mut Vec<(String, Value)>) {
    let children: Vec<(String, &Value)> = match node {
        Value::Object(object) => object.iter().map(|(k, v)| (k.clone(), v)).collect(),
        Value::Array(items) => items
            .iter()
            .enumerate()
            .map(|(index, v)| (index.to_string(), v))
            .collect(),
        _ => return,
    };
    for (key, child) in children {
        let pointer = format!("{at}/{key}");
        if key == keyword {
            found.push((pointer.clone(), child.clone()));
        }
        uses(child, keyword, &pointer, found);
    }
}

#[test]
#[trace("FR-006-AC-7")]
fn min_contains_is_absent_and_max_contains_stands_only_at_the_listed_places() {
    let dir = root().join("spec_objects_security/schemas");
    let mut minimums: Vec<(String, String, Value)> = Vec::new();
    let mut maximums: Vec<(String, String, Value)> = Vec::new();
    let mut scanned = 0;
    for entry in fs::read_dir(dir).expect("schema directory") {
        let path = entry.expect("schema entry").path();
        let name = path
            .file_name()
            .expect("schema file name")
            .to_string_lossy()
            .into_owned();
        let schema = read_json(&path);
        scanned += 1;
        for (keyword, list) in [
            ("minContains", &mut minimums),
            ("maxContains", &mut maximums),
        ] {
            let mut found = Vec::new();
            uses(&schema, keyword, "", &mut found);
            list.extend(
                found
                    .into_iter()
                    .map(|(pointer, value)| (name.clone(), pointer, value)),
            );
        }
    }
    assert!(scanned > 100, "only {scanned} schemas scanned");
    assert!(
        minimums.is_empty(),
        "minContains is in no shipped schema: {minimums:?}"
    );
    maximums.sort_by(|a, b| (&a.0, &a.1).cmp(&(&b.0, &b.1)));
    let listed: Vec<_> = MAX_CONTAINS
        .iter()
        .map(|(file, pointer, _)| ((*file).to_owned(), (*pointer).to_owned(), json!(1)))
        .collect();
    assert_eq!(
        maximums, listed,
        "maxContains stands only as a limit of one at the listed places"
    );
    for (file, pointer, reason) in MAX_CONTAINS {
        assert!(
            !pointer.split('/').any(|part| part == "not"),
            "{file}{pointer} is inside `not`: {reason}"
        );
    }
}

/// `schema` as a validator that does not know the counting keywords reads it.
fn without_counting(schema: &mut Value) {
    match schema {
        Value::Object(object) => {
            object.remove("minContains");
            object.remove("maxContains");
            object.values_mut().for_each(without_counting);
        }
        Value::Array(items) => items.iter_mut().for_each(without_counting),
        _ => {}
    }
}

fn validator(model: &str, knows_counting: bool) -> Validator {
    let mut shipped = schemas();
    if !knows_counting {
        shipped.values_mut().for_each(without_counting);
    }
    let registry = Registry::new()
        .extend(shipped)
        .expect("schema ids")
        .prepare()
        .expect("every $ref resolves offline");
    jsonschema::options()
        .with_registry(&registry)
        .build(&json!({ "$ref": format!("{BASE}{model}.json") }))
        .expect("compile the schema")
}

fn link(verb: &str, target: &str) -> Value {
    json!({ "type": verb, "target": target })
}

#[test]
#[trace("FR-006-AC-7", "FR-077-AC-2")]
fn a_validator_without_max_contains_refuses_no_valid_record() {
    // Quire returns the `fields` of a declaration beside its `record`; the
    // schema holds both.
    let extracted = extract_semantic(&fixtures().join("valid"), PERMISSION);
    let mut typed = extracted["record"].clone();
    typed["fields"] = extracted["fields"].clone();
    let permission = |links: &[&str]| {
        let mut record = typed.clone();
        let object = record.as_object_mut().expect("permission record");
        if links.is_empty() {
            object.remove("relationships");
            object.insert("resource".into(), json!("ix://tenant/records"));
        } else {
            let links: Vec<_> = links.iter().map(|to| link("acts_on", to)).collect();
            object.insert("relationships".into(), json!(links));
        }
        record
    };
    let decision = |from: &[&str], to: &[&str]| {
        let links: Vec<_> = from
            .iter()
            .map(|target| link("reclassifies_from", target))
            .chain(to.iter().map(|target| link("reclassifies_to", target)))
            .collect();
        json!({ "status": "proposed", "relationships": links })
    };
    let owned = |owners: &[&str]| {
        let links: Vec<_> = owners.iter().map(|to| link("owned_by_unit", to)).collect();
        json!({ "relationships": links })
    };
    let none: &[&str] = &[];
    let one: &[&str] = &["A"];
    let two: &[&str] = &["A", "B"];
    // (model, record, valid)
    let cases = [
        ("Permission", permission(none), true),
        ("Permission", permission(one), true),
        ("Permission", permission(two), false),
        ("ControlFrontmatter", json!({}), true),
        ("ControlFrontmatter", owned(one), true),
        ("ControlFrontmatter", owned(two), false),
        (
            "ClassReclassificationFrontmatter",
            json!({ "status": "proposed" }),
            true,
        ),
        (
            "ClassReclassificationFrontmatter",
            decision(none, none),
            true,
        ),
        (
            "ClassReclassificationFrontmatter",
            decision(one, none),
            true,
        ),
        (
            "ClassReclassificationFrontmatter",
            decision(none, one),
            true,
        ),
        ("ClassReclassificationFrontmatter", decision(one, one), true),
        (
            "ClassReclassificationFrontmatter",
            decision(two, one),
            false,
        ),
        (
            "ClassReclassificationFrontmatter",
            decision(one, two),
            false,
        ),
    ];
    for (model, record, valid) in cases {
        assert_eq!(
            validator(model, true).is_valid(&record),
            valid,
            "{model} with maxContains: {record}"
        );
        // Without the keyword every record is accepted: the valid ones, and,
        // as the stated limit, the ones with two links.
        assert!(
            validator(model, false).is_valid(&record),
            "{model} without maxContains refuses {record}"
        );
    }
}

/// A copy of the valid corpus in which `from` in `document` is replaced by `to`.
/// Returns the corpus and the changed document.
fn variant(case: &str, document: &str, from: &str, to: &str) -> (PathBuf, PathBuf) {
    let corpus = scratch(case);
    copy_tree(&fixtures().join("valid"), &corpus);
    let path = corpus.join(document);
    let text = fs::read_to_string(&path).expect("read fixture");
    assert!(text.contains(from), "{case}: {document} lacks {from:?}");
    fs::write(&path, text.replacen(from, to, 1)).expect("write fixture variant");
    (corpus, path)
}

/// `quire validate --okf` without `--strict`.
fn validate_without_strict(corpus: &Path) -> Outcome {
    let mut command = Command::new(quire());
    command.args(["validate", "--okf"]).args(module_args());
    for (repo, dir) in members() {
        command
            .arg("--repo")
            .arg(format!("{repo}={}", corpus.join(dir).display()));
    }
    let output = command.output().expect("run quire validate");
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    Outcome {
        success: output.status.success(),
        lines: text.lines().map(str::to_string).collect(),
    }
}

#[test]
#[trace("FR-006-AC-7")]
fn quire_accepts_one_link_and_refuses_two_at_each_listed_place() {
    let acts_on = "relationships:\n  - type: acts_on\n    target: ASSET-001";
    let from = "  - {type: reclassifies_from, target: CLASS-TURBINE-ID}\n";
    let to = "  - {type: reclassifies_to, target: CLASS-TURBINE-AGGREGATE}\n";
    let two_from = format!("{from}  - {{type: reclassifies_from, target: CLASS-DIAGNOSIS}}\n");
    let two_to = format!("{to}  - {{type: reclassifies_to, target: CLASS-DIAGNOSIS}}\n");

    // No finding at all on the document.
    let silent = [
        (
            "no-acts-on",
            PERMISSION,
            acts_on,
            "resource: ix://tenant/records",
        ),
        ("one-acts-on", PERMISSION, acts_on, acts_on),
        ("one-source", DECISION, from, from),
        ("one-result", DECISION, to, to),
    ];
    for (case, document, authored, replacement) in silent {
        let (corpus, path) = variant(case, document, authored, replacement);
        let found = corpus_findings(&validate(&corpus).lines, &path);
        fs::remove_dir_all(&corpus).expect("remove fixture variant");
        assert!(found.is_empty(), "{case}: {found:?}");
    }

    // A missing link of a decision is allowed by the schema. The required
    // relation warns about it, and that warning is the only finding.
    let missing = [
        ("no-source", from, "[reclassification-without-source]"),
        ("no-result", to, "[reclassification-without-result]"),
    ];
    for (case, authored, warning) in missing {
        let (corpus, path) = variant(case, DECISION, authored, "");
        let strict = corpus_findings(&validate(&corpus).lines, &path);
        let lax = validate_without_strict(&corpus);
        fs::remove_dir_all(&corpus).expect("remove fixture variant");
        assert!(
            strict.len() == 1 && strict[0].trim_end().ends_with(warning),
            "{case}: expected only {warning}, got {strict:?}"
        );
        assert!(lax.success, "{case}: {:?}", lax.lines);
        let shown = corpus_findings(&lax.lines, &path);
        assert!(
            shown.len() == 1 && shown[0].trim_end().ends_with(warning),
            "{case}: expected only {warning} without --strict, got {shown:?}"
        );
    }

    // Two links are refused: an error about the document, not a warning.
    let two_assets = format!("{acts_on}\n  - type: acts_on\n    target: ASSET-LEGACY");
    let over = [
        (
            "two-acts-on",
            PERMISSION,
            acts_on,
            two_assets.as_str(),
            "semantic.record-invalid",
        ),
        (
            "two-sources",
            DECISION,
            from,
            two_from.as_str(),
            "(at relationships)",
        ),
        (
            "two-results",
            DECISION,
            to,
            two_to.as_str(),
            "(at relationships)",
        ),
    ];
    for (case, document, authored, replacement, diagnostic) in over {
        let (corpus, path) = variant(case, document, authored, replacement);
        let found = corpus_findings(&validate(&corpus).lines, &path);
        fs::remove_dir_all(&corpus).expect("remove fixture variant");
        assert!(
            found.iter().any(|line| !line.starts_with("warning")
                && line.contains(diagnostic)
                && line.contains("relationships")),
            "{case}: expected {diagnostic}, got {found:?}"
        );
    }
}

#[test]
#[trace("FR-016-AC-10")]
fn the_not_applicable_schema_takes_no_expiry_and_no_other_decision() {
    let record = json!({
        "set": "example.invalid/std@1",
        "clause": "EX-1",
        "responsible": "ix://example-org/security-kb/COMP-001",
        "rationale": "The service has no premises of its own.",
        "decision": "not_applicable",
        "decision_owner": "ix://example-org/security-kb/SEC-OWNER-001",
        "approval_ref": "APPROVAL-001",
    });
    let schema = validator("ScopeExclusionNotApplicable", true);
    assert!(schema.is_valid(&record));
    let mut expiring = record.clone();
    expiring["expires_at"] = json!("2026-11-14T12:00:00Z");
    assert!(!schema.is_valid(&expiring));
    let mut delegated = record.clone();
    delegated["decision"] = json!("delegated");
    assert!(!schema.is_valid(&delegated));
}
