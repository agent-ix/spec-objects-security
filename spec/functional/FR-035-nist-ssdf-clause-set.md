---
id: FR-035
title: "The module declares the NIST SSDF 1.1 as a clause set"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-017"
    type: "extends"
  - target: "ix://agent-ix/quire-rs/FR-083"
    type: "depends_on"
---
# FR-035: The module declares the NIST SSDF 1.1 as a clause set

## Description

The NIST Secure Software Development Framework is the set of secure development practices that US federal agencies
ask their software suppliers to follow. This module ships its tasks as a clause set, `nist/ssdf@1.1`, beside NIST
SP 800-53, OWASP ASVS and the NIST CSF 2.0 ([FR-017](./FR-017-module-declares-nist-and-asvs-clause-sets.md),
[FR-033](./FR-033-nist-csf-clause-set.md)), so a submission profile ([FR-036](./FR-036-nist-ssdf-submission-profile.md))
can lay the tasks out over dossier documents.

The source is NIST SP 800-218, Version 1.1 (February 2022), a work of the United States Government in the public
domain. SP 800-218 Rev. 1 (Version 1.2) was still a draft when this set was made; it is a follow-up once final.

## Behavior

- The manifest `clause_sets` list SHALL name `clauses/nist-ssdf-1.1.json`, keyed `nist/ssdf@1.1`.
- The set SHALL hold one clause for each of the 42 tasks of SSDF 1.1, with the task identifier as its id (for example
  `PO.1.1`). Tasks that Version 1.1 marks as moved elsewhere are not clauses.
- Each clause SHALL carry `force: recommended`, because SP 800-218 is guidance.
- Each clause SHALL carry a short title of at most 60 characters written in this module's own words, and no task text.
- Each clause SHALL carry in `subjects` its practice group code (`po`, `ps`, `pw` or `rv`), declared in a `group`
  classification dimension.
- The set declares no applicability: every task evaluates `binding`.
- Each clause SHALL expect the `practice-implementation` output.
- `rights.text` SHALL be `original`; `rights.licence` states the public-domain status. The set carries no crosswalk in
  this version.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-035-AC-1 | The loaded manifest's `clause_sets` names `clauses/nist-ssdf-1.1.json`. | Inspection |
| FR-035-AC-2 | `quire clauses evaluate` over the set with no context reports 42 clauses, all `binding`, under the key `nist/ssdf@1.1`. | Test |
| FR-035-AC-3 | Every clause's `subjects` is its lower-case group code, declared in `group`; every clause is `recommended`, has no `text`, and a title of at most 60 characters; `rights.text` is `original`. | Test |
| FR-035-AC-4 | `quire publish-check` over the module still exits 0. | Test |

## Dependencies

- **Upstream**: [FR-017](./FR-017-module-declares-nist-and-asvs-clause-sets.md); `agent-ix/quire-rs` FR-083
- **Downstream**: [FR-036](./FR-036-nist-ssdf-submission-profile.md); PLAT-2392
