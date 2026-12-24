---
id: FIND-UNASSESSED
title: "UntriagedFinding"
type: audit_finding
object: audit_finding
status: unknown
evidence_read:
  - file: reports/export-endpoint.md
relationships:
  - target: RISK-UNASSESSED
    type: traces_to
---
# [FIND-UNASSESSED] UntriagedFinding

## Recommendation

Triage the export endpoint report and score the risk it raises.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| finding_id | UUID | 1..1 | identity |
| status | String | 1..1 | minLength: 1 |
