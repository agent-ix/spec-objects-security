---
id: CTRL-SAFETY
title: "SigningKeyWatchdog"
type: control
object: control
option_type: protective
relationships:
  - target: HAZ-001
    type: mitigates
  - target: FM-001
    type: mitigates
---
# [CTRL-SAFETY] SigningKeyWatchdog

## Effectiveness

`partially_effective`

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| control_id | UUID | 1..1 | identity |
| effectiveness | String | 1..1 | minLength: 1 |

## Invariants

### WatchdogIsAssessed

```filament
self.effectiveness <> 'not_assessed'
```
