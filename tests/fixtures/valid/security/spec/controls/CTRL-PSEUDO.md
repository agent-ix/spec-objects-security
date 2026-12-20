---
id: CTRL-PSEUDO
title: "PseudonymizeLogRecords"
type: control
object: control
safeguards: [pseudonymize]
option_type: protective
relationships:
  - target: SINK-LOG
    type: protects
---
# [CTRL-PSEUDO] PseudonymizeLogRecords

## Effectiveness

`not_assessed`

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| control_id | UUID | 1..1 | identity |
| effectiveness | String | 1..1 | minLength: 1 |
| owner | String | 1..1 | minLength: 1 |

## Invariants

### PseudonymizeLogRecordsHasAnOwner

```filament
present(self.owner)
```
