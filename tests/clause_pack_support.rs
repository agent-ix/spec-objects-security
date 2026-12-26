//! FR-083: the test support of clause packs, over invented records.

use std::fs;
use std::path::{Path, PathBuf};

use agent_ix_clause_pack_test_support::{
    Absent, ClauseIndex, ClauseRef, Pack, Problem, check_module, check_output_names, copy_tree,
    files, installed_module_args, scratch_dir,
};
use ix_trace_rs::trace;
use serde_json::{Value, json};

fn write(path: &Path, contents: &str) {
    fs::create_dir_all(path.parent().expect("parent")).expect("create dir");
    fs::write(path, contents).expect("write");
}

/// An invented clause set with clauses `1` and `2`, both expecting `ledger`.
fn set(id: &str) -> Value {
    json!({
        "authority": "example.invalid",
        "id": id,
        "version": "1",
        "outputCatalog": {"ledger": {"kind": "record", "description": "An invented ledger."}},
        "clauses": [
            {"id": "1", "expectedOutputs": ["ledger"]},
            {"id": "2", "expectedOutputs": ["ledger"]}
        ]
    })
}

/// A module at `dir` that lists `listed` and holds `sets` under `clauses/`.
fn module(dir: &Path, listed: &[&str], sets: &[(&str, Value)]) {
    let mut manifest = "name: invented\nclause_sets:\n".to_string();
    for file in listed {
        manifest.push_str(&format!("  - clauses/{file}.json\n"));
    }
    write(&dir.join("manifest.yaml"), &manifest);
    for (file, document) in sets {
        write(
            &dir.join(format!("clauses/{file}.json")),
            &document.to_string(),
        );
    }
}

fn work(name: &str) -> PathBuf {
    scratch_dir(&format!("clause-pack-support-{name}"))
}

fn problems(dir: &Path) -> Vec<Problem> {
    check_module(dir).expect_err("the module is inconsistent").0
}

#[test]
#[trace("FR-083-AC-1")]
fn a_pack_takes_its_paths_from_the_given_root() {
    let root = work("pack");
    write(
        &root.join("package.json"),
        r#"{"name": "@agent-ix/spec-invented-pack"}"#,
    );
    let own = root.join("spec_invented_pack");
    module(&own, &["b", "a"], &[("b", set("b")), ("a", set("a"))]);
    let installed = root.join("tools/node_modules/@agent-ix");
    for name in ["spec-two", "spec-one", "other"] {
        write(&installed.join(name).join("manifest.yaml"), "name: x\n");
    }

    let pack = Pack::new(&root);
    assert_eq!(pack.own_name(), "spec-invented-pack");
    assert_eq!(pack.package(), own);
    assert_eq!(pack.fixtures(), root.join("tests/fixtures"));
    assert_eq!(
        pack.clause_set_files(),
        [
            ("a.json".to_string(), "example.invalid/a@1".to_string()),
            ("b.json".to_string(), "example.invalid/b@1".to_string()),
        ]
    );
    let args = |dirs: &[PathBuf]| -> Vec<String> {
        dirs.iter()
            .flat_map(|dir| ["--module".to_string(), dir.display().to_string()])
            .collect()
    };
    assert_eq!(
        installed_module_args(&installed),
        args(&[installed.join("spec-one"), installed.join("spec-two")])
    );
    // `MODULES_DIR` replaces the installed modules when it is set.
    let modules = std::env::var_os("MODULES_DIR").map_or(installed, PathBuf::from);
    let mut expected = installed_module_args(&modules);
    expected.extend(args(&[own]));
    assert_eq!(pack.module_args(), expected);
}

#[test]
#[trace("FR-083-AC-2")]
fn a_consistent_module_gives_its_clause_sets() {
    let dir = work("consistent");
    module(&dir, &["b", "a"], &[("a", set("a")), ("b", set("b"))]);
    let module = check_module(&dir).expect("consistent");
    assert_eq!(module.name, "invented");
    let keys: Vec<String> = module.sets.iter().map(|set| set.key()).collect();
    assert_eq!(keys, ["example.invalid/b@1", "example.invalid/a@1"]);
}

