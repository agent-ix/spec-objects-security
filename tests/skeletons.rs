//! The shipped skeletons are valid documents of this module.
//!
//! - Each exported object type ships `skeletons/<type>.md`, and each
//!   `skeletons/<type>.sysml.md` alternate has a table form.
//! - Each skeleton validates alone against the module set with no error
//!   finding. Warnings that only a corpus resolves (unchecked `ocl` clauses,
//!   relations nothing points at yet) are allowed here; the valid corpus
//!   carries the same declarations under `--strict`.
//! - The valid corpus holds every table skeleton at `security/spec/<type>.md`:
//!   byte for byte, or, for the types in `ADAPTED`, with the same identity
//!   and sections and only its clause fences moved to `filament` or the
//!   relationships a strict corpus needs added. `audit_event` stays the event
//!   with no binding; `audit_event-access.md` and `audit_event-sink.md` carry the
//!   bound ones.
//! - Each `<type>.sysml.md` validates under `--strict` in place of its table
//!   form in the valid corpus.

mod support;

use std::fs;
use std::process::Command;

use ix_trace_rs::trace;
use support::{copy_tree, corpus_findings, fixtures, module_args, quire, root, scratch, validate};

/// Skeletons the corpus adapts: `ocl` clause fences, which strict validation
/// reports as unchecked, become `filament` fences, and `soup_record` and
/// `threat_model` gain the relations their required-relation checks ask for.
/// The `audit_event` copy keeps the declaration without the access and sink
/// bindings.
const ADAPTED: [&str; 10] = [
    "audit_event",
    "control",
    "dpia",
    "cors_policy",
    "password_policy",
    "policy",
    "session_config",
    "soup_record",
    "threat_model",
    "trust_boundary",
];

/// The blank forms with their required keys. A clause accepts a record of the type,
/// so the unedited skeleton must not be a valid record.
const BLANK: [(&str, &[&str]); 4] = [
    ("patch_source", &["provider", "assets"]),
    (
        "patch_evaluation",
        &["source", "evaluated_on", "evaluated_by"],
    ),
    ("patch_decision", &["patch", "unit", "applicability"]),
    (
        "vulnerability_assessment",
        &["assessed_on", "assessed_by", "method", "assets"],
    ),
];

fn is_blank(stem: &str) -> bool {
    BLANK.iter().any(|(kind, _)| *kind == stem)
}

fn skeleton_dir() -> std::path::PathBuf {
    root().join("spec_objects_security/skeletons")
}

fn skeletons() -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(skeleton_dir())
        .expect("skeletons/")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

/// The `semantic.exports` list of the manifest.
fn exports() -> Vec<String> {
    let manifest =
        fs::read_to_string(root().join("spec_objects_security/manifest.yaml")).expect("manifest");
    manifest
        .lines()
        .skip_while(|line| line.trim() != "exports:")
        .skip(1)
        .take_while(|line| line.trim_start().starts_with("- "))
        .map(|line| line.trim_start()[2..].trim().to_string())
        .collect()
}

fn frontmatter_value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines()
        .skip(1)
        .take_while(|line| *line != "---")
        .find_map(|line| line.strip_prefix(&format!("{key}: ")))
}

fn headings(text: &str) -> Vec<&str> {
    text.lines()
        .filter(|line| line.starts_with("## "))
        .collect()
}

/// Error findings `quire validate` reports for one skeleton validated alone.
fn errors_alone(name: &str) -> (bool, Vec<String>) {
    errors_of(&skeleton_dir().join(name))
}

/// Error findings `quire validate` reports for the one file at `path`.
fn errors_of(path: &std::path::Path) -> (bool, Vec<String>) {
    let output = Command::new(quire())
        .arg("validate")
        .args(module_args())
        .arg(path)
        .output()
        .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", quire().display()));
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let shown = path.display().to_string();
    let errors = text
        .lines()
        .filter(|line| line.contains(&shown) && !line.starts_with("warning:"))
        .map(str::to_string)
        .collect();
    (output.status.success(), errors)
}

/// Implements: FR-001-AC-1, FR-005-AC-1.
#[test]
#[trace("FR-054-AC-10")]
fn every_exported_type_ships_a_skeleton_and_each_alternate_has_a_table_form() {
    let names = skeletons();
    let tables: Vec<String> = names
        .iter()
        .filter(|name| !name.ends_with(".sysml.md"))
        .cloned()
        .collect();
    let mut expected: Vec<String> = exports().iter().map(|t| format!("{t}.md")).collect();
    expected.sort();
    assert_eq!(tables, expected);
    for name in names.iter().filter(|name| name.ends_with(".sysml.md")) {
        let table = name.replace(".sysml.md", ".md");
        assert!(tables.contains(&table), "{name} has no {table}");
    }
}

