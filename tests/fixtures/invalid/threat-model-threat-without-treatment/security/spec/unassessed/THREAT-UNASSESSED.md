---
id: THREAT-UNASSESSED
title: "UnclassifiedReport"
type: threat
object: threat
stride_category: unknown
vector: "a reported abuse of the export endpoint not yet classified"
---
# [THREAT-UNASSESSED] UnclassifiedReport

A threat reported but not yet classified.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| threat_id | UUID | 1..1 | identity |
| stride_category | String | 1..1 | minLength: 1 |
