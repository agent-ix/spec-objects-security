---
id: FR-060
title: "An audit event may bind properties that record a sink write"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-057"
    type: depends_on
  - target: "ix://agent-ix/spec-objects-architecture/FR-015"
    type: depends_on
---
# FR-060: An audit event may bind properties that record a sink write

## Description

The module SHALL let an `audit_event` declaration state which of its
Properties rows record a sink write, the regulated categories, and the
role, purpose, provider and region context. The declaration SHALL use an
optional `records_sink` frontmatter object and zero or more
`records_sink_to` links to `data_sink` artifacts. It extends the existing
M1 `records_access` binding in [FR-057](./FR-057-audit-event-records-access.md).

The `records_sink` object SHALL contain `sink_field`, `categories_field`,
`role_field`, `purpose_field`, `provider_field` and `region_field`. Each value
names a row in the event declaration's `## Properties` table. The relation
list does not declare a field-to-link association: the module does not assert
that a particular `sink_field` value identifies a particular
`records_sink_to` target.

This requirement specifies the event declaration binding only. It does not
define a runtime observation record type or claim that the current PLAT-1541
flow-analysis output can generate a monitor from these fields.

## Inputs

- An `audit_event` declaration with a typed `## Properties` table.
- An optional `records_sink` object naming six Properties rows.
- An optional `records_sink_to` list of `data_sink` artifact references from
  spec-objects-architecture [FR-015](ix://agent-ix/spec-objects-architecture/FR-015).

## Outputs

- Extracted sink-binding field names and authored `data_sink` relations,
  without an inferred association between a field value and a link target.

## Behavior

- When `records_sink` is present, it SHALL contain all six keys
  `sink_field`, `categories_field`, `role_field`, `purpose_field`,
  `provider_field` and `region_field`.
- Each key's value SHALL name an existing row in the declaration's
  `## Properties` table. A missing key or unknown row SHALL fail validation
  with a diagnostic naming the binding key.
- `categories_field` SHALL name a list-valued Properties row, because one sink
  write may carry multiple regulated categories.
- `records_sink_to` SHALL admit only `data_sink` targets. It SHALL admit zero,
  one or multiple targets, and SHALL NOT associate a particular relation with
  a particular property row or field value.
- An absent `records_sink` SHALL remain absent after extraction.
- A reader SHALL NOT infer a sink binding from other properties or from a
  relation alone.
- The new optional sink binding SHALL preserve the prior validation result of
  every existing audit-event fixture, including the M1 `records_access`
  fixtures. Existing event identity restrictions remain in force.
- The module's existing `AuditEvent` model is the type to extend during
  implementation. This spec PR adds no TypeSpec, schema JSON or runtime
  observation type; implementation must use the standard TypeSpec and
  generated-schema workflow.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-060-AC-1 | An audit event whose six `records_sink` keys name existing Properties rows and whose `records_sink_to` list is empty or names one or more `data_sink` artifacts validates and extracts the six authored key values and relation targets. | Test |
| FR-060-AC-2 | For each of the six binding keys, omitting the key or naming no Properties row is refused with a diagnostic naming that key. | Test |
| FR-060-AC-3 | A `categories_field` naming a scalar Properties row is refused; a field naming a list-valued row is admitted. | Test |
| FR-060-AC-4 | A `records_sink_to` relation to a `role` is refused, and a relation to a `data_sink` is admitted without a field-to-link association. | Test |
| FR-060-AC-5 | Existing positive and negative audit-event fixtures retain their results, including fixtures exercising M1 `records_access`; an absent sink binding is not inferred. | Test |
| FR-060-AC-6 | An unknown key such as `device_field` in `records_sink` is refused by the closed binding schema. | Test |

## Dependencies

- **Upstream:** [FR-057](./FR-057-audit-event-records-access.md) owns the M1
  audit-event binding pattern; architecture
  [FR-015](ix://agent-ix/spec-objects-architecture/FR-015) owns `data_sink`.
- **Downstream:** [FR-059](./FR-059-display-and-sink-rules-as-runtime-monitors.md)
  says when a rule about sinks can be checked at run time. The observation itself
  is that of [FR-063](./FR-063-numbered-sink-event.md).
  PLAT-1562 implements this requirement after the spec contract is accepted.
