---
id: FR-046
title: "Declare namespaced characteristics on data classifications"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-023"
    type: depends_on
---
# FR-046: Declare namespaced characteristics on data classifications

## Description

The module SHALL let a data classification state project- or industry-defined
characteristics in a separate optional list. Field-level flows reuse the
classification identity rather than maintaining their own classification vocabulary.

## Behavior

- A `data_classification` MAY state `characteristics` as a nonempty, unique list of
  lowercase `namespace:name` tokens. The namespace accepts dot-separated
  segments. Each segment and the name begin with a letter and then accept
  letters, digits, hyphens and underscores.
- The module SHALL carry the list into the typed record in authored order.
  The module SHALL preserve the optional regulated categories of
  [FR-023](./FR-023-regulated-data-categories-on-data-classification.md) and
  the confidentiality level.
  An omitted characteristic list supplies no characteristic.
- The module SHALL read classifications and their characteristics as authored.
  A characteristic supplies no implicit regulated category or confidentiality level.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-046-AC-1 | A diagnosis classification retains its authored regulated categories alongside its clinical characteristic. A turbine classification states its industrial characteristic without acquiring a regulated category. A preexisting classification with no characteristics still validates and extracts without a characteristic list. | Test |
| FR-046-AC-2 | An empty list, duplicate token or token without a namespace is rejected. | Test |

## Dependencies

- [FR-023](./FR-023-regulated-data-categories-on-data-classification.md) defines the independent regulated category vocabulary.
