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
status: assume_ok
---
<!-- audit_finding authoring skeleton (spec-objects-security). Fill every section with
     substantive content. Contract (manifest body_extraction asserts):
     - Frontmatter MUST carry id, title, type: audit_finding,
       object: audit_finding, and evidence_read: each file that was read, and
       optionally the place in it. A finding without it is refused.
     - Frontmatter may carry question and verdict, only together. A verdict
       other than conforms also needs missing: what was not found.
     - "## Recommendation" (H2, required): what would close the finding.
     - "## Properties" (H2): the typed declaration. AuditFinding.json
       requires a `status` row, so an untriaged finding is refused. -->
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
