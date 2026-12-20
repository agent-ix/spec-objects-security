---
id: CONN-001
title: "BrowserToTokenApi"
type: connection
object: connection
relationships:
  - target: CLASS-001
    type: carries
  - target: BOUND-001
    type: crosses
---
# [CONN-001] BrowserToTokenApi

## Connection

| Source | Source Multiplicity | Target | Target Multiplicity | Direction |
|---|---|---|---|---|
| port_browser_out | 1..1 | port_api_in | 1..1 | source-to-target |
