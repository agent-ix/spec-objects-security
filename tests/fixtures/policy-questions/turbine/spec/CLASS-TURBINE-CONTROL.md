---
id: CLASS-TURBINE-CONTROL
title: "Turbine control"
type: data_classification
object: data_classification
regulated_categories: [physical_operation]
---
# [CLASS-TURBINE-CONTROL] Turbine control

## Handling

Only the site operator changes settings. A supplier reads measurements.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| classification_id | UUID | 1..1 | identity |
| level | String | 1..1 | minLength: 1 |
