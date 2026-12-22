---
id: PERM-CHANGE-TURBINE-SETTINGS
title: "Change turbine settings"
type: permission
object: permission
tenant: example-site
verb: change_settings
relationships:
  - {type: acts_on, target: ASSET-TURBINE-7}
---
# [PERM-CHANGE-TURBINE-SETTINGS] Change turbine settings

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| permission_id | UUID | 1..1 | identity |
| verb | String | 1..1 | minLength: 1 |
