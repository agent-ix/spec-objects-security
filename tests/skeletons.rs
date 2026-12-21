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
//!   relationships a strict corpus needs added.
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
const ADAPTED: [&str; 9] = [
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

/// The `scope_exclusion` skeleton fails Quire 0.57.0: the engine puts the
/// frontmatter `id`, `title` and `type` into the record, and every sealed
/// `ScopeExclusion` variant refuses them, so no `oneOf` branch matches. It is
/// an explicit expected failure until the schema or the engine changes; this
/// test fails once the skeleton validates, so it is then moved to the corpus.
const KNOWN_FAILING: [&str; 1] = ["scope_exclusion"];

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
    let path = skeleton_dir().join(name);
    let output = Command::new(quire())
        .arg("validate")
        .args(module_args())
        .arg(&path)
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

/// Implements: FR-005-AC-1.
#[test]
fn every_skeleton_validates_alone_with_no_error() {
    let mut failures = Vec::new();
    for name in skeletons() {
        let stem = name.trim_end_matches(".md").trim_end_matches(".sysml");
        let (success, errors) = errors_alone(&name);
        if KNOWN_FAILING.contains(&stem) {
            let expected = !success
                && errors.len() == 1
                && errors[0].contains("semantic.record-invalid")
                && errors[0]
                    .contains("is not valid under any of the schemas listed in the 'oneOf'");
            if !expected {
                failures.push(format!(
                    "{name} no longer fails as recorded; move it into the corpus:\n  {}",
                    errors.join("\n  ")
                ));
            }
        } else if !success || !errors.is_empty() {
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
        if stem.ends_with(".sysml") || KNOWN_FAILING.contains(&stem) {
            continue;
        }
        let shipped = fs::read_to_string(skeleton_dir().join(&name)).expect("skeleton");
        let corpus = fs::read_to_string(fixtures().join("valid/security/spec").join(&name))
            .unwrap_or_else(|e| panic!("valid/security/spec/{name}: {e}"));
        if ADAPTED.contains(&stem) {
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
