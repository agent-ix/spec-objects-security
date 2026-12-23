//! Quoin installs the shipped module into an empty home, and refuses a copy
//! with an unknown semantic key (IT-002).

mod support;

use std::fs;
use std::path::Path;
use std::process::Command;

use ix_trace_rs::trace;
use serde_json::Value;
use support::{OBJECT_TYPES, copy_tree, quoin, root, scratch};

const NAME: &str = "spec-objects-security";

/// Quoin with `arguments` in `home`: whether it succeeded, stdout and stderr.
fn run(home: &Path, arguments: &[&str]) -> (bool, String, String) {
    fs::create_dir_all(home).expect("create the home");
    let output = Command::new(quoin())
        .args(arguments)
        .current_dir(home)
        .env("HOME", home)
        .env("IX_HOME", home.join(".ix"))
        .env_remove("IX_CONFIG_ROOT")
        .output()
        .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", quoin().display()));
    (
        output.status.success(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

/// The entry of this module in the listing of `home`.
fn listed(home: &Path, arguments: &[&str]) -> Option<Value> {
    let (success, stdout, stderr) = run(home, arguments);
    assert!(success, "{stderr}");
    let listing: Value = serde_json::from_str(&stdout).expect("module listing JSON");
    let modules = listing["plugins"].as_array().expect("listed modules");
    modules
        .iter()
        .find(|module| module["name"] == NAME)
        .cloned()
}

#[trace("FR-003-AC-5", "FR-003-AC-7")]
#[test]
fn quoin_installs_and_lists_the_shipped_module() {
    let home = scratch("quoin-install");
    assert_eq!(listed(&home, &["module", "list"]), None);

    let module = root().join("spec_objects_security");
    let source = format!("path:{}", module.display());
    let (success, _, stderr) = run(&home, &["module", "install", &source]);
    assert!(success, "{stderr}");
    assert!(!stderr.contains("semantic"), "{stderr}");

    let entry = listed(&home, &["module"]).expect("the module is listed");
    assert_eq!(entry["source"]["type"], "path");
    assert_eq!(entry["source"]["path"], module.display().to_string());

    let installed = Path::new(entry["targetPath"].as_str().expect("installed root"));
    assert!(installed.starts_with(&home), "{entry}");
    let manifest: Value = serde_json::from_str(
        &fs::read_to_string(installed.join("semantic/package-manifest.json"))
            .expect("derived package manifest"),
    )
    .expect("package manifest JSON");
    assert_eq!(
        manifest["package"]["identity"],
        "agent-ix/spec-objects-security"
    );
    let mut exports: Vec<_> = manifest["exports"]
        .as_array()
        .expect("exports")
        .iter()
        .map(|export| export["name"].as_str().expect("export name"))
        .collect();
    let mut expected = OBJECT_TYPES;
    exports.sort_unstable();
    expected.sort_unstable();
    assert_eq!(exports, expected);
    fs::remove_dir_all(home).expect("remove the scratch home");
}

#[trace("FR-003-AC-7")]
#[test]
fn quoin_refuses_an_unknown_semantic_key_by_name() {
    let work = scratch("quoin-refusal");
    let (home, module) = (work.join("home"), work.join("module"));
    copy_tree(&root().join("spec_objects_security"), &module);
    let path = module.join("manifest.yaml");
    let manifest = fs::read_to_string(&path).expect("read the manifest");
    let changed = manifest.replacen("\nsemantic:\n", "\nsemantic:\n  foo: bar\n", 1);
    assert_ne!(changed, manifest);
    fs::write(&path, changed).expect("write the manifest");

    let source = format!("path:{}", module.display());
    let (success, _, stderr) = run(&home, &["module", "install", &source]);
    assert!(!success, "{stderr}");
    assert!(stderr.contains("semantic.foo"), "{stderr}");
    assert_eq!(listed(&home, &["module", "list"]), None);
    fs::remove_dir_all(work).expect("remove the scratch directory");
}
