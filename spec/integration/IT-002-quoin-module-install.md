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
of FR-003-AC-7: the shipped manifest installs without a `semantic.*` error,
the module is listed, and an added unknown semantic key is refused with
`semantic.foo` named. FR-003-AC-1 defines the expected semantic contract; this
procedure checks that the installed package manifest retains its identity and
all 29 declared exports.

## Target Integration

The system under test is `spec_objects_security/` as consumed by the Quoin
build containing the paired embedded-reader fix and embedded Quire 0.72.0
(FR-070, FR-073, FR-075). Record the actual Quoin build identifier in the
demonstration output. The integration type is a local CLI invocation over the
filesystem; no network read is involved. The published Security 0.21.0 npm
package declares the same twenty-nine semantic exports as this branch.

## Preconditions

The Quoin build described above is on `PATH`. Stage and extract the published
Security 0.21.0 npm package locally before the run. Create a scratch directory
for `HOME` and `IX_HOME`, and an explicit scratch `--config-root`; pass all
three on every Quoin invocation, together with `--no-project-config`. This
isolates the registry even if the caller inherited other IX configuration.
Install the
published module from its extracted local package path into this scratch
registry before recording the baseline listing. The `spec-objects-security`
entry's identity, source, and ref are the state to restore.

## Inputs

The module directory `spec_objects_security/` from this branch, containing
`manifest.yaml`, `schemas/`, and `skeletons/`.

## Test Procedure

1. Run `quoin --version` and record its output. Set `HOME` to
   the scratch directory; set `IX_HOME` to its scratch directory and invoke
   Quoin with the explicit scratch `--config-root` and `--no-project-config`.
   Install the published Security
   0.21.0 package from its extracted local path, then record the `quoin module`
   listing using the same options and environment.
   - IT-002-SC-01: the listing is captured with the published
     `spec-objects-security` entry and its source and ref.
2. Run `quoin module install path:<checkout>/spec_objects_security` with the
   same `HOME`, `IX_HOME`, `--config-root`, and `--no-project-config`.
   - IT-002-SC-02: exit code 0 and no `semantic.*` diagnostic at `error`
     severity.
3. Run `quoin module` with the same `HOME`, `IX_HOME`, `--config-root`, and
   `--no-project-config`.
   - IT-002-SC-03: the listing contains `spec-objects-security` sourced from
     the branch path.
4. Inspect the installed module root.
   - IT-002-SC-04: `semantic/package-manifest.json` exists with
     `package.identity` `agent-ix/spec-objects-security` and exactly the
     twenty-nine exports declared by the Security 0.21.0 manifest:
     `auth_flow`, `permission`, `scope`, `role`, `secret`, `encryption_key`,
     `session_config`, `data_classification`, `class_reclassification`,
     `trust_boundary`, `audit_event`, `csrf_token`, `cors_policy`,
     `password_policy`, `mfa_method`, `jwt_claim`, `threat`, `control`, `risk`,
     `vulnerability`, `anomaly`, `asset`, `attack_surface`, `policy`,
     `audit_finding`, `soup_record`, `scope_exclusion`, `threat_model`, and
     `processing_activity`.
5. Copy the complete branch module directory to a scratch path, preserving
   its schemas, skeletons, clause sets, and other files. In the copy, add only
   the unknown key `foo` under `semantic`, then run
   `quoin module install path:<scratch-copy>` using the same `HOME`, `IX_HOME`,
   explicit `--config-root`, and `--no-project-config`.
   - IT-002-SC-05: the install exits nonzero and its diagnostic names
     `semantic.foo`.
6. Restore the recorded state unconditionally, whether or not steps 2–5
   passed: install the published 0.21.0 module again from its recorded local
   package path, using the same `HOME`, `IX_HOME`, `--config-root`, and
   `--no-project-config`.
   - IT-002-SC-06: the restored `spec-objects-security` listing record has
     the same stable identity, source, and ref as the baseline. Ignore the
     `installedAt` field, which changes when the module is reinstalled.
   - IT-002-SC-07: the restore step runs even when an earlier step failed.

## Expected Results

The specified Quoin build succeeds installing the branch with exit code 0, the
derived package manifest has identity `agent-ix/spec-objects-security` and
exactly the twenty-nine exports, the listing contains the installed module,
a full module copy with `semantic.foo` is refused with that path named, and
the published package's stable listing fields are restored. The test passes
only when every per-step success criterion holds.

## Dependencies

**Upstream**: [FR-003](../functional/FR-003-semantic-manifest-contract.md).
**Downstream**: none.
