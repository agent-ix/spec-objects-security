---
id: FR-037
title: "The module ships the CISA secure software development attestation clause set"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-035"
    type: "references"
---
# FR-037: The module ships the CISA secure software development attestation clause set

## Description

Software producers that sell to US federal agencies sign CISA's Secure Software Development Attestation Form (Version
1.0, OMB Control No. 1670-0052). The form is a work of the United States Government and is in the public domain. The
module SHALL ship `clauses/cisa-ssd-attestation-1.0.json`, a `clause-set-v1` set `cisa/ssd-attestation@1.0` with one
clause per attestation item: `1a` to `1f`, `2`, `3`, `4`, `4a`, `4b` and `4c`.

## Behavior

- Each clause carries the item number as its id, a short title in this module's own words, and one `group` value:
  `environment` (item 1), `supply-chain` (2), `provenance` (3) or `vulnerabilities` (4).
- Every item is `mandatory` for a producer that submits the form, and binds without context.
- The set SHALL NOT carry the form's text or its references to SSDF tasks; `crosswalks` is empty. A crosswalk to
  `nist/ssdf@1.1` belongs in a crosswalk repository.
- The set SHALL NOT carry a `text` member or state that a producer meets an item. The completed form and any
  qualifying third-party assessment are producer-supplied evidence; the agency determines whether it accepts them.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-037-AC-1 | `quire clauses evaluate` reports exactly `1a`, `1b`, `1c`, `1d`, `1e`, `1f`, `2`, `3`, `4`, `4a`, `4b` and `4c` of `cisa/ssd-attestation@1.0` as binding without context. | Test |
| FR-037-AC-2 | Each item carries its group and an original title of at most 60 characters; no clause has a `text` member and the set has no crosswalk. | Test and inspection |

## Dependencies

- **Related**: [FR-035](./FR-035-nist-ssdf-clause-set.md) (SSDF 1.1); PLAT-2392.
