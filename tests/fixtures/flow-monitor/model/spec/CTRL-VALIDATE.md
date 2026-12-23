---
id: CTRL-VALIDATE
title: "ValidateWardScreen"
type: control
object: control
safeguards: [validate-before-display]
relationships:
  - target: SINK-WARD-SCREEN
    type: protects
---
# [CTRL-VALIDATE] ValidateWardScreen

## Effectiveness

`not_assessed`

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| control_id | UUID | 1..1 | identity |
| effectiveness | String | 1..1 | minLength: 1 |
| owner | String | 1..1 | minLength: 1 |
