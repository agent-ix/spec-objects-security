---
id: FR-054
title: "An audit event binds a records access to its actor and item"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-039"
    type: "depends_on"
---
# FR-054: An audit event binds a records access to its actor and item

## Description

When an `audit_event` records access to a record, the event SHALL identify the
actor, item and action fields that establish that access. The event SHALL link
the accessed item through `records_access_to` to an `asset`. An absent access
binding means that the event makes no claim about record access.

## Inputs

- An `audit_event` declaration with its existing Properties rows.
- An optional `records_access` binding naming the actor, item and action
  Properties fields.
- An optional `records_access_to` relation from the event to an `asset`.

## Outputs

- Extracted audit-event fields and relation preserving the authored binding.

## Behavior

- An `audit_event` MAY declare `records_access` with `actor_field`, `item_field`
  and `action_field` values naming distinct Properties rows on that event.
- When `records_access` is declared, the `audit_event` SHALL link the named
  item through `records_access_to` to an `asset`.
- A `records_access_to` relation SHALL target an `asset` and SHALL identify the
  same field named by `records_access.item_field`.
- A reader SHALL preserve the authored actor, item and action field names and
  relation target without inferring identity from other event properties.
- When `records_access` is absent, a reader SHALL NOT infer an access event
  from other fields or relations.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-054-AC-1 | An audit event with a valid `records_access` binding naming existing actor, item and action Properties rows and a matching `records_access_to` asset relation validates and extracts those authored names and target. | Test |
| FR-054-AC-2 | An absent `records_access` binding remains valid and produces no inferred access binding or target. | Test |
| FR-054-AC-3 | A missing or unknown named field, repeated field name, missing target relation, non-asset target, or relation to a different item field is rejected. | Test |

## Dependencies

- **Upstream**: [FR-039](./FR-039-control-verification-and-audit-retention.md)
- **Downstream**: [FR-055](./FR-055-offline-access-logging-monitor.md)
