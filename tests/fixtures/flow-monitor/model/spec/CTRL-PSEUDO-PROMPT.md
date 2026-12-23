---
id: CTRL-PSEUDO-PROMPT
title: "PseudonymizeResearchPrompts"
type: control
object: control
safeguards: [pseudonymize]
relationships:
  - target: SINK-PSEUDO
    type: protects
---
# [CTRL-PSEUDO-PROMPT] PseudonymizeResearchPrompts

## Effectiveness

`not_assessed`

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| control_id | UUID | 1..1 | identity |
| effectiveness | String | 1..1 | minLength: 1 |
| owner | String | 1..1 | minLength: 1 |
