//! The committed schemas are what the source emits, and the npm archive holds
//! all of them (FR-002). Each test works on a copy of the repository files.

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use ix_trace_rs::trace;
use serde_json::Value;
use support::monitoring::BASE;
use support::shipped::{each_schema, object_types, read_yaml};
use support::{copy_tree, files, root, scratch};

const SCHEMAS: &str = "spec_objects_security/schemas";

/// A copy of what `make schemas-check` and `npm pack` read.
fn checkout(name: &str) -> PathBuf {
    let dir = scratch(name);
    for tree in ["scripts", "spec_objects_security", "typespec"] {
        copy_tree(&root().join(tree), &dir.join(tree));
    }
    for file in [
        "LICENSE",
        "Makefile",
        "README.md",
        "package.json",
        ".gitignore",
    ] {
        fs::copy(root().join(file), dir.join(file)).unwrap_or_else(|e| panic!("{file}: {e}"));
    }
    let modules = root().join("node_modules");
    assert!(
        modules.join("@typespec/compiler").is_dir(),
        "run `make install`"
    );
    symlink(modules, dir.join("node_modules")).expect("link node_modules");
    dir
}

/// Every file under `dir` with its bytes.
fn contents(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    files(dir)
        .into_iter()
        .map(|path| {
            let bytes = fs::read(dir.join(&path)).expect("read file");
            (path, bytes)
        })
        .collect()
}

fn make(target: &str, dir: &Path) -> Output {
    Command::new("make")
        .arg(target)
        .current_dir(dir)
        .output()
        .expect("run make")
}

/// Runs `make schemas-check`: whether it passed, and the schemas it names.
fn check(dir: &Path) -> (bool, BTreeSet<String>) {
    let output = make("schemas-check", dir);
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let named = text
        .split_whitespace()
        .filter_map(|word| word.strip_prefix(&format!("{SCHEMAS}/")))
        .map(str::to_owned)
        .collect();
    (output.status.success(), named)
}

fn change_one_byte(path: &Path) {
    let mut bytes = fs::read(path).expect("read schema");
    let middle = bytes.len() / 2;
    bytes[middle] ^= 1;
    fs::write(path, bytes).expect("write schema");
}

#[test]
#[trace("FR-002-AC-4")]
fn a_changed_byte_of_any_schema_fails_the_check_and_is_named() {
    let dir = checkout("schemas-changed");
    let schemas = dir.join(SCHEMAS);
    assert_eq!(check(&dir), (true, BTreeSet::new()));

    change_one_byte(&schemas.join("Control.json"));
    assert_eq!(check(&dir), (false, ["Control.json".to_owned()].into()));

    // Every other schema too, so that none of them is left out of the check.
    let names: BTreeSet<String> = files(&schemas)
        .iter()
        .map(|path| path.display().to_string())
        .collect();
    for name in names.iter().filter(|name| *name != "Control.json") {
        change_one_byte(&schemas.join(name));
    }
    assert_eq!(check(&dir), (false, names));
    fs::remove_dir_all(dir).expect("remove copy");
}

#[test]
#[trace("FR-002-AC-9")]
fn a_schema_that_the_source_does_not_emit_fails_the_check() {
    let dir = checkout("schemas-stale");
    let package = dir.join("spec_objects_security");
    let stale = dir.join(SCHEMAS).join("Stale.json");
    fs::copy(dir.join(SCHEMAS).join("Control.json"), stale).expect("stale schema");
    let before = contents(&package);
    assert_eq!(check(&dir), (false, ["Stale.json".to_owned()].into()));
    assert!(contents(&package) == before, "the check wrote a file");
    fs::remove_dir_all(dir).expect("remove copy");
}

