---
id: PERM-READ-TURBINE
title: "Read turbine measurements"
type: permission
object: permission
tenant: example-site
verb: read
relationships:
  - {type: acts_on, target: ASSET-TURBINE-7}
---
# [PERM-READ-TURBINE] Read turbine measurements

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| permission_id | UUID | 1..1 | identity |
| verb | String | 1..1 | minLength: 1 |
