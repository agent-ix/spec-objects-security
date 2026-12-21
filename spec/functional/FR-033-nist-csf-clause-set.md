---
id: FR-033
title: "The module declares the NIST CSF 2.0 Core as a clause set"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-017"
    type: "extends"
  - target: "ix://agent-ix/quire-rs/FR-083"
    type: "depends_on"
---
# FR-033: The module declares the NIST CSF 2.0 Core as a clause set

## Description

The NIST Cybersecurity Framework 2.0 is the common language US operators of critical infrastructure use for
cybersecurity outcomes. This module ships its Core as a clause set, `nist/csf@2.0`, beside NIST SP 800-53 and OWASP ASVS
([FR-017](./FR-017-module-declares-nist-and-asvs-clause-sets.md)), so a control can map to a CSF outcome and a submission
profile ([FR-034](./FR-034-nist-csf-submission-profile.md)) can lay the outcomes out over dossier documents.

The source is NIST CSWP 29 (February 2024), a work of the United States Government in the public domain.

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
- `rights.text` SHALL be `original`; `rights.licence` states the public-domain status. The set carries no crosswalk in
  this version; NIST's own CSF-to-SP 800-53 mapping is a follow-up.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-033-AC-1 | The loaded manifest's `clause_sets` names `clauses/nist-csf-2.0.json`. | Inspection |
| FR-033-AC-2 | `quire clauses evaluate` over the set with no context reports 106 clauses, all `binding`, under the key `nist/csf@2.0`. | Test |
| FR-033-AC-3 | Every clause's `subjects` is its lower-case Function code, declared in `function`; every clause is `recommended`, has no `text`, and a title of at most 60 characters; `rights.text` is `original`. | Test |
| FR-033-AC-4 | `quire publish-check` over the module still exits 0. | Test |

## Dependencies

- **Upstream**: [FR-017](./FR-017-module-declares-nist-and-asvs-clause-sets.md); `agent-ix/quire-rs` FR-083
- **Downstream**: [FR-034](./FR-034-nist-csf-submission-profile.md); PLAT-2382
