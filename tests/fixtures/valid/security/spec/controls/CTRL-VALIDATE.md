---
id: CTRL-VALIDATE
title: "ValidateSummaryBeforeDisplay"
type: control
object: control
safeguards: [validate-before-display]
option_type: protective
relationships:
  - target: SINK-UI
    type: protects
---
# [CTRL-VALIDATE] ValidateSummaryBeforeDisplay

## Effectiveness

`not_assessed`

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| control_id | UUID | 1..1 | identity |
| effectiveness | String | 1..1 | minLength: 1 |
| owner | String | 1..1 | minLength: 1 |

## Invariants

### ValidateSummaryBeforeDisplayHasAnOwner

```filament
present(self.owner)
```
