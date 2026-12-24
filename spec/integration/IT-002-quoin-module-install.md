---
id: IT-002
title: "Module installs into Quoin with the semantic contract"
type: IT
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-003"
    type: "verifies"
---
# IT-002: Module installs into Quoin with the semantic contract

## Objective

Verify the boundary between this module's shipped directory and the Quoin
module installer: `quoin module install path:<dir>` SHALL accept the
`semantic` block, resolve every reference-form `data_schema`, verify every
`$ref`, derive the package manifest, and list the module. Without
this test, a module that Quire accepts but Quoin refuses would ship.

This integration discharges FR-003-AC-5 and the `quoin module install` half
of FR-003-AC-7.

## Target Integration

The system under test is `spec_objects_security/` as consumed by the Quoin
that `tools/package.json` pins, or by the one that `QUOIN` names. The
integration type is a local CLI invocation over the filesystem; no network
read is involved.

## Preconditions

`make modules` has installed the pinned Quoin. Every Quoin call runs with an
empty scratch directory as `HOME` and `IX_HOME`, so the modules of the user
stay as they are.

## Inputs

The module directory `spec_objects_security/`, containing `manifest.yaml`,
`schemas/`, and `templates/`.

## Test Procedure

`tests/quoin_install.rs` runs these steps in `make test`.

1. Run `quoin module list` in the empty home.
   - IT-002-SC-01: the listing holds no `spec-objects-security`.
2. Run `quoin module install path:<checkout>/spec_objects_security`.
   - IT-002-SC-02: exit code 0 and no `semantic.*` diagnostic.
3. Run `quoin module`.
   - IT-002-SC-03: the listing contains `spec-objects-security` with the
     source `path` and the directory of step 2.
4. Read `semantic/package-manifest.json` in the installed module root.
   - IT-002-SC-04: `package.identity` is `agent-ix/spec-objects-security`, and
     the exports are the thirty-nine object types that FR-003 names.
5. Copy the module directory. In the copy, add the unknown key `foo` under
   `semantic`. Run `quoin module install path:<scratch-copy>` in another empty
   home.
   - IT-002-SC-05: the install exits nonzero and its diagnostic names
     `semantic.foo`.
   - IT-002-SC-06: the listing of that home holds no `spec-objects-security`.

## Expected Results

The test passes only when every step's success criterion holds.

## Dependencies

**Upstream**: [FR-003](../functional/FR-003-semantic-manifest-contract.md).
**Downstream**: none.
