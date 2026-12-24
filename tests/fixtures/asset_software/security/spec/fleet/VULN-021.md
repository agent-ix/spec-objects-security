---
id: VULN-021
title: "ExampleFirmwareFlaw"
type: vulnerability
object: vulnerability
severity: high
status: open
relationships:
  - target: ix://example-org/security-kb/SOUP-021
    type: affects
---
# [VULN-021] ExampleFirmwareFlaw

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| vulnerability_id | UUID | 1..1 | identity |
| severity | String | 1..1 | minLength: 1 |
