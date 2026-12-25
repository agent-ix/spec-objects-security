---
id: CTRL-REJECTED
title: "PseudonymizeLogRecords"
type: control
object: control
status: rejected
safeguards: [pseudonymize]
option_type: protective
relationships:
  - target: RISK-ACCEPTED
    type: mitigates
---
# [CTRL-REJECTED] PseudonymizeLogRecords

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
