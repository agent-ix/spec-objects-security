---
id: FR-017
title: "The module declares the NIST SP 800-53 and OWASP ASVS clause sets with truthful rights metadata"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/US-001"
    type: "implements"
  - target: "ix://agent-ix/spec-objects-security/FR-003"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-security/FR-014"
    type: "depends_on"
  - target: "ix://agent-ix/quire-rs/FR-083"
    type: "depends_on"
---
# FR-017: The module declares the NIST SP 800-53 and OWASP ASVS clause sets with truthful rights metadata

## Description

Controls map to clauses ([FR-014](./FR-014-control-mappings-are-clause-references.md)), so the clause sets of the two free
standards the security analysis maps have a home. That home is this module. It declares the sets in its manifest
`clause_sets` list (`agent-ix/quire-rs` FR-083), each with rights metadata that states its source licence. Authoring the
clause content is PLAT-1521 (NIST SP 800-53) and PLAT-1522 (OWASP ASVS 5.0); this requirement fixes the keys, the home and
the rights rule they follow. `agent-ix/quoin` FR-172 states the same decision from the skill's side.

## Behavior

- The manifest `clause_sets` list SHALL name two sets, keyed `nist/sp800-53@5.2.0` and `owasp/asvs@5.0.0`. [FR-033](./FR-033-nist-csf-clause-set.md) adds a third, `nist/csf@2.0`.
- Each set's rights metadata SHALL state the licence of its source.
- Each set's `rights.text` SHALL be `none`, `original` or `explicitly_cleared`.
- No set's `rights.text` SHALL be `licensed`.
- The module SHALL carry no clause text beyond what its source licence allows.
- `quire publish-check` over the module SHALL exit 0.
- The module SHALL declare no clause set for a licence-restricted standard.
- Each set's `rights` SHALL carry a `licence` string that names the licence of its source and, where the licence has a canonical URI, that URI. The `licence` of the NIST set states that the source is a work of the United States Government in the public domain.
- Where a licence imposes attribution or share-alike terms, the set's `rights` SHALL carry an `attribution` string naming the work, its author and the licence URI, and a `share_alike` string that states what the term applies to. The ASVS set (CC BY-SA 4.0) carries both; the NIST set carries neither.
- The keys `licence`, `attribution` and `share_alike` are informational. The engine ignores them, and `rights.text` remains the only publishability signal.
- Each clause SHALL carry in `subjects` the value of its classification dimension: the family code (NIST, for example `ac`) or the chapter id (ASVS, for example `V6`). That value is one of the declared dimension's values and matches the family or chapter of the clause's official id.
- The NIST set SHALL model the SP 800-53B low, moderate and high baselines as an ordered `baseline` dimension. A control that no baseline selects evaluates `not_binding` under every baseline, so a matrix shows it as not applicable. The OSCAL privacy baseline and the organisation-wide applicability of the PM and PT families are not modelled in this version.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-017-AC-1 | The loaded manifest's `clause_sets` names `nist/sp800-53@5.2.0` and `owasp/asvs@5.0.0` (and `nist/csf@2.0`, per FR-033). | Inspection |
| FR-017-AC-2 | Each of the two sets declares rights metadata naming its source licence and a `rights.text` of `none`, `original` or `explicitly_cleared`. | Inspection |
| FR-017-AC-3 | `quire publish-check --module <this module>` exits 0. | Test |
| FR-017-AC-4 | A fixture manifest declaring a set with `rights.text: licensed` makes `quire publish-check` exit non-zero. | Test |
| FR-017-AC-5 | Each set's `rights` carries a non-blank `licence`; the NIST `licence` states the public-domain status; the ASVS `licence` and `attribution` contain the CC BY-SA 4.0 licence URI and the ASVS `share_alike` is non-blank; the NIST `rights` has no `attribution` or `share_alike`. | Inspection |
| FR-017-AC-6 | Every clause's `subjects` is exactly its family code or chapter id, that value is declared in the set's `family` or `chapter` dimension, and it equals the family or chapter of the clause's id. | Inspection |
| FR-017-AC-7 | Evaluating the NIST set with `baseline` low, moderate or high binds 149, 287 and 370 clauses, a control in no baseline is `not_binding`, and with no baseline every clause is `unresolved`; evaluating the ASVS set with `level` 1, 2 or 3 binds 70, 253 and 345 clauses, and with no level every clause is `unresolved`. | Test |

Amended 2026-12-20: FR-017-AC-1, AC-2, AC-5 and AC-6 read the set files directly in the pytest suite removed with the Python tooling, and are verified by inspection; `cargo test` evaluates both declared sets with `quire clauses evaluate` (FR-017-AC-7) and runs `quire publish-check` (FR-017-AC-3, FR-017-AC-4).

## Dependencies

- **Upstream**: [FR-003](./FR-003-semantic-manifest-contract.md), [FR-014](./FR-014-control-mappings-are-clause-references.md); `agent-ix/quire-rs` FR-083
- **Downstream**: `agent-ix/quoin` FR-172; PLAT-1521 and PLAT-1522 author the clause content
