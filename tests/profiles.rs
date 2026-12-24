//! The shipped source profiles hold clause-set keys and descriptive text only,
//! and each key belongs to a module that `quire publish-check` accepts
//! (NFR-002). No list of authorities is kept here.

mod support;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use ix_trace_rs::trace;
use serde_json::Value;
use support::shipped::{parse_yaml, read_yaml, strings};
use support::{quire, root, scratch};

/// `authority/id@version` of an entry of a profile or of a clause set.
fn key(entry: &Value) -> String {
    let [authority, id, version] = ["authority", "id", "version"].map(|part| {
        let value = entry[part].as_str().unwrap_or_default();
        assert!(!value.is_empty(), "no {part} in {entry}");
        value
    });
    format!("{authority}/{id}@{version}")
}

/// The shipped profiles, by file name.
fn profiles() -> BTreeMap<String, Value> {
    let dir = root().join("spec_objects_security/profiles");
    let profiles: BTreeMap<_, _> = fs::read_dir(dir)
        .expect("profiles/")
        .map(|entry| entry.expect("entry").path())
        .map(|path| {
            let name = path.file_name().expect("file name").to_string_lossy();
            (name.into_owned(), read_yaml(&path))
        })
        .collect();
    assert!(!profiles.is_empty(), "the module ships no profile");
    profiles
}

/// What a profile states beyond the keys of NFR-002.
fn other_keys(profile: &Value) -> Vec<String> {
    let allowed = [
        "schemaVersion",
        "name",
        "title",
        "description",
        "clauseSets",
        "context",
    ];
    let entries = profile["clauseSets"].as_array().expect("clauseSets");
    assert!(!entries.is_empty(), "a profile lists a clause set");
    let top = profile.as_object().expect("a profile is a map").keys();
    let top = top.filter(|key| !allowed.contains(&key.as_str()));
    let inner = entries
        .iter()
        .flat_map(|entry| entry.as_object().expect("an entry is a map").keys())
        .filter(|key| !["authority", "id", "version"].contains(&key.as_str()));
    top.chain(inner).cloned().collect()
}

/// The clause sets that the module at `dir` declares.
fn declared(dir: &Path) -> Vec<String> {
    let manifest = read_yaml(&dir.join("manifest.yaml"));
    let Some(files) = manifest.get("clause_sets") else {
        return Vec::new();
    };
    strings(files)
        .into_iter()
        .map(|file| key(&read_yaml(&dir.join(file))))
        .collect()
}

/// The clause sets of `profile` that no module declares, or whose module
/// `quire publish-check` refuses.
fn refused(profile: &Value, modules: &[PathBuf]) -> Vec<String> {
    let mut refused = Vec::new();
    for entry in profile["clauseSets"].as_array().expect("clauseSets") {
        let key = key(entry);
        let declaring: Vec<_> = modules
            .iter()
            .filter(|module| declared(module).contains(&key))
            .collect();
        if declaring.is_empty() {
            refused.push(format!("{key}: no module declares it"));
        }
        for module in declaring {
            let output = Command::new(quire())
                .args(["publish-check", "--module"])
                .arg(module)
                .output()
                .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", quire().display()));
            if !output.status.success() {
                refused.push(format!("{key}: publish-check {}", output.status));
            }
        }
    }
    refused
}

#[test]
#[trace("NFR-002-AC-1", "NFR-002-M-1")]
fn a_shipped_profile_holds_the_listed_keys_only() {
    for (file, profile) in profiles() {
        assert_eq!(other_keys(&profile), [""; 0], "{file}");
        for entry in profile["clauseSets"].as_array().expect("clauseSets") {
            key(entry);
        }
    }
}

#[test]
fn a_key_outside_the_list_is_found_in_the_profile_and_in_an_entry() {
    let profile = parse_yaml(
        "name: example\ncertified: true\nclauseSets:\n  - authority: example.invalid\n    \
         id: rules\n    version: '2'\n    title: Rules\n",
    );
    assert_eq!(other_keys(&profile), ["certified", "title"]);
}

/// This covers the clause sets that this module declares itself.
/// `each_key_of_each_profile_has_a_publishable_module` asks for every key.
#[test]
fn a_profile_key_of_this_module_is_publishable() {
    let own = root().join("spec_objects_security");
    let sets = declared(&own);
    let mut checked = 0;
    for (file, mut profile) in profiles() {
        let entries = profile["clauseSets"].as_array_mut().expect("clauseSets");
        entries.retain(|entry| sets.contains(&key(entry)));
        checked += entries.len();
        assert_eq!(
            refused(&profile, std::slice::from_ref(&own)),
            [""; 0],
            "{file}"
        );
    }
    assert!(checked > 0, "no profile lists a clause set of this module");
}

#[test]
fn a_key_without_a_module_and_a_licensed_set_are_refused() {
    let dir = scratch("profile-modules");
    let module = |name: &str, text: &str| {
        let module = dir.join(name);
        fs::create_dir_all(&module).expect("module");
        let manifest = format!("name: {name}\nversion: 0.1.0\nclause_sets:\n  - rules.yaml\n");
        fs::write(module.join("manifest.yaml"), manifest).expect("manifest");
        let rules = format!(
            "schemaVersion: clause-set-v1\nauthority: example.invalid\nid: {name}\n\
             title: Rules\nversion: '2'\nrights:\n  structure: original\n  text: {text}\n\
             clauses:\n  - id: C-1\n    force: mandatory\n"
        );
        fs::write(module.join("rules.yaml"), rules).expect("rules");
        module
    };
    let modules = [module("open", "original"), module("closed", "licensed")];
    let profile = |id: &str| {
        parse_yaml(&format!(
            "clauseSets:\n  - authority: example.invalid\n    id: {id}\n    version: '2'\n"
        ))
    };
    assert_eq!(refused(&profile("open"), &modules), [""; 0]);
    let closed = refused(&profile("closed"), &modules);
    assert_eq!(closed.len(), 1, "{closed:?}");
    assert!(closed[0].contains("publish-check"), "{closed:?}");
    let absent = refused(&profile("absent"), &modules);
    assert_eq!(absent, ["example.invalid/absent@2: no module declares it"]);
    fs::remove_dir_all(dir).expect("remove modules");
}

/// Other modules declare some of the clause sets. `CLAUSE_MODULES_DIR` names a
/// directory that holds each of them as one directory.
#[test]
#[ignore = "requires the modules that declare the listed clause sets, supplied via CLAUSE_MODULES_DIR"]
#[trace("NFR-002-AC-2", "NFR-002-M-2")]
fn each_key_of_each_profile_has_a_publishable_module() {
    let dir = std::env::var_os("CLAUSE_MODULES_DIR").expect("CLAUSE_MODULES_DIR");
    let mut modules: Vec<PathBuf> = fs::read_dir(PathBuf::from(dir))
        .expect("CLAUSE_MODULES_DIR")
        .map(|entry| entry.expect("entry").path())
        .filter(|path| path.join("manifest.yaml").is_file())
        .collect();
    modules.push(root().join("spec_objects_security"));
    for (file, profile) in profiles() {
        assert_eq!(refused(&profile, &modules), [""; 0], "{file}");
    }
}
