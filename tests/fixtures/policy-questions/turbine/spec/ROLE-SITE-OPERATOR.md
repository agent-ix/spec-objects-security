---
id: ROLE-SITE-OPERATOR
title: "Site operator"
type: role
object: role
relationships:
  - {type: grants, target: PERM-CHANGE-TURBINE-SETTINGS}
  - {type: grants, target: PERM-READ-TURBINE}
---
# [ROLE-SITE-OPERATOR] Site operator

## Permissions

- Changes the settings of the turbine and reads its measurements.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| role_id | UUID | 1..1 | identity |
| name | String | 1..1 | minLength: 1 |