#[test]
#[trace("FR-002-CON-3")]
fn two_emissions_give_the_committed_bytes() {
    let committed = contents(&root().join(SCHEMAS));
    for name in ["schemas-first", "schemas-second"] {
        let dir = checkout(name);
        fs::remove_dir_all(dir.join(SCHEMAS)).expect("remove schemas");
        let output = make("schemas", &dir);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let emitted = contents(&dir.join(SCHEMAS));
        let differing: Vec<_> = committed
            .keys()
            .chain(emitted.keys())
            .filter(|path| committed.get(*path) != emitted.get(*path))
            .collect();
        assert!(differing.is_empty(), "{name}: {differing:?}");
        fs::remove_dir_all(dir).expect("remove copy");
    }
}

/// Packs `dir` and unpacks the archive beside it. Returns the package root.
fn pack(dir: &Path, into: &Path) -> PathBuf {
    let output = Command::new("npm")
        .args(["pack", "--json", "--pack-destination"])
        .arg(into)
        .env_remove("GITHUB_REF_NAME")
        .current_dir(dir)
        .output()
        .expect("run npm pack");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let archives = files(into);
    assert_eq!(archives.len(), 1, "{archives:?}");
    let unpacked = Command::new("tar")
        .arg("-xzf")
        .arg(into.join(&archives[0]))
        .arg("-C")
        .arg(into)
        .status()
        .expect("run tar");
    assert!(unpacked.success());
    into.join("package")
}

/// A reference to semantic-core leaves the archive by design (FR-002-AC-3).
#[test]
#[trace("FR-002-AC-7")]
fn the_archive_holds_the_manifest_and_every_schema_it_reaches() {
    let dir = checkout("pack-content");
    let out = scratch("pack-content-out");
    let package = pack(&dir, &out);
    assert_eq!(
        fs::read(package.join("manifest.yaml")).expect("packed manifest"),
        fs::read(root().join("spec_objects_security/manifest.yaml")).expect("manifest")
    );
    let packed = contents(&package.join("schemas"));
    let committed = contents(&root().join(SCHEMAS));
    assert_eq!(
        packed.keys().collect::<Vec<_>>(),
        committed.keys().collect::<Vec<_>>()
    );
    assert!(packed == committed, "a packed schema has other bytes");

    let manifest = read_yaml(&package.join("manifest.yaml"));
    for entry in object_types(&manifest) {
        let schema = entry["data_schema"]["schema"].as_str().expect("schema");
        assert!(package.join(schema).is_file(), "{schema}");
        if let Some(schema) = entry["frontmatter_schema_ref"].as_str() {
            assert!(package.join(schema).is_file(), "{schema}");
        }
    }
    for (path, bytes) in &packed {
        let schema: Value = serde_json::from_slice(bytes).expect("schema JSON");
        each_schema(&schema, &mut |at, schema| {
            let target = schema.get("$ref").and_then(Value::as_str);
            if let Some(file) = target.and_then(|target| target.strip_prefix(BASE)) {
                assert!(
                    packed.contains_key(Path::new(file)),
                    "{}#{at}: {file}",
                    path.display()
                );
            }
        });
    }
    fs::remove_dir_all(dir).expect("remove copy");
    fs::remove_dir_all(out).expect("remove archive");
}

fn entries(dir: &Path) -> BTreeSet<String> {
    fs::read_dir(dir)
        .expect("read dir")
        .map(|entry| entry.expect("entry").file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .collect()
}

#[test]
#[trace("FR-002-AC-11")]
fn packing_leaves_nothing_behind_and_text_files_keep_one_line_ending() {
    let dir = checkout("pack-clean");
    let out = scratch("pack-clean-out");
    let before = entries(&dir);
    let package = pack(&dir, &out);
    assert!(package.join("templates").is_dir(), "the pack staged files");
    assert_eq!(entries(&dir), before);
    fs::remove_dir_all(dir).expect("remove copy");
    fs::remove_dir_all(out).expect("remove archive");

    for file in ["a.json", "a.tsp", "a.yaml", "a.md", "spec/deep/a.md"] {
        let output = Command::new("git")
            .args(["check-attr", "eol", "--", file])
            .current_dir(root())
            .output()
            .expect("run git check-attr");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            format!("{file}: eol: lf")
        );
    }
}
