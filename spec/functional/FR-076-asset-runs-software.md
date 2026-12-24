---
id: FR-076
title: "An asset names the software versions it runs"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/US-001"
    type: implements
  - target: "ix://agent-ix/spec-objects-security/FR-009"
    type: depends_on
---
# FR-076: An asset names the software versions it runs

## Description

The module SHALL let an `asset`, such as a machine, name each firmware or
software version it runs, so that a `vulnerability` of one version can be
followed to the assets that run it.

## Inputs

- The `asset` and `soup_record` entries of the module manifest.

## Outputs

- The `runs` verb and `asset.allowed_links.runs` in the module manifest.

## Behavior

- The manifest SHALL declare the verb `runs` in the category `dependency`.
- The manifest SHALL list `soup_record`, and no other type, in `asset.allowed_links.runs`.
- The link SHALL be authored on the `asset`. A `soup_record` declares no outgoing link ([FR-012](./FR-012-soup-record-relations.md)).
- An `asset` MAY run no, one or several `soup_record` versions, and a version MAY be run by any number of assets.
- Quire SHALL report a `runs` link to a record of another type as `disallowed-edge-target`.
- The link carries no date of observation: a relationship declaration holds a verb, a target and a multiplicity only.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-076-AC-1 | Four assets and two firmware versions linked by `runs` validate in strict mode. | Test |
| FR-076-AC-2 | Starting at a `vulnerability`, following `affects` to a `soup_record` and `runs` back from it gives the assets that run that version and no others. | Test |
| FR-076-AC-3 | A `runs` link to a record that is not a `soup_record` is refused as `disallowed-edge-target`. | Test |
| FR-076-AC-4 | `asset` and `soup_record` records without the link stay valid. | Test |

## Dependencies

- **Upstream**: [FR-009](./FR-009-soup-record-identity-and-promotion.md), [FR-012](./FR-012-soup-record-relations.md)
- **Downstream**: none.
