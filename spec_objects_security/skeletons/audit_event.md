---
id: AUDIT-001
title: "TokenReuseDetected"
type: audit_event
object: audit_event
records_access:
  actor_field: actor_reference
  item_field: grant_family_reference
  action_field: action
records_sink:
  sink_field: sink_reference
  categories_field: data_categories
  role_field: actor_role
  purpose_field: purpose
  provider_field: provider
  region_field: region
relationships:
  - type: records_access_to
    target: ASSET-001
  - type: records_sink_to
    target: SINK-001
---
<!-- audit_event authoring skeleton (spec-objects-security). Fill every section with
     substantive content. Contract (manifest body_extraction asserts):
     - Frontmatter MUST carry id, title, type: audit_event,
       object: audit_event.
     - Frontmatter MAY carry records_access, naming the "## Properties" rows
       that hold the actor, item and action of a records access (all three),
       and records_access_to links to the assets whose records are accessed.
     - Frontmatter MAY carry records_sink, naming the "## Properties" rows
       that hold the sink, the regulated data categories (a list row), the
       role, the purpose, the provider and the region of a sink write (all
       six), and records_sink_to links to data_sink artifacts.
     - "## Properties" (H2): the declared payload as typed rows. An audit
       event declaration carries NO identity field (occurrence identity
       belongs to the runtime record) and at least one `Timestamp`
       occurrence field; no row carries a default.
     - "## Event Schema" (H2, required) holds a fenced `json` block. It is a
       derived, human-facing view; the typed table is the authority. -->
# [AUDIT-001] TokenReuseDetected

TokenReuseDetected is emitted when an already-rotated refresh token is
presented. The whole grant family is revoked and the session terminated.
The event is written to a security log, and the record of that write names
the sink, the data categories and the context.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 |  |
| actor_reference | String | 1..1 | minLength: 1 |
| grant_family_reference | String | 1..1 | minLength: 1 |
| action | String | 1..1 | minLength: 1 |
| source_address | String | 0..1 | minLength: 1 |
| sink_reference | String | 1..1 | minLength: 1 |
| data_categories | String | 1..* | minLength: 1 |
| actor_role | String | 1..1 | minLength: 1 |
| purpose | String | 1..1 | minLength: 1 |
| provider | String | 1..1 | minLength: 1 |
| region | String | 1..1 | minLength: 1 |

## Event Schema

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://specs.agent-ix.dev/audit/token-reuse-detected.schema.json",
  "title": "TokenReuseDetected",
  "type": "object",
  "required": ["occurred_at", "actor_reference", "grant_family_reference", "action", "sink_reference", "data_categories", "actor_role", "purpose", "provider", "region"],
  "properties": {
    "occurred_at": { "type": "string", "format": "date-time" },
    "actor_reference": { "type": "string", "minLength": 1 },
    "grant_family_reference": { "type": "string", "minLength": 1 },
    "action": { "type": "string", "minLength": 1 },
    "source_address": { "type": "string", "minLength": 1 },
    "sink_reference": { "type": "string", "minLength": 1 },
    "data_categories": { "type": "array", "minItems": 1, "items": { "type": "string", "minLength": 1 } },
    "actor_role": { "type": "string", "minLength": 1 },
    "purpose": { "type": "string", "minLength": 1 },
    "provider": { "type": "string", "minLength": 1 },
    "region": { "type": "string", "minLength": 1 }
  }
}
```
