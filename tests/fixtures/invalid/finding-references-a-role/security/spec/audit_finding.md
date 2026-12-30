---
id: FIND-001
title: "MissingTokenRotation"
type: audit_finding
object: audit_finding
question: Q-IDP-001
verdict: major
evidence_read:
  - file: config/idp/tenant-default.yaml
    place: refresh_token
  - file: docs/runbooks/release-gate.md
missing:
  - No record that refresh-token rotation is on for any tenant integration.
relationships:
  - target: ROLE-001
    type: references
---
# [FIND-001] MissingTokenRotation

## Recommendation

Enable refresh-token rotation with reuse detection on every tenant IdP
integration, and fail the release gate while any integration is without it.
Re-audit thirty days after the change lands.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| finding_id | UUID | 1..1 | identity |
| status | String | 1..1 | minLength: 1 |
| observed_at | Timestamp | 1..1 |  |
| traced_risk | TenantDataExfiltration | 0..1 |  |
