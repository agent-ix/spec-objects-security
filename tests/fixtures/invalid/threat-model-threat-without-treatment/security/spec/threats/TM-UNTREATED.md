---
id: TM-UNTREATED
title: "UntreatedThreatModel"
type: threat_model
object: threat_model
method: stride_per_element
reviewed_by: "D. Person"
relationships:
  - target: part_api
    type: scopes
  - target: THREAT-UNASSESSED
    type: considers
---
# [TM-UNTREATED] UntreatedThreatModel

## Scope

A synthetic scope for one threat-model rule case.

## Assumptions

The rest of the corpus is unchanged.

## Out of scope

Everything the case does not add.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| threat_model_id | UUID | 1..1 | identity |
