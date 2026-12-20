---
id: THREAT-SINK
title: "PromptDisclosesRecords"
type: threat
object: threat
stride_category: information_disclosure
vector: "a crafted support request makes the assistant repeat another tenant's record"
relationships:
  - target: SINK-LLM-COVERED
    type: threatens
---
# [THREAT-SINK] PromptDisclosesRecords

A crafted support request leads the assistant to repeat a record from its
prompt to the wrong requester.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| threat_id | UUID | 1..1 | identity |
| stride_category | String | 1..1 | minLength: 1 |
