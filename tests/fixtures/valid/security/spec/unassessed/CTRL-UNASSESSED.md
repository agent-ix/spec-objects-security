---
id: CTRL-UNASSESSED
title: "ExportRateLimit"
type: control
object: control
relationships:
  - target: RISK-UNASSESSED
    type: mitigates
---
# [CTRL-UNASSESSED] ExportRateLimit

## Effectiveness

`not_assessed`

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| control_id | UUID | 1..1 | identity |
| effectiveness | String | 1..1 | minLength: 1 |

## Invariants

### ExportLimitIsDeclared

```filament
present(self.control_id)
```