#[test]
#[trace("FR-083-AC-3")]
fn each_disagreement_of_a_module_is_reported() {
    let dir = work("manifest");
    let manifest = |reason: &str| vec![Problem::Manifest(reason.to_string())];
    write(&dir.join("manifest.yaml"), "clause_sets: []\n");
    assert_eq!(problems(&dir), manifest("no `name`"));
    write(&dir.join("manifest.yaml"), "name: invented\n");
    assert_eq!(problems(&dir), manifest("no `clause_sets`"));
    write(
        &dir.join("manifest.yaml"),
        "name: invented\nclause_sets: []\n",
    );
    assert_eq!(problems(&dir), manifest("no `clause_sets`"));

    let dir = work("files");
    module(
        &dir,
        &["a", "gone"],
        &[("a", set("a")), ("extra", set("x"))],
    );
    write(&dir.join("clauses/more.yaml"), "id: more\n");
    let found = problems(&dir);
    assert!(
        matches!(
            &found[..],
            [Problem::Unreadable { file, .. }, Problem::Unlisted(extra), Problem::Unlisted(more)]
                if file == "clauses/gone.json"
                    && extra == "clauses/extra.json"
                    && more == "clauses/more.yaml"
        ),
        "{found:?}"
    );

    let dir = work("yaml");
    write(
        &dir.join("manifest.yaml"),
        "name: invented\nclause_sets:\n  - clauses/a.yaml\n",
    );
    write(&dir.join("clauses/a.yaml"), "id: a\n");
    assert_eq!(
        problems(&dir),
        [Problem::Unreadable {
            file: "clauses/a.yaml".to_string(),
            reason: "only JSON clause sets are read".to_string(),
        }]
    );

    let dir = work("twice");
    module(
        &dir,
        &["a", "a", "copy"],
        &[("a", set("a")), ("copy", set("a"))],
    );
    assert_eq!(
        problems(&dir),
        [
            Problem::ListedTwice("clauses/a.json".to_string()),
            Problem::DuplicateSet {
                key: "example.invalid/a@1".to_string(),
                file: "clauses/copy.json".to_string(),
            },
        ]
    );

    let dir = work("uncatalogued");
    let mut other = set("b");
    other["clauses"][1]["expectedOutputs"] = json!(["journal"]);
    module(&dir, &["a", "b"], &[("a", set("a")), ("b", other)]);
    assert_eq!(
        problems(&dir),
        [Problem::UncataloguedOutput {
            file: "clauses/b.json".to_string(),
            clause: "2".to_string(),
            output: "journal".to_string(),
        }]
    );
}

#[test]
#[trace("FR-083-AC-8")]
fn output_names_are_compared_only_when_asked() {
    let conflict = Problem::CatalogConflict {
        output: "ledger".to_string(),
        first: "clauses/a.json".to_string(),
        second: "clauses/b.json".to_string(),
    };
    for (name, member, value) in [
        ("kind", "kind", "document"),
        ("description", "description", "Another ledger."),
    ] {
        let dir = work(name);
        let mut other = set("b");
        other["outputCatalog"]["ledger"][member] = json!(value);
        module(&dir, &["a", "b"], &[("a", set("a")), ("b", other)]);
        let checked = check_module(&dir).expect("each set is consistent");
        let found = check_output_names(&checked).expect_err("the sets differ");
        assert_eq!(found.0, std::slice::from_ref(&conflict), "{name}");
    }

    let dir = work("agree");
    module(&dir, &["a", "b"], &[("a", set("a")), ("b", set("b"))]);
    let checked = check_module(&dir).expect("consistent");
    assert_eq!(check_output_names(&checked), Ok(()));
}

#[test]
#[trace("FR-083-AC-9")]
fn the_module_of_this_repository_is_consistent() {
    let own = Path::new(env!("CARGO_MANIFEST_DIR")).join("spec_objects_security");
    let checked = check_module(&own).unwrap_or_else(|problems| panic!("{problems}"));
    let manifest = fs::read_to_string(own.join("manifest.yaml")).expect("manifest");
    let listed = manifest
        .lines()
        .filter(|line| line.starts_with("- clauses/"))
        .count();
    assert!(listed > 0);
    assert_eq!(checked.sets.len(), listed);
}

fn target(id: &str, clause: &str) -> ClauseRef {
    ClauseRef::from_json(&json!({
        "set": {"authority": "example.invalid", "id": id, "version": "1"},
        "clause": clause
    }))
    .expect("target")
}

