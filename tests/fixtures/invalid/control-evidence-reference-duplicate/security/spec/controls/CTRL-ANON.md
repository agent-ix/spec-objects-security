---
id: CTRL-ANON
title: "AnonymizeTriageRecords"
type: control
object: control
safeguards: [anonymize]
option_type: protective
verification_evidence_refs:
  - ix://example-org/security-kb/evidence/EV-CTRL-ANON
  - ix://example-org/security-kb/evidence/EV-CTRL-ANON
relationships:
  - target: SINK-TOOL-ANON
    type: protects
---
# [CTRL-ANON] AnonymizeTriageRecords

## Effectiveness

`not_assessed`

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| control_id | UUID | 1..1 | identity |
| effectiveness | String | 1..1 | minLength: 1 |
| owner | String | 1..1 | minLength: 1 |

## Invariants

### AnonymizeTriageRecordsHasAnOwner

```filament
present(self.owner)
```
