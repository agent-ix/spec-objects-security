---
id: CLASS-DIAGNOSIS
title: "Diagnosis"
type: data_classification
object: data_classification
regulated_categories: [health, personal]
characteristics: [clinical.emr:diagnosis, hospital:reportable]
---
# [CLASS-DIAGNOSIS] Diagnosis

## Handling

Restrict access to the users responsible for this data.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| classification_id | UUID | 1..1 | identity |
| level | String | 1..1 | minLength: 1 |