#[test]
#[trace("FR-083-AC-4")]
fn a_crosswalk_target_resolves_or_names_what_is_absent() {
    let root = work("targets");
    let dependency = root.join("dependency");
    module(&dependency, &["base"], &[("base", set("base"))]);
    let plain = root.join("plain");
    write(&plain.join("manifest.yaml"), "name: plain\n");
    let own = root.join("own");
    let mut source = set("own");
    source["crosswalks"] = json!([{
        "sourceClause": "1",
        "target": {"set": {"authority": "example.invalid", "id": "base", "version": "1"}, "clause": "2"},
        "relation": "informative"
    }]);
    module(&own, &["own"], &[("own", source)]);

    let index = ClauseIndex::load(&[&dependency, &plain]).expect("index");
    let checked = check_module(&own).expect("consistent");
    let crosswalks = checked.sets[0].crosswalks();
    assert_eq!(crosswalks, [("1".to_string(), target("base", "2"))]);
    assert_eq!(index.resolve(&crosswalks[0].1), Ok(()));
    assert_eq!(
        index.resolve(&target("missing", "1")),
        Err(Absent::Set("example.invalid/missing@1".to_string()))
    );
    assert_eq!(
        index.resolve(&target("base", "9")),
        Err(Absent::Clause {
            set: "example.invalid/base@1".to_string(),
            clause: "9".to_string(),
        })
    );
}

#[test]
#[trace("FR-083-AC-5")]
fn an_unreadable_dependency_set_gives_no_index() {
    let dir = work("unreadable");
    module(&dir, &["base"], &[]);
    write(&dir.join("clauses/base.json"), "{");
    let found = ClauseIndex::load(&[&dir]).expect_err("unreadable").0;
    assert!(
        matches!(&found[..], [Problem::Unreadable { file, .. }] if file == "clauses/base.json"),
        "{found:?}"
    );
    for (field, value) in [
        ("crosswalks", json!({})),
        ("crosswalks", json!([{"sourceClause": "1"}])),
        ("outputCatalog", json!([])),
        ("clauses", json!([{"id": "1", "expectedOutputs": "ledger"}])),
    ] {
        let mut malformed = set("base");
        malformed[field] = value;
        module(&dir, &["base"], &[("base", malformed)]);
        let found = ClauseIndex::load(&[&dir]).expect_err("malformed field").0;
        let expected_field = if field == "clauses" {
            "expectedOutputs"
        } else {
            field
        };
        assert!(
            matches!(&found[..], [Problem::Unreadable { file, reason }]
                if file == "clauses/base.json" && reason.contains(expected_field)),
            "{found:?}"
        );
    }
}

#[test]
#[trace("FR-083-AC-3", "FR-083-AC-4")]
fn set_identity_keeps_id_and_version_separate() {
    let dir = work("identity");
    let first = set("base@draft");
    let mut second = set("base");
    second["version"] = json!("draft@1");
    second["clauses"] = json!([{"id": "3"}]);
    module(
        &dir,
        &["first", "second"],
        &[("first", first), ("second", second)],
    );

    assert_eq!(
        check_module(&dir).expect("distinct identities").sets.len(),
        2
    );
    let index = ClauseIndex::load(&[&dir]).expect("index");
    assert_eq!(index.resolve(&target("base@draft", "1")), Ok(()));
    let mut other = target("base", "3");
    other.version = "draft@1".to_string();
    assert_eq!(index.resolve(&other), Ok(()));
    other.clause = "1".to_string();
    assert!(matches!(index.resolve(&other), Err(Absent::Clause { .. })));
}

#[test]
#[trace("FR-083-AC-6")]
fn a_copied_tree_holds_every_file_of_the_source() {
    let root = work("copy");
    let (from, to) = (root.join("from"), root.join("to"));
    write(&from.join("a.txt"), "a");
    write(&from.join("deep/er/b.txt"), "b");
    copy_tree(&from, &to);
    assert_eq!(files(&to), files(&from));
    assert_eq!(files(&to).len(), 2);
    for path in files(&from) {
        assert_eq!(
            fs::read(to.join(&path)).expect("copy"),
            fs::read(from.join(&path)).expect("source")
        );
    }
}
