---
id: FR-057
title: "An audit event binds a records access to its actor and item"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-039"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-security/FR-004"
    type: "depends_on"
---
# FR-057: An audit event binds a records access to its actor and item

## Description

The module SHALL let an `audit_event` declare an optional `records_access`
frontmatter object naming the Properties rows that carry the actor, item and
action. The module SHALL let an `audit_event` declare `records_access_to` as
zero or more links to `asset` artifacts. The object does not assert a
field-to-link mapping: the declaration language has no such association.
Existing event identity rules continue to apply to every Properties row.

## Inputs

- An `audit_event` declaration with its existing Properties rows.
- An optional `records_access` frontmatter object with `actor_field`,
  `item_field` and `action_field` strings naming Properties rows.
- An optional `records_access_to` list of `asset` artifact references.

## Outputs

- Extracted audit-event fields and relation preserving the authored binding.

## Behavior

- When `records_access` is present, it SHALL hold all three keys, because the
  [FR-055](./FR-055-offline-access-logging-monitor.md) log needs each field.
- Each value in `records_access` SHALL name an existing Properties row.
- When a key or its named row is missing, validation SHALL fail with a non-zero
  exit status and name the key in its diagnostic.
- `records_access_to` SHALL admit only `asset` targets.
- A `records_access_to` link SHALL NOT identify a particular Properties row or
  require a one-to-one relation with `item_field`.
- The `actor_field` SHALL remain subject to FR-004's audit-event identity seal;
  it SHALL NOT make an identity-marked field valid.
- A reader SHALL preserve authored bindings and asset links without inferring
  either from other event properties.
- When `records_access` is absent, a reader SHALL NOT infer an access binding.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-057-AC-1 | An audit event with `records_access` naming existing actor, item and action Properties rows and zero, one or multiple `records_access_to` asset links validates and extracts each authored value without a field-to-link association. | Test |
| FR-057-AC-2 | An absent `records_access` block and the existing positive and negative audit-event fixtures retain their previous validation results; no access binding is inferred. | Test |
| FR-057-AC-3 | For each of `actor_field`, `item_field` and `action_field`, validation exits non-zero and names the key when the key is absent from `records_access` or names no Properties row; a binding whose `actor_field` names an identity-marked row is refused by the existing IdentityField seal, and a `records_access_to` link to a `role` is refused. | Test |

## Dependencies

- **Upstream**: [FR-039](./FR-039-control-verification-and-audit-retention.md)
- **Upstream**: [FR-004](./FR-004-role-schemas.md)
- **Downstream**: [FR-055](./FR-055-offline-access-logging-monitor.md)
