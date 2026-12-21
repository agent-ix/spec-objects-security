---
id: FR-033
title: "The module declares the NIST CSF 2.0 Core as a clause set"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-017"
    type: "extends"
  - target: "ix://agent-ix/quire-rs/FR-083"
    type: "depends_on"
  - target: "ix://agent-ix/quire-rs/FR-073"
    type: "depends_on"
---
# FR-033: The module declares the NIST CSF 2.0 Core as a clause set

## Description

The NIST Cybersecurity Framework 2.0 is the common language US operators of critical infrastructure use for
cybersecurity outcomes. This module ships its Core as a clause set, `nist/csf@2.0`, beside NIST SP 800-53 and OWASP ASVS
([FR-017](./FR-017-module-declares-nist-and-asvs-clause-sets.md)), so a control can map to a CSF outcome and a submission
profile ([FR-034](./FR-034-nist-csf-submission-profile.md)) can lay the outcomes out over dossier documents.

The source is NIST CSWP 29 (February 2024), a work of the United States Government in the public domain. The
[NIST Online Informative Reference 186](https://csrc.nist.gov/projects/olir/informative-reference-catalog/details?referenceId=186)
(version 1.0.0, final November 2025) supplies the links from CSF 2.0 to SP 800-53 release 5.2.0.

## Behavior

- The manifest `clause_sets` list SHALL name `clauses/nist-csf-2.0.json`, keyed `nist/csf@2.0`.
- The set SHALL hold one clause for each of the 106 Subcategories of the CSF 2.0 Core, with the Subcategory identifier as
  its id (for example `GV.OC-01`).
- Each clause SHALL carry `force: recommended`, because the CSF is voluntary.
- Each clause SHALL carry a short title of at most 60 characters written in this module's own words, and no outcome text.
- Each clause SHALL carry in `subjects` its Function code (`gv`, `id`, `pr`, `de`, `rs` or `rc`), declared in a
  `function` classification dimension.
- The set declares no applicability: every outcome evaluates `binding`. Which outcomes an organisation targets is its
  own profile, which this set does not model.
- Each clause SHALL expect the `control-implementation` output.
- `rights.text` SHALL be `original`; `rights.licence` states the public-domain status.
- The set SHALL record each published OLIR 186 Subcategory-to-control pair whose control or control enhancement appears
  in `nist/sp800-53@5.2.0` as an `informative` crosswalk entry. These links point readers to potentially relevant controls.
  Each target uses the shipped control ID, for example `CP-2(8)` for `CP-02(08)`. The workbook's Category and control family
  references fall outside these endpoints. The `DE.AE-06` reference to `RA-4` also falls outside the shipped control set.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-033-AC-1 | The loaded manifest's `clause_sets` names `clauses/nist-csf-2.0.json`. | Inspection |
| FR-033-AC-2 | `quire clauses evaluate` over the set with no context reports 106 clauses, all `binding`, under the key `nist/csf@2.0`. | Test |
| FR-033-AC-3 | Every clause's `subjects` is its lower-case Function code, declared in `function`; every clause is `recommended`, has no `text`, and a title of at most 60 characters; `rights.text` is `original`. | Test |
| FR-033-AC-4 | `quire publish-check` over the module still exits 0. | Test |
| FR-033-AC-5 | The crosswalk's unique informative pairs equal the identifier pairs from the pinned OLIR 186 v1.0.0 workbook after normalizing target IDs and retaining only endpoints declared in `nist/csf@2.0` and `nist/sp800-53@5.2.0`. The comparison uses an independent identifier fixture extracted from the workbook's Relationships sheet. | Test |

## Dependencies

- **Upstream**: [FR-017](./FR-017-module-declares-nist-and-asvs-clause-sets.md); `agent-ix/quire-rs` FR-073 and FR-083
- **Downstream**: [FR-034](./FR-034-nist-csf-submission-profile.md); PLAT-2382
