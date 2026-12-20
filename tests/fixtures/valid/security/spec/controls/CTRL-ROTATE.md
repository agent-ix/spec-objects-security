---
id: CTRL-ROTATE
title: "ShortLivedRefreshTokens"
type: control
object: control
option_type: design
relationships:
  - target: RISK-002
    type: mitigates
  - target: VULN-001
    type: mitigates
  - target: THREAT-001
    type: mitigates
---
# [CTRL-ROTATE] ShortLivedRefreshTokens

## Mappings

| Set | Clause |
|---|---|
| owasp/asvs@5.0.0 | V1.2.1 |

## Effectiveness

`effective`

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| control_id | UUID | 1..1 | identity |
| effectiveness | String | 1..1 | minLength: 1 |
| last_assessed_at | Timestamp | 1..1 |  |

## Invariants

### AssessedRotationHasADate

```filament
self.effectiveness <> 'not_assessed' implies present(self.last_assessed_at)
```
