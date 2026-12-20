---
id: CONN-PARTNER
title: "PartnerSendsHealthRecords"
type: connection
object: connection
relationships:
  - target: RC-003
    type: carries
  - target: BOUND-UNASSESSED
    type: crosses
---
# [CONN-PARTNER] PartnerSendsHealthRecords

## Connection

| Source | Source Multiplicity | Target | Target Multiplicity | Direction |
|---|---|---|---|---|
| port_browser_out | 1..1 | port_api_in | 1..1 | source-to-target |
