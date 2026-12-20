---
id: CONN-HEALTH
title: "BrowserSendsHealthRecords"
type: connection
object: connection
relationships:
  - target: RC-003
    type: carries
  - target: BOUND-001
    type: crosses
---
# [CONN-HEALTH] BrowserSendsHealthRecords

## Connection

| Source | Source Multiplicity | Target | Target Multiplicity | Direction |
|---|---|---|---|---|
| port_browser_out | 1..1 | port_api_in | 1..1 | source-to-target |
