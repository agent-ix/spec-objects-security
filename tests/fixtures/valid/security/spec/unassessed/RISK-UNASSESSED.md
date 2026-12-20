---
id: RISK-UNASSESSED
title: "UnscoredExportRisk"
type: risk
object: risk
likelihood: unknown
impact: unknown
decision: undecided
relationships:
  - target: THREAT-UNASSESSED
    type: arises_from
---
# [RISK-UNASSESSED] UnscoredExportRisk

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| risk_id | UUID | 1..1 | identity |
| likelihood | String | 1..1 | minLength: 1 |
| impact | String | 1..1 | minLength: 1 |
