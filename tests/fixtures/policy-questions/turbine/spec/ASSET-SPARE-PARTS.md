---
id: ASSET-SPARE-PARTS
title: "Spare parts register"
type: asset
object: asset
tenant: example-site
relationships:
  - {type: references, target: CLASS-PARTS-LIST}
---
# [ASSET-SPARE-PARTS] Spare parts register

## Description

The list of spare parts held for the turbine. It commands no equipment.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| asset_id | UUID | 1..1 | identity |
| name | String | 1..1 | minLength: 1 |
