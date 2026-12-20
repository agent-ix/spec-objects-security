---
id: CONN-REPLICA
title: "ApiToReplicaStore"
type: connection
object: connection
relationships:
  - target: RC-PERSONAL
    type: carries
  - target: SINK-PATH
    type: delivers_to
---
# [CONN-REPLICA] ApiToReplicaStore

## Connection

| Source | Source Multiplicity | Target | Target Multiplicity | Direction |
|---|---|---|---|---|
| port_api_out | 1..1 | port_store_in | 1..1 | source-to-target |
