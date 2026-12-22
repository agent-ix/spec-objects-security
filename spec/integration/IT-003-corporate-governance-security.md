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

Verify that the released Quire CLI that `tools/package.json` pins loads the pinned Security, Governance
and vocabulary modules together and validates and extracts a synthetic
security governance corpus.

## Target Integration

Quire's composed module loader combines the six explicit Git module roots and
applies their declared relation vocabulary to the same corpus.

## Preconditions

- A scratch directory for the six module roots and a copy of the test corpus.
- The released Quire CLI that `tools/package.json` pins. `make modules` installs it under `tools/node_modules/.bin/`.
- `SECURITY_REV` is the full Git commit of the Security module under review. Stage these module directories from the named commits.

| Repository | Module directory | Git revision |
|---|---|---|
| `agent-ix/spec-artifacts-process` | `spec_artifacts_process` | `17da2da1772e03c300c7e577f4e96c06a7a7b745` |
| `agent-ix/spec-objects-architecture` | `spec_objects_architecture` | `df01e2430759452fdea23ef95cd7e251976719c3` |
| `agent-ix/spec-artifacts-iso` | `spec_artifacts_iso` | `88b2a8e041db3b889bd6ecf7170d8447a0b83a68` |
| `agent-ix/spec-objects-safety` | `spec_objects_safety` | `8e9b1f23f809aeef873e3a5574835718e7f7f39d` |
| `agent-ix/spec-objects-governance` | `spec_objects_governance` | `f9dad0d7580a9232b018d2028b953c8b3d42b411` |
| `agent-ix/spec-objects-security` | `spec_objects_security` | `SECURITY_REV` |

Quoin 0.40.1's installer refuses the Security manifest's FR-103 `path_families`
with `QM026_PACK_LOAD_FAILED`. Quoin installation requires a native engine
that supports FR-103. The procedure uses exact Git module roots and released
Quire directly.

## Inputs

- `examples/corporate-governance/`, containing policy, role, control, threat,
  risk, and audit-finding documents with synthetic identifiers and statements.
- `tests/fixtures/invalid/policy-governs-threat/security/spec/corporate-governance/policy.md`, a negative
  policy document to substitute for the valid example policy.

## Test Procedure

1. Extract each module directory to the scratch directory with `git archive`
   at its named revision. Use each directory containing `manifest.yaml` as a
   separate `--module` argument for every Quire command below.
   - IT-003-SC-01: The arguments name all six staged module roots.
   - IT-003-SC-02: Quire loads the Security manifest and its FR-103 declarations.
2. Run `quire validate --okf` on `examples/corporate-governance/` with the
   six module arguments.
   - IT-003-SC-03: the six synthetic documents validate with no finding for a
     Security-authored link.
3. Run `quire extract` with the six module arguments for each of `policy.md`,
   `control.md`, `risk.md` and `audit_finding.md`.
   - IT-003-SC-04: each extraction contains its authored record and edges:
     policy `governs`, control `implements` and `mitigates`, risk `arises_from`,
     and finding `traces_to` and `references`.
4. Replace the example `policy.md` in a copy of the corpus with the negative
   fixture and run `quire validate --okf --strict` against the same six module
   roots.
   - IT-003-SC-05: validation reports `disallowed-edge-target` for a policy
     `governs` edge to a `threat` and exits non-zero.
5. Discard the scratch directory and corpus copy.
   - IT-003-SC-06: the user's installed modules and source checkouts remain intact.

## Expected Results

Quire loads all six modules from the named Git revisions. The positive
corpus validates and extracts the documented links. The negative policy
target is refused. Combined validation in step 2 checks resolved link
targets.

## Dependencies

**Upstream**: [FR-003](../functional/FR-003-semantic-manifest-contract.md).
**Downstream**: none.