#[trace(
    "FR-003-AC-4",
    "FR-005-AC-1",
    "FR-005-CON-2",
    "FR-009-AC-1",
    "FR-024-AC-6",
    "FR-028-AC-7",
    "FR-054-AC-1",
    "FR-054-AC-10"
)]
#[test]
fn every_skeleton_validates_alone_with_no_error() {
    let mut failures = Vec::new();
    for name in skeletons() {
        if is_blank(name.trim_end_matches(".md")) {
            continue;
        }
        let (success, errors) = errors_alone(&name);
        if !success || !errors.is_empty() {
            failures.push(format!("{name}:\n  {}", errors.join("\n  ")));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Implements: FR-048-AC-1.
#[trace("FR-048-AC-1")]
#[test]
fn the_dpia_skeleton_is_a_complete_valid_object() {
    let (success, errors) = errors_alone("dpia.md");
    assert!(success && errors.is_empty(), "{}", errors.join("\n"));
}

/// Implements: FR-005-AC-1, FR-005-AC-3.
#[test]
fn the_valid_corpus_holds_every_table_skeleton() {
    for name in skeletons() {
        let Some(stem) = name.strip_suffix(".md") else {
            continue;
        };
        if stem.ends_with(".sysml") {
            continue;
        }
        let shipped = fs::read_to_string(skeleton_dir().join(&name)).expect("skeleton");
        let corpus = fs::read_to_string(fixtures().join("valid/security/spec").join(&name))
            .unwrap_or_else(|e| panic!("valid/security/spec/{name}: {e}"));
        if ADAPTED.contains(&stem) || is_blank(stem) {
            for key in ["id", "title", "type", "object"] {
                assert_eq!(
                    frontmatter_value(&corpus, key),
                    frontmatter_value(&shipped, key),
                    "valid/security/spec/{name}: frontmatter {key}"
                );
            }
            assert_eq!(
                headings(&corpus),
                headings(&shipped),
                "valid/security/spec/{name}: sections"
            );
        } else {
            assert!(
                corpus == shipped,
                "valid/security/spec/{name} differs from the skeleton"
            );
        }
    }
}

/// Implements: FR-005-AC-2.
#[test]
fn each_sysml_skeleton_validates_in_place_of_its_table_form() {
    let mut failures = Vec::new();
    for name in skeletons() {
        let Some(stem) = name.strip_suffix(".sysml.md") else {
            continue;
        };
        let corpus = scratch(&format!("skeleton-{stem}"));
        copy_tree(&fixtures().join("valid"), &corpus);
        fs::copy(
            skeleton_dir().join(&name),
            corpus.join("security/spec").join(format!("{stem}.md")),
        )
        .expect("swap in the sysml skeleton");
        let findings = corpus_findings(&validate(&corpus).lines, &corpus);
        if !findings.is_empty() {
            failures.push(format!("{name}:\n  {}", findings.join("\n  ")));
        }
        let _ = fs::remove_dir_all(&corpus);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The frontmatter entry of `key`: its line and the indented lines below it.
fn entry(text: &str, key: &str) -> String {
    let mut lines = text.split_inclusive('\n');
    let first = lines
        .by_ref()
        .find(|line| line.starts_with(&format!("{key}:")))
        .unwrap_or_else(|| panic!("no {key}"));
    let rest: String = lines.take_while(|line| line.starts_with(' ')).collect();
    format!("{first}{rest}")
}

fn an_unedited_skeleton_is_no_record_and_a_filled_one_is(kind: &str) {
    let (_, required) = BLANK
        .iter()
        .find(|(blank, _)| *blank == kind)
        .expect("a blank form");
    let name = format!("{kind}.md");
    let (success, errors) = errors_alone(&name);
    assert!(!success && !errors.is_empty(), "{name} is a valid record");

    let filled_path = fixtures().join("valid/security/spec").join(&name);
    let (success, errors) = errors_of(&filled_path);
    assert!(success && errors.is_empty(), "{}", errors.join("\n"));

    let blank = fs::read_to_string(skeleton_dir().join(&name)).expect("skeleton");
    let filled = fs::read_to_string(filled_path).expect("filled");
    let dir = scratch(&format!("blank-{kind}"));
    fs::create_dir_all(&dir).expect("scratch");
    for key in *required {
        let path = dir.join(&name);
        let text = filled.replace(&entry(&filled, key), &entry(&blank, key));
        fs::write(&path, text).expect("record");
        let (success, errors) = errors_of(&path);
        assert!(!success, "{name} with a blank {key} is a valid record");
        assert!(
            errors.iter().any(|error| error.contains(key)),
            "{name}: no error names {key}: {errors:?}"
        );
    }
    let _ = fs::remove_dir_all(&dir);
}

macro_rules! blank_forms {
    ($($kind:ident,)*) => {$(
        #[trace("FR-005-AC-15")]
        #[test]
        fn $kind() {
            an_unedited_skeleton_is_no_record_and_a_filled_one_is(stringify!($kind));
        }
    )*};
}

blank_forms! {
    patch_source,
    patch_evaluation,
    patch_decision,
    vulnerability_assessment,
}

#[trace("FR-005-AC-15")]
#[test]
fn each_type_accepted_beside_a_customer_document_has_a_blank_form() {
    let mut accepted = std::collections::BTreeSet::new();
    for file in fs::read_dir(root().join("spec_objects_security/clauses")).expect("clauses") {
        let path = file.expect("entry").path();
        if path.extension().is_none_or(|end| end != "json") {
            continue;
        }
        let text = fs::read_to_string(&path).expect("set");
        let set: serde_json::Value = serde_json::from_str(&text).expect("JSON");
        for entry in set["outputCatalog"]
            .as_object()
            .into_iter()
            .flat_map(|catalog| catalog.values())
        {
            let producers: Vec<&str> = entry["producers"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(serde_json::Value::as_str)
                .collect();
            if producers.contains(&"customer-artifact") {
                accepted.extend(
                    producers
                        .iter()
                        .filter_map(|kind| kind.strip_prefix("repository-record:"))
                        .map(str::to_owned),
                );
            }
        }
    }
    let blank = BLANK.iter().map(|(kind, _)| (*kind).to_owned()).collect();
    assert_eq!(accepted, blank);
}
