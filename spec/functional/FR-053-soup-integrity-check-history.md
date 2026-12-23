---
id: FR-053
title: "A SOUP record preserves component integrity check evidence"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-009"
    type: depends_on
---
# FR-053: A SOUP record preserves component integrity check evidence

## Description

A SOUP record may preserve one or more checks of the component revision named
by the record. The first supported method is comparison with a published
SHA-256 digest. The record carries change and source references, both digests,
and the stated result. A reader compares the digests and refuses an outcome
that disagrees. The schema records evidence; it does not authenticate the
source, infer trust from a name, or decide whether the component is acceptable.
A person's separate signed acceptance is bound to the exact committed record
revision by the consuming workflow.

## Inputs

- A `soup_record` as specified by [FR-009](./FR-009-soup-record-identity-and-promotion.md).
- Optional `integrity_checks` entries describing checks of a named component
  change against a referenced published digest.

## Outputs

- A generated `IntegrityCheck` JSON Schema and an optional `integrity_checks`
  array on the generated `SoupRecord` schema.

## Behavior

- The reader of a history is the program that builds the SOUP report from these
  records and checks the signed-off integrity history. This module ships no
  reader.
- A `soup_record` SHALL admit an absent `integrity_checks` field or an array of
  zero or more integrity check entries.
- Each entry SHALL require nonempty `change_ref` and `source_ref`, `method`
  equal to `published_sha256`, `expected_digest` and `observed_digest` as 64
  lowercase hexadecimal characters, and `outcome` equal to `matched` or
  `mismatched`.
- A reader SHALL treat `matched` as consistent exactly when the expected and
  observed digests are equal, and `mismatched` as consistent exactly when they
  are unequal. JSON Schema alone does not compare these fields.
- A record SHALL preserve multiple entries as history without implying that a
  later entry erases an earlier result. A reader SHALL refuse the history if
  any entry's stated outcome contradicts its expected and observed digests;
  it SHALL NOT select a later consistent entry to hide an earlier contradiction.
- The schema SHALL encode evidence only. It SHALL declare no signer,
  acceptance, trust, or acceptability field.
- A person's signature over the exact committed record revision remains a
  responsibility of the consuming workflow.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-053-AC-1 | The emitted `SoupRecord` schema admits `integrity_checks` as optional, and each array item requires `change_ref`, `method`, `source_ref`, `expected_digest`, `observed_digest`, and `outcome`. | Test |
| FR-053-AC-2 | Absent, empty, and multiple-entry histories validate; a valid single entry validates; empty references, malformed digests, an unsupported method, and an unknown outcome fail schema validation. | Test |
| FR-053-AC-3 | Module extraction preserves method and outcome as supplied and its schema validates their closed vocabularies and digest shapes. This is evidence validation only; it does not establish digest/outcome consistency. | Test and inspection |
| FR-053-AC-4 | Retired here (2026-12-22): this is not behaviour of this repository. The program that builds the SOUP report from these records and checks the signed-off integrity history owns it: it accepts an empty history, for which "no vendor component check" is the accepted answer, accepts valid singleton and multiple-entry histories, and refuses a history containing any entry whose stated outcome contradicts digest equality, including when a later entry is consistent. | Withdrawn |

## Dependencies

- **Upstream**: [FR-009](./FR-009-soup-record-identity-and-promotion.md).
- **Downstream**: The consuming signed-record workflow.
