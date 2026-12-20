---
id: BOUND-UNASSESSED
title: "PartnerLink"
type: trust_boundary
object: trust_boundary
trust_level: unknown
---
# [BOUND-UNASSESSED] PartnerLink

## Boundary

```mermaid
flowchart LR
  partner[Partner network] --> api[Token endpoint]
```

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| boundary_id | UUID | 1..1 | identity |
| trust_level | String | 1..1 | minLength: 1 |

## Invariants

### PartnerLinkIsDeclared

```filament
present(self.boundary_id)
```
