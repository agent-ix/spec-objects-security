---
id: ROLE-SUPPLIER-TECHNICIAN
title: "Supplier technician"
type: role
object: role
relationships:
  - {type: grants, target: PERM-READ-TURBINE}
---
# [ROLE-SUPPLIER-TECHNICIAN] Supplier technician

## Permissions

- Reads the measurements of the turbine.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| role_id | UUID | 1..1 | identity |
| name | String | 1..1 | minLength: 1 |
