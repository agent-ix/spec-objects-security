---
id: VULN-LIFECYCLE
title: "ExpiredSessionAccepted"
type: vulnerability
object: vulnerability
severity: low
status: remediated
disposition: "Fixed in the release that rejects expired sessions."
disposition_by: "E. Person"
discovered_at: "2026-11-24"
disclosed_at: "2028-02-29"
fixed_at: "2028-02-29"
relationships:
  - target: ASSET-001
    type: affects
---
# [VULN-LIFECYCLE] ExpiredSessionAccepted

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| vulnerability_id | UUID | 1..1 | identity |
| severity | String | 1..1 | minLength: 1 |
