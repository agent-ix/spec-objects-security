---
id: ASSET-TURBINE-7
title: "Turbine 7"
type: asset
object: asset
tenant: example-site
relationships:
  - {type: references, target: CLASS-TURBINE-CONTROL}
---
# [ASSET-TURBINE-7] Turbine 7

## Description

A wind turbine and the controller that starts, stops and pitches it. A wrong
setting can damage the machine or hurt a person who works on it.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| asset_id | UUID | 1..1 | identity |
| name | String | 1..1 | minLength: 1 |
