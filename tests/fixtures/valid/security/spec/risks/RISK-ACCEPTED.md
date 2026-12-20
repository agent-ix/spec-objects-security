---
id: RISK-ACCEPTED
title: "PromptDisclosureAccepted"
type: risk
object: risk
likelihood: unlikely
impact: moderate
decision: accepted
decided_by: "C. Person"
relationships:
  - target: THREAT-SINK
    type: arises_from
---
# [RISK-ACCEPTED] PromptDisclosureAccepted

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| risk_id | UUID | 1..1 | identity |
| likelihood | String | 1..1 | minLength: 1 |
| impact | String | 1..1 | minLength: 1 |
