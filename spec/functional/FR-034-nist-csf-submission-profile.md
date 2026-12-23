---
id: FR-034
title: "The module ships the NIST CSF 2.0 submission profile"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-033"
    type: "extends"
  - target: "ix://agent-ix/quoin/FR-244"
    type: "references"
---
# FR-034: The module ships the NIST CSF 2.0 submission profile

## Description

The module SHALL ship `submissions/nist-csf-2.0.yaml`, a quoin `submission-profile-v1` document (quoin FR-244) that lays
out the CSF 2.0 outcomes ([FR-033](./FR-033-nist-csf-clause-set.md)) over the dossier documents the package consumer (FR-070) generates. Outcomes
a product's records can show (software inventory, data flows, threats and vulnerabilities, access control, data
protection, logging, secure development, configuration and change records, vulnerability disclosure) sit in sections
with the documents that show them. Organisation-wide outcomes (governance, training, physical security, monitoring,
incident response and recovery) are items the client supplies.

## Behavior

- The profile SHALL name every clause of `nist/csf@2.0` in exactly one section, and no clause the set does not declare.
- Each section SHALL name only document kinds quoin registers, or client-provided items in this module's own words.
- The profile SHALL NOT state that any outcome is achieved or that a section is satisfied.
- The profile names `security-controls`, so it needs a package consumer with that generator (FR-070).
- The npm package SHALL include `submissions/nist-csf-2.0.yaml`.
- When a repository selects `nist/csf@2.0` through a source profile and uses the resulting applicability report with
  `nist-csf-2.0`, the exported package SHALL show which sections apply and list gaps in the evidence for those sections.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-034-AC-1 | Each key parsed from the submission profile is exactly `nist/csf@2.0`. Each clause in the set appears once across the profile's sections. A profile that refers to 2.1 fails the check. | Test |
| FR-034-AC-2 | The submission loader of the package consumer (FR-070) accepts the shipped profile and rejects a YAML block list containing an unregistered document kind, identifying the kind in its error. | Test |
| FR-034-AC-3 | The npm archive contains `package/submissions/nist-csf-2.0.yaml` with the shipped profile contents. | Test |
| FR-034-AC-4 | With `nist/csf@2.0` selected by a source profile and the resulting applicability report provided to the package consumer, a repository missing the promised verification evidence exports a CSF 2.0 bundle with the verification section marked as applicable and its known document gap recorded. | Test |

The page [submission package tests](../../tests/data/submission-acceptance.md) says how to run the test and what a run records. No complete run of the export tests is recorded yet.

## Dependencies

- **Upstream**: [FR-033](./FR-033-nist-csf-clause-set.md); quoin FR-244 (format), FR-249 (`security-controls`).
- **Downstream**: quoin FR-245 and FR-246 read the profile; PLAT-2382.
