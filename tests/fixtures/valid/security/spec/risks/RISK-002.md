---
id: RISK-002
title: "RefreshTokenTheft"
type: risk
object: risk
likelihood: likely
impact: severe
decision: not_accepted
decided_by: "C. Person"
relationships:
  - target: THREAT-001
    type: arises_from
  - target: VULN-001
    type: arises_from
  - target: ASSET-001
    type: references
---
# [RISK-002] RefreshTokenTheft

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| risk_id | UUID | 1..1 | identity |
| likelihood | String | 1..1 | minLength: 1 |
| impact | String | 1..1 | minLength: 1 |
