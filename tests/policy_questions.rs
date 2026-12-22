//! `physical_operation` classifies physical equipment, or a control system that
//! commands it (FR-023), and Quoin asks about the assets of that category.
//!
//! `tests/fixtures/policy-questions/turbine` is one small repository: a
//! turbine whose settings only the site operator may change, and a register of
//! spare parts that is in no regulated category. The question test runs the
//! real `quoin policy-analysis generate` and is ignored unless asked for;
//! `QUOIN` names the executable.

mod support;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::{
    copy_tree, corpus_findings, extract_semantic_members, fixtures, root, scratch, validate_members,
};

const CLASSIFICATION: &str = "spec/CLASS-TURBINE-CONTROL.md";
const CATEGORY_LINE: &str = "regulated_categories: [physical_operation]\n";

fn turbine() -> PathBuf {
    fixtures().join("policy-questions/turbine")
}

fn member() -> [(String, String); 1] {
    [("example-org/wind-site".to_owned(), ".".to_owned())]
}

fn schema(name: &str) -> Value {
    let path = root().join("spec_objects_security/schemas").join(name);
    serde_json::from_str(&fs::read_to_string(path).expect("schema")).expect("schema JSON")
}

#[test]
#[trace("FR-023-AC-5")]
fn the_vocabulary_has_exactly_the_four_categories_in_order() {
    let categories = json!(["health", "personal", "financial", "physical_operation"]);
    assert_eq!(schema("RegulatedDataCategory.json")["enum"], categories);
    assert_eq!(
        schema("DataClassificationFrontmatter.json")["properties"]["regulated_categories"]["items"]
            ["enum"],
        categories
    );
}

#[test]
#[trace("FR-023-AC-11")]
fn a_turbine_is_in_the_category_only_when_its_classification_states_it() {
    let corpus = scratch("turbine-category");
    copy_tree(&turbine(), &corpus);
    let findings = || corpus_findings(&validate_members(&corpus, &member()).lines, &corpus);
    let record = || {
        let semantic = extract_semantic_members(&corpus, CLASSIFICATION, &member());
        assert_eq!(semantic["diagnostics"], json!([]), "{semantic}");
        semantic["record"].clone()
    };

    assert_eq!(findings(), [""; 0]);
    assert_eq!(
        record(),
        json!({"regulatedCategories": ["physical_operation"]})
    );

    let path = corpus.join(CLASSIFICATION);
    let stated = fs::read_to_string(&path).expect("classification");
    assert!(stated.contains(CATEGORY_LINE));
    let unstated = stated.replace(CATEGORY_LINE, "characteristics: [industrial:turbine]\n");
    fs::write(&path, unstated).expect("classification without a category");
    assert_eq!(findings(), [""; 0]);
    assert_eq!(record(), json!({"characteristics": ["industrial:turbine"]}));
    fs::remove_dir_all(corpus).expect("remove the scratch corpus");
}

/// `quoin policy-analysis generate` in `repository`, with this module and
/// its upstream modules read from `modules`.
fn generate(repository: &Path, modules: &Path, home: &Path, watch: &str) -> Output {
    let quoin = env::var_os("QUOIN")
        .filter(|path| !path.is_empty())
        .expect("QUOIN must name a quoin executable, v0.48.0 or later");
    Command::new(quoin)
        .current_dir(repository)
        .env("HOME", home)
        .env("IX_HOME", home)
        .env("IX_FILAMENT_MODULES_PATH", modules)
        .args(["policy-analysis", "generate"])
        .args(["--policy-record", "spec/AUTH-POLICY-WIND-SITE.md"])
        .args(["--output-dir", "questions", "--watch", watch])
        .output()
        .expect("run the quoin named by QUOIN")
}

#[test]
#[ignore = "requires Quoin v0.48.0 or later, supplied via QUOIN"]
#[trace("FR-023-AC-12")]
fn quoin_asks_about_the_turbine_and_not_about_the_spare_parts() {
    let scratch = scratch("turbine-questions");
    let (repository, modules) = (scratch.join("repository"), scratch.join("modules"));
    copy_tree(&turbine(), &repository);
    for entry in fs::read_dir(root().join("tools/node_modules/@agent-ix")).expect("modules") {
        let entry = entry.expect("module entry");
        if entry.file_name().to_string_lossy().starts_with("spec-") {
            copy_tree(&entry.path(), &modules.join(entry.file_name()));
        }
    }
    copy_tree(
        &root().join("spec_objects_security"),
        &modules.join("spec-objects-security"),
    );
    fs::create_dir(repository.join(".git")).expect("git directory");
    fs::write(
        repository.join(".git/config"),
        "[remote \"origin\"]\n\turl = https://github.com/example-org/wind-site.git\n",
    )
    .expect("git origin");

    let refused = generate(&repository, &modules, &scratch, "operational");
    let refusal = String::from_utf8_lossy(&refused.stderr);
    assert!(!refused.status.success(), "{refusal}");
    assert!(
        refusal.contains("health, personal, financial, physical_operation"),
        "{refusal}"
    );

    let asked = generate(&repository, &modules, &scratch, "physical_operation");
    let notices = String::from_utf8_lossy(&asked.stderr);
    assert!(asked.status.success(), "{notices}");
    assert_eq!(
        String::from_utf8_lossy(&asked.stdout),
        "question_set=question-set.json status=ready questions=1 generated_policy_files=1\n"
    );
    assert!(
        notices.contains("unwatched_asset") && notices.contains("ASSET-SPARE-PARTS"),
        "{notices}"
    );
    let read = |path: PathBuf| fs::read_to_string(&path).expect("question file");
    let set: Value = serde_json::from_str(&read(repository.join("questions/question-set.json")))
        .expect("question set JSON");
    let asked_about: Vec<_> = set["questions"]
        .as_array()
        .expect("questions")
        .iter()
        .map(|question| &question["id"])
        .collect();
    assert_eq!(
        asked_about,
        ["never-permits:ROLE-SUPPLIER-TECHNICIAN:change_settings:ASSET-TURBINE-7"]
    );
    assert_eq!(
        read(repository.join("questions/policies/000001.cedar")),
        concat!(
            r#"permit(principal in WindSite::Role::"supplier-technician", "#,
            r#"action == WindSite::Action::"change_settings", resource is WindSite::Turbine7) "#,
            r#"unless { principal in WindSite::Role::"site-operator" && "#,
            r#"!(WindSite::Role::"supplier-technician" in WindSite::Role::"site-operator") };"#,
            "\n"
        )
    );
    fs::remove_dir_all(scratch).expect("remove the scratch repository");
}
