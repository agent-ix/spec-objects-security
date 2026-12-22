---
id: CTRL-ANON
title: "AnonymizeStatistics"
type: control
object: control
safeguards: [anonymize]
relationships:
  - target: SINK-STATISTICS
    type: protects
---
# [CTRL-ANON] AnonymizeStatistics

## Effectiveness

`not_assessed`

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| control_id | UUID | 1..1 | identity |
| effectiveness | String | 1..1 | minLength: 1 |
| owner | String | 1..1 | minLength: 1 |
