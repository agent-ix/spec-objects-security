---
id: CTRL-001
title: "RefreshTokenRotation"
type: control
object: control
safeguards: [encrypt-in-transit]
relationships:
  - target: ROLE-001
    type: implements
---
# [CTRL-001] RefreshTokenRotation

## Mappings

| Set | Clause |
|---|---|
| example.invalid/std@1 | EX-1 |
| example.invalid/std@1 | EX-2 |

## Effectiveness

`not_assessed`

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| control_id | UUID | 1..1 | identity |
| effectiveness | String | 1..1 | minLength: 1 |
| owner | String | 1..1 | minLength: 1 |
| last_assessed_at | Timestamp | 1..1 |  |

## Invariants

The clauses this control enforces. Each clause owns one `filament` fence under its
own `### <clauseId>` heading; the fence text is carried verbatim and never
evaluated here.

### AssessedControlHasAnAssessmentDate

```filament
self.effectiveness <> 'not_assessed' implies present(self.last_assessed_at)
```

### ControlHasAnOwner

```filament
present(self.owner)
```
