---
id: CONN-STORE
title: "TokenApiToRecordStore"
type: connection
object: connection
relationships:
  - target: RC-002
    type: carries
  - target: SINK-DB
    type: delivers_to
---
# [CONN-STORE] TokenApiToRecordStore

## Connection

| Source | Source Multiplicity | Target | Target Multiplicity | Direction |
|---|---|---|---|---|
| port_api_out | 1..1 | port_store_in | 1..1 | source-to-target |
