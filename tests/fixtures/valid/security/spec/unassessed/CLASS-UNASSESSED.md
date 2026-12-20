---
id: CLASS-UNASSESSED
title: "UnratedExportData"
type: data_classification
object: data_classification
level: unknown
---
# [CLASS-UNASSESSED] UnratedExportData

## Handling

- Treated as restricted until a person rates it.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| classification_id | UUID | 1..1 | identity |
| level | String | 1..1 | minLength: 1 |
