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

## Target Integration

The system under test is `spec_objects_security/` as consumed by the published
Quoin CLI 0.58.0 (FR-070, FR-073, FR-075). The integration type is a local CLI
invocation over the filesystem; no network read is involved. The shipped
manifest is the Security 0.21.0 manifest and declares twenty-nine semantic
exports.

## Preconditions

Quoin CLI 0.58.0 with the module installer is on `PATH`. A temporary HOME is
created for the invocation so the user's real module registry is untouched.
The published Security 0.21.0 module is installed into that HOME first. The
`quoin module` listing is recorded, including its `spec-objects-security`
entry, so that source and ref can be restored exactly after testing the branch.

## Inputs

The module directory `spec_objects_security/` from this branch, containing
`manifest.yaml`, `schemas/`, and `skeletons/`.

## Test Procedure

1. Set `HOME` to the temporary directory, install the published Security
   0.21.0 module, and record `quoin module` output.
   - IT-002-SC-01: the listing is captured with the published
     `spec-objects-security` entry and its source and ref.
2. Run `quoin module install path:<checkout>/spec_objects_security` with that
   `HOME`.
   - IT-002-SC-02: exit code 0 and no `semantic.*` diagnostic at `error`
     severity.
3. Run `quoin module` with the same `HOME`.
   - IT-002-SC-03: the listing contains `spec-objects-security` sourced from
     the branch path.
4. Inspect the installed module root.
   - IT-002-SC-04: `semantic/package-manifest.json` exists with
     `package.identity` `agent-ix/spec-objects-security` and exactly the
     twenty-nine exports declared by the Security 0.21.0 manifest.
5. In the temporary module directory, make a copy of the manifest with the
   unknown key `semantic.foo` added, then attempt to install that copy using
   the same `HOME`.
   - IT-002-SC-05: the install exits nonzero and its diagnostic names
     `semantic.foo`.
6. Restore the recorded state unconditionally, whether or not steps 2–5
   passed: re-install the recorded published 0.21.0 source and ref.
   - IT-002-SC-06: `quoin module` equals the recording of step 1.
   - IT-002-SC-07: the restore step runs even when an earlier step failed.

## Expected Results

The install succeeds with exit code 0, the derived package manifest contains
all twenty-nine exports, the listing contains the installed module, a manifest
with `semantic.foo` is refused with that key named, and the prior module state
is restored. The test passes only when every per-step success criterion holds.

## Dependencies

**Upstream**: [FR-003](../functional/FR-003-semantic-manifest-contract.md).
**Downstream**: none.
