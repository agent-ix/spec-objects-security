---
id: FR-066
title: "A Rust crate gives clause packs their test support"
type: FR
---
# FR-066: A Rust crate gives clause packs their test support

## Description

A clause pack is a module whose manifest lists clause sets. Its tests run the
Quire and Quoin CLIs over those sets, check that the manifest and the output
catalogs agree, and check that a crosswalk names a clause which an installed
dependency module holds. The crate `agent-ix-clause-pack-test-support` in
`crates/clause-pack-test-support/` gives every pack that support from a revision
of this repository, so that no pack keeps a copy.

## Inputs

- The repository root of the pack that is tested: `package.json`, the module
  directory named after the package and, under it, `manifest.yaml` and
  `clauses/`.
- The directory of installed modules, `MODULES_DIR` or
  `tools/node_modules/@agent-ix`, and the CLIs, `QUIRE` and `QUOIN` or the
  binaries under `tools/node_modules/.bin/`.

## Outputs

| Item | Content |
|------|---------|
| `Pack`, `bind_pack!` | The paths, module arguments, CLI calls and clause-set list of one pack repository |
| `files`, `copy_tree`, `scratch_dir`, `installed_module_args` | Helpers for a corpus that a test composes, bound to no pack |
| `check_module` | The clause sets of a module, or every disagreement between its manifest, its files and each set's output catalog |
| `check_output_names` | The output names to which two sets of a module give a different kind or description |
| `ClauseIndex`, `ClauseRef` | The clauses that a list of modules holds, and whether a target is among them |

## Behavior

- The crate SHALL take every repository path from the root that the caller
  gives, and none from its own location.
- `check_module` SHALL report each of these, naming the file or the output: a
  manifest without a name or without a list of clause sets; a listed file that
  cannot be read as a clause set; a JSON or YAML file under `clauses/` that the
  manifest does not list; a file listed twice; two files with the same
  authority, id and version; and a clause that expects an output its set's
  catalog lacks.
- `check_module` SHALL NOT compare the catalogs of two sets. In `clause-set-v1`
  a catalog belongs to one set, so one name may mean different things in two
  sets.
- `check_output_names` SHALL report each output name to which two sets give a
  different kind or description. A pack that keeps one catalog for all its sets
  calls it.
- The crate SHALL read JSON clause sets only, and SHALL report a listed file
  with another extension. Quire also reads YAML clause sets. No pack ships one,
  and the types of `quire-rs` would add the engine and its parsers to the test
  build of every pack.
- `check_module` SHALL report every disagreement that it finds, not only the
  first.
- `ClauseIndex` SHALL tell a target whose clause set no module holds from a
  target whose set is held and whose clause is not.
- A clause set that a listed module names and that cannot be read SHALL be an
  error of the index, and never an absent target.
- The crate SHALL NOT evaluate applicability. Quire does.
- The crate SHALL hold no clause text, no catalog entry and no pack name. Its
  tests SHALL use invented records.
- A change of the public interface SHALL raise the version of the crate in the
  same change. A user pins a revision of this repository.
- The crate SHALL NOT be published to a registry, and is no part of the npm
  package.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-066-AC-1 | For an invented pack repository, the package name, module directory, fixture directory and clause-set list come from the given root, and the module arguments name the installed `spec-*` modules in name order, with the module of the pack last. | Test |
| FR-066-AC-2 | `check_module` accepts a consistent invented module and gives its clause sets. | Test |
| FR-066-AC-3 | For an invented module with each disagreement listed under Behavior, `check_module` reports that disagreement, and reports two together when two are present. | Test |
| FR-066-AC-4 | A crosswalk target in an installed invented dependency module resolves. A target in a set that no module holds, and a target of a clause that its set lacks, are each reported as such. | Test |
| FR-066-AC-5 | A dependency module that lists a clause set which cannot be read gives an error and no index. | Test |
| FR-066-AC-6 | A copy of a directory tree holds every file of the source, at the same relative path and with the same bytes. | Test |
| FR-066-AC-7 | The crate is not publishable, is no part of the npm package, and its sources and its tests of invented modules hold no record of a clause pack. | Inspection |
| FR-066-AC-8 | `check_output_names` reports two sets that give one output name a different kind, and two that give it a different description, and accepts sets that agree. `check_module` accepts all of them. | Test |
| FR-066-AC-9 | `check_module` accepts the module of this repository and gives every clause set that its manifest lists. | Test |

## Dependencies

- **Upstream**: [FR-051](./FR-051-reporting-obligations-in-source-clause-packs.md)
  for clause packs, and `agent-ix/quire-rs` for the `clause-set-v1` format that
  the crate reads.
