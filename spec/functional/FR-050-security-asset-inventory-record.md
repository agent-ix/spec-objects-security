---
id: FR-050
title: "A security asset may link to its governed inventory record"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-002"
    type: depends_on
---
# FR-050: A security asset may link to its governed inventory record

## Description

A Security `asset` may identify the corresponding Governance `governed_asset`
with one optional top-level `inventory_record` field. The field SHALL be a
`SemanticId` containing the fully qualified `ix://` identity of that inventory
record. Security SHALL NOT infer a target from a coincident local or trailing
identifier.

The field is a link hint for consumers. The Security module validates its
identity syntax but does not resolve the reference or decide whether the target
is a Governance `governed_asset`; Quoin performs that resolution when it builds
the security controls inventory.

## Behavior

- A Security `asset` MAY omit `inventory_record`.
- When authored, `inventory_record` SHALL be a `SemanticId` and SHALL preserve
  the exact qualified identity.
- A bare local identifier or another value that is not a `SemanticId` SHALL be
  refused by the Security asset schema.
- The field SHALL NOT replace `asset_id`, owner, classification, or other
  authored Security asset data.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-050-AC-1 | The generated Security `Asset` schema exposes optional top-level `inventory_record` as `SemanticId`. | Test |
| FR-050-AC-2 | Quire validates and extracts a fully qualified Governance inventory identity unchanged; an existing asset without `inventory_record` remains valid with the field absent. | Test |
| FR-050-AC-3 | A bare local inventory identifier is refused with a diagnostic for `inventory_record`. | Test |

## Dependencies

- [FR-002](./FR-002-emitted-json-schemas.md) defines generated schemas from
  TypeSpec declarations and their shared semantic-core types.
- [Governance FR-013](ix://agent-ix/spec-objects-governance/FR-013) defines the
  inventory record to which `inventory_record` may point.
