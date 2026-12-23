---
id: CTRL-PSEUDO-LOG
title: "PseudonymizeAuditLog"
type: control
object: control
safeguards: [pseudonymize]
relationships:
  - target: SINK-AUDIT-LOG
    type: protects
---
# [CTRL-PSEUDO-LOG] PseudonymizeAuditLog

## Effectiveness

`not_assessed`

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| control_id | UUID | 1..1 | identity |
| effectiveness | String | 1..1 | minLength: 1 |
| owner | String | 1..1 | minLength: 1 |
