---
id: CONN-PERSONAL
title: "BrowserSendsPersonalRecords"
type: connection
object: connection
relationships:
  - target: RC-PERSONAL
    type: carries
  - target: BOUND-001
    type: crosses
---
# [CONN-PERSONAL] BrowserSendsPersonalRecords

## Connection

| Source | Source Multiplicity | Target | Target Multiplicity | Direction |
|---|---|---|---|---|
| port_browser_out | 1..1 | port_api_in | 1..1 | source-to-target |
