---
id: FR-043
title: "State an explicit and evidenced data reclassification"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-042"
    type: depends_on
  - target: "ix://agent-ix/quire-rs/spec/functional/FR-103"
    type: depends_on
---
# FR-043: State an explicit and evidenced data reclassification

## Description

The module SHALL expose a `class_reclassification` decision that authorizes
one specific substitution of a source classification with a resulting
classification. A field mapping that refers to such a decision supplies the
context for its use.

## Behavior

- A `class_reclassification` SHALL state its status as `proposed`,
  `rejected` or `approved`. An approved decision SHALL state the responsible
  owner, a nonblank rationale and at least one evidence entry with a
  reference and revision. The evidence entries identify the material on
  which the named owner based the decision.
- A decision SHALL use `reclassifies_from` and `reclassifies_to`
  relationships to identify its source and resulting `data_classification`.
  A decision that authorizes a substitution requires exactly one resolved
  class on each side. The module SHALL surface missing endpoints through
  declared relation checks. It SHALL expose each authored class edge to
  versioned path queries.
- A consumer SHALL apply a substitution only when the approved decision
  resolves and matches the mapping and active source class. A proposed,
  rejected, incomplete, conflicting or unrelated decision supplies no
  authority to remove a class. The decision is an authored assertion
  with versioned evidence references. Evaluation of the evidence's contents,
  the actor's authority and the actual transformation remain separate.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-043-AC-1 | An approved turbine aggregation decision reports its owner, rationale and versioned evidence and identifies the source and resulting classes through typed relations. An unapproved decision is projected with its authored status and no approval data. | Test |
| FR-043-AC-2 | An approved decision with a missing or blank owner, missing rationale, empty evidence or missing evidence revision fails validation. | Test |
| FR-043-AC-3 | A missing decision endpoint is uncovered, a dangling endpoint remains unresolved and duplicate or incorrectly typed endpoints are rejected. | Test |

## Dependencies

- [FR-042](./FR-042-field-classification-characteristics.md) defines characteristics of the linked classifications.
- Quire [FR-084](ix://agent-ix/quire-rs/spec/functional/FR-084) and [FR-103](ix://agent-ix/quire-rs/spec/functional/FR-103) supply relation coverage and traversal.
