---
id: CONN-UNTHREATENED
title: "BrowserSendsFinanceRecords"
type: connection
object: connection
relationships:
  - target: RC-002
    type: carries
  - target: BOUND-001
    type: crosses
---
# [CONN-UNTHREATENED] BrowserSendsFinanceRecords

## Connection

| Source | Source Multiplicity | Target | Target Multiplicity | Direction |
|---|---|---|---|---|
| port_browser_out | 1..1 | port_api_in | 1..1 | source-to-target |
