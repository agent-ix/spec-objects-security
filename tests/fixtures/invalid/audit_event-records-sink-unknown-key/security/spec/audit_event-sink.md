---
id: AUDIT-SINK-001
title: "RecordsSent"
type: audit_event
object: audit_event
records_sink:
  sink_field: sink_reference
  categories_field: data_categories
  role_field: actor_role
  purpose_field: purpose
  provider_field: provider
  region_field: region
  device_field: sink_reference
relationships:
  - type: records_sink_to
    target: ix://example-org/security-kb/SINK-LOG
  - type: records_sink_to
    target: ix://example-org/security-kb/SINK-LLM-COVERED
---
# [AUDIT-SINK-001] RecordsSent

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 |  |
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
  "$id": "https://specs.agent-ix.dev/audit/records-sent.schema.json",
  "title": "RecordsSent",
  "type": "object",
  "required": ["occurred_at", "sink_reference", "data_categories", "actor_role", "purpose", "provider", "region"],
  "properties": {
    "occurred_at": { "type": "string", "format": "date-time" },
    "sink_reference": { "type": "string", "minLength": 1 },
    "data_categories": { "type": "array", "minItems": 1, "items": { "type": "string", "minLength": 1 } },
    "actor_role": { "type": "string", "minLength": 1 },
    "purpose": { "type": "string", "minLength": 1 },
    "provider": { "type": "string", "minLength": 1 },
    "region": { "type": "string", "minLength": 1 }
  }
}
```
