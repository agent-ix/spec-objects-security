---
id: PERM-READ-SPARE-PARTS
title: "Read spare parts"
type: permission
object: permission
tenant: example-site
verb: read
relationships:
  - {type: acts_on, target: ASSET-SPARE-PARTS}
---
# [PERM-READ-SPARE-PARTS] Read spare parts

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| permission_id | UUID | 1..1 | identity |
| verb | String | 1..1 | minLength: 1 |
