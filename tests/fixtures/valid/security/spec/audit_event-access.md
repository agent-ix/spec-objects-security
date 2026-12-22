---
id: AUDIT-ACCESS-001
title: "RecordsAccessed"
type: audit_event
object: audit_event
records_access:
  actor_field: actor_reference
  item_field: record_reference
  action_field: action
relationships:
  - type: records_access_to
    target: ix://example-org/security-kb/ASSET-001
---
# [AUDIT-ACCESS-001] RecordsAccessed

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 |  |
| actor_reference | String | 1..1 | minLength: 1 |
| record_reference | String | 1..1 | minLength: 1 |
| action | String | 1..1 | minLength: 1 |

## Event Schema

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://specs.agent-ix.dev/audit/records-accessed.schema.json",
  "title": "RecordsAccessed",
  "type": "object",
  "required": ["occurred_at", "actor_reference", "record_reference", "action"],
  "properties": {
    "occurred_at": { "type": "string", "format": "date-time" },
    "actor_reference": { "type": "string", "minLength": 1 },
    "record_reference": { "type": "string", "minLength": 1 },
    "action": { "type": "string", "minLength": 1 }
  }
}
```
