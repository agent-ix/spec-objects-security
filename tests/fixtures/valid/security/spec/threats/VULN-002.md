---
id: VULN-002
title: "OversizeInputTruncation"
type: vulnerability
object: vulnerability
severity: medium
relationships:
  - target: SOUP-001
    type: affects
  - target: ANOM-001
    type: references
  - target: VULN-001
    type: references
---
# [VULN-002] OversizeInputTruncation

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| vulnerability_id | UUID | 1..1 | identity |
| severity | String | 1..1 | minLength: 1 |
