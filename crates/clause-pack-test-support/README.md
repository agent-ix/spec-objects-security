# agent-ix-clause-pack-test-support

Test support for a clause pack: a module whose `manifest.yaml` lists clause sets.
The requirement is [FR-066](../../spec/functional/FR-066-clause-pack-test-support-crate.md).

Take it from a revision of this repository:

```toml
[dev-dependencies]
agent-ix-clause-pack-test-support = { git = "https://github.com/agent-ix/spec-objects-security", rev = "<commit>" }
```

## A pack's own tests

`bind_pack!` defines `root`, `fixtures`, `own_name`, `package`, `quire`,
`quoin`, `modules_dir`, `module_named`, `module_args`, `evaluate`,
`publish_check`, `clause_set_files` and `scratch` for the repository that calls
it, and re-exports `Outcome`, `Query`, `run`, `files` and `copy_tree`. A pack
needs one file, `tests/support/mod.rs`:

```rust,ignore
agent_ix_clause_pack_test_support::bind_pack!();
```

The layout it expects: `package.json` named `@agent-ix/<name>`, the module in
`<name with _ for ->/`, fixtures in `tests/fixtures/`, and the CLIs and modules
under `tools/node_modules/`. `QUIRE`, `QUOIN` and `MODULES_DIR` override them.

## Manifest and catalog

`check_module(dir)` gives the clause sets of a module, or every disagreement
between its manifest, its files and its output catalogs.

## Crosswalk targets

```rust,ignore
let index = ClauseIndex::load(&[module_named("spec-objects-security")])?;
let target = ClauseRef::from_json(&crosswalk["target"]);
index.resolve(&target.expect("target"))?;
```

`resolve` tells a missing clause set from a missing clause.

## A composed corpus

`files`, `copy_tree`, `scratch_dir` and `installed_module_args` are bound to no
pack, so a test of any module can compose its own corpus with them.
