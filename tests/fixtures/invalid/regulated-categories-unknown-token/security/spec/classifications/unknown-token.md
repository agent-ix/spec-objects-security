---
id: RC-013
title: "UnknownToken"
type: data_classification
object: data_classification
regulated_categories: [unknown]
---
# [RC-013] UnknownToken

## Handling

- Encrypted at rest and in transit.
- Never written to application logs.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| classification_id | UUID | 1..1 | identity |
| level | String | 1..1 | minLength: 1 |
