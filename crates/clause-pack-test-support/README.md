# agent-ix-clause-pack-test-support

Test support for a clause pack: a module whose `manifest.yaml` lists clause sets.
The requirement is [FR-083](../../spec/functional/FR-083-clause-pack-test-support-crate.md).

Version 0.1.0 is available from a revision of this repository:

```toml
[dev-dependencies]
agent-ix-clause-pack-test-support = { git = "https://github.com/agent-ix/spec-objects-security", rev = "<commit>" }
```

## A pack's own tests

`bind_pack!` defines `root`, `fixtures`, `own_name`, `package`, `quire`,
`quoin`, `modules_dir`, `module_named`, `module_args`, `evaluate`,
`publish_check`, `clause_set_files` and `scratch` for the repository that calls
it, and re-exports `Outcome`, `Query`, `run`, `files` and `copy_tree`. A pack
calls it in `tests/support/mod.rs`:

```rust,no_run
mod support {
    agent_ix_clause_pack_test_support::bind_pack!();
}
# fn main() {}
```

The layout it expects: `package.json` named `@agent-ix/<name>`, the module in
`<name with _ for ->/`, fixtures in `tests/fixtures/`, and the CLIs and modules
under `tools/node_modules/`. `QUIRE`, `QUOIN` and `MODULES_DIR` override them.
For a pack that builds its CLIs in different locations, pass
`Pack::new(env!("CARGO_MANIFEST_DIR")).with_tool_paths(quire, quoin)` to
`bind_pack!`. The environment overrides still apply.

## Manifest and catalog

`check_module(dir)` gives the clause sets of a module, or every disagreement
between its manifest, its files and each set's output catalog. It reads JSON
clause sets only.

A catalog belongs to one set. A pack that keeps one catalog for all its sets
also calls `check_output_names`.

## Crosswalk targets

```rust,no_run
use agent_ix_clause_pack_test_support::{ClauseIndex, ClauseRef, Pack, check_module};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pack = Pack::new(".");
    let index = ClauseIndex::load(&[pack.module_named("spec-invented")])?;
    for set in check_module(&pack.package())?.sets {
        for (_source, target) in set.crosswalks() {
            index.resolve(&target)?;
        }
    }
    // A target held in another field is read the same way.
    let row = serde_json::json!({"target": {}});
    if let Some(target) = ClauseRef::from_json(&row["target"]) {
        index.resolve(&target)?;
    }
    Ok(())
}
```

`resolve` tells a missing clause set from a missing clause.

## A composed corpus

`files`, `copy_tree`, `scratch_dir` and `installed_module_args` are bound to no
pack, so a test of any module can compose its own corpus with them.
