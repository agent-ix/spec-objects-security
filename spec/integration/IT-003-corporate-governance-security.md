---
id: IT-003
title: "Validate security artifacts alongside corporate governance"
type: IT
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-003"
    type: verifies
---
# IT-003: Validate security artifacts alongside corporate governance

## Objective

Verify that the Quire CLI that the Makefile pins loads this module, the pinned
Governance module and the pinned vocabulary modules together, and validates and
extracts a synthetic security governance corpus.

## Target Integration

Quire's composed module loader combines seven explicit module roots and
applies their declared relation vocabulary to the same corpus.

## Preconditions

- `make modules` has installed the Quire CLI under `tools/quire-cli/bin/` and,
  under `tools/node_modules/`, the modules `spec-artifacts-iso`,
  `spec-objects-architecture`, `spec-objects-safety`, `spec-objects-business` and
  the governance module that `tools/package.json` pins, and
  `spec-artifacts-process` at the commit that the Makefile pins.
  Governance imports the types of Business.
- A scratch directory for a copy of the corpus.

## Inputs

- `examples/corporate-governance/`, containing policy, role, control, threat,
  risk, and audit-finding documents with synthetic identifiers and statements.
- `tests/fixtures/invalid/policy-governs-threat/security/spec/corporate-governance/policy.md`, a negative
  policy document to substitute for the valid example policy.

## Test Procedure

`tests/governance.rs` runs these steps in `make test`.

1. Name each of the six installed module roots and `spec_objects_security/` as
   a separate `--module` argument for every Quire command below.
   - IT-003-SC-01: the arguments name seven module roots, Governance and
     Business among them.
2. Run `quire validate --okf` on a copy of `examples/corporate-governance/`.
   - IT-003-SC-02: it exits zero and reports nothing about the six synthetic
     documents. With `--strict` it reports only that it does not check their two `ocl`
     clauses.
3. Run `quire extract` for each of `policy.md`, `control.md`, `risk.md` and
   `audit_finding.md`.
   - IT-003-SC-03: each extraction contains its authored record and edges:
     policy `governs`, control `implements` and `mitigates`, risk `arises_from`,
     and finding `traces_to` and `references`.
4. Replace the example `policy.md` in the copy of the corpus with the negative
   fixture and run `quire validate --okf --strict`.
   - IT-003-SC-04: validation reports the error `disallowed-edge-target` for a policy
     `governs` edge to a `threat` and exits non-zero.

## Expected Results

Quire loads all seven modules. The positive corpus validates and extracts the
documented links. The negative policy target is refused.

## Dependencies

**Upstream**: [FR-003](../functional/FR-003-semantic-manifest-contract.md).
**Downstream**: none.
