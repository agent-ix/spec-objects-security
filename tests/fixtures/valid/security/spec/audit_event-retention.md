---
id: AUDIT-RETENTION-001
title: "TokenReuseDetectedRetention"
type: audit_event
object: audit_event
retention: "Retain event occurrences for 90 days after collection."
---
# [AUDIT-RETENTION-001] TokenReuseDetectedRetention

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 |  |
| actor_reference | String | 1..1 | minLength: 1 |

## Event Schema

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://specs.agent-ix.dev/audit/token-reuse-detected-retention.schema.json",
  "title": "TokenReuseDetectedRetention",
  "type": "object",
  "required": ["occurred_at", "actor_reference"],
  "properties": {
    "occurred_at": { "type": "string", "format": "date-time" },
    "actor_reference": { "type": "string", "minLength": 1 }
  }
}
```
