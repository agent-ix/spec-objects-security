---
id: RC-PERSONAL
title: "PersonalOnly"
type: data_classification
object: data_classification
regulated_categories: [personal]
---
# [RC-PERSONAL] PersonalOnly

## Handling

- Encrypted at rest and in transit.
- Access logged per request.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| classification_id | UUID | 1..1 | identity |
| level | String | 1..1 | minLength: 1 |
