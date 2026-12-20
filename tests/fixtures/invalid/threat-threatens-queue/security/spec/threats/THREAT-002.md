---
id: THREAT-002
title: "SessionHijackAcrossEdge"
type: threat
object: threat
stride_category: information_disclosure
vector: "session token read from an intercepted request crossing the network edge"
relationships:
  - target: CONN-001
    type: threatens
  - target: queue_001
    type: threatens
  - target: VULN-001
    type: exploits
---
# [THREAT-002] SessionHijackAcrossEdge

An attacker on the network path between the browser and the token API reads a
session token from a request and reuses it.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| threat_id | UUID | 1..1 | identity |
| stride_category | String | 1..1 | minLength: 1 |
| vector | String | 1..1 | minLength: 1 |
