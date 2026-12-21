---
id: CLASS-TURBINE-AGGREGATE
title: "Fleet aggregate"
type: data_classification
object: data_classification
characteristics: [industrial:fleet_aggregate]
---
# [CLASS-TURBINE-AGGREGATE] Fleet aggregate

## Handling

Restrict access to the users responsible for this data.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| classification_id | UUID | 1..1 | identity |
| level | String | 1..1 | minLength: 1 |
