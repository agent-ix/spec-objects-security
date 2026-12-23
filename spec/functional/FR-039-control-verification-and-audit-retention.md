---
id: FR-039
title: "Record control verification references, repeat intervals and audit-event retention"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-004"
    type: depends_on
---
# FR-039: Record control verification references, repeat intervals and audit-event retention

## Description

The security module SHALL preserve authored references to evidence that verifies
a control, the authored interval at which that verification is repeated, and
authored retention statements for audit-event occurrences, without resolving
evidence targets or inferring any of these facts.

Some controls are only as good as their last test. French rules for wind farms,
for example, require a test of the stop from overspeed at intervals of at most
one year ([order of 26 August 2011, article 17](https://aida.ineris.fr/reglementation/arrete-260811-relatif-installations-production-delectricite-utilisant-lenergie)).
A passing result from three years ago does not show that such a control works
today. The interval lets a reader of the evidence tell the two apart.

## Inputs

- `control` frontmatter with an optional `verification_evidence_refs` list and
  an optional `verification_interval_days` number.
- `audit_event` frontmatter with an optional `retention` statement.

## Outputs

- Optional `verification_evidence_refs`, `verification_interval_days` and
  `retention` keys in the extracted `Control` and `AuditEvent` records.
- `ControlFrontmatter.json` and `AuditEventFrontmatter.json` schemas for the
  authored frontmatter fields.

## Behavior

- A `control` document MAY author `verification_evidence_refs` as a non-empty,
  duplicate-free array of `SemanticId` values. Each value names an evidence
  record that the author says verifies the control. The security module SHALL
  validate the reference shape. The security module SHALL NOT resolve the
  target, prescribe its record type, judge its contents, or infer verification
  from effectiveness.
- When a `control` document has no `verification_evidence_refs` key, the
  extracted `Control` record SHALL have no such key.
- The security module SHALL NOT add a default or derive control verification
  references from another field.
- A `control` document MAY author `verification_interval_days` as a whole number
  of days, 1 or more: the longest time that may pass before the verification of
  the control is repeated.
- When a `control` document has no `verification_interval_days` key, the
  extracted `Control` record SHALL have no such key. An absent key means that
  the author stated no interval. It does not mean that evidence never ages.
- The security module SHALL NOT compare the interval with a date or judge
  whether a verification is due. The reader of the evidence does that.
- An `audit_event` document MAY author `retention` as nonblank text describing
  how long or under what condition occurrences of that event are retained.
- The security module SHALL preserve the authored `retention` text as a policy
  statement for event occurrences.
- The `AuditEvent` record SHALL NOT treat the `retention` value as an event
  payload field.
- When an `audit_event` document has no `retention` key, the extracted
  `AuditEvent` record SHALL have no such key.
- The security module SHALL NOT add a default or derive audit-event retention
  from the event schema or payload properties.
- The `control` and `audit_event` manifest entries SHALL extract the three
  frontmatter fields verbatim when present.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-039-AC-1 | `Control.json` and `ControlFrontmatter.json` admit an optional, non-empty, duplicate-free `verification_evidence_refs` array of `SemanticId` values; an absent key and a valid array pass, while an empty array, duplicate entries, or a non-`SemanticId` entry fails. | Test |
| FR-039-AC-2 | The `control` manifest entry extracts `verification_evidence_refs` verbatim into the `Control` record when authored, and leaves the record key absent when the frontmatter key is absent. | Test |
| FR-039-AC-3 | `AuditEvent.json` and `AuditEventFrontmatter.json` admit an optional nonblank `retention` string; an absent key and a string containing a nonwhitespace character pass, while an empty or whitespace-only string fails. | Test |
| FR-039-AC-4 | The `audit_event` manifest entry extracts `retention` verbatim into the `AuditEvent` record when authored, and leaves the record key absent when the frontmatter key is absent. | Test |
| FR-039-AC-5 | The module does not resolve or judge evidence targets, infer control verification from another field, or derive retention from event payload fields. | Inspection |
| FR-039-AC-6 | `Control.json` and `ControlFrontmatter.json` admit an optional integer `verification_interval_days` of at least 1, do not require it and carry no default. A control that authors 0, a fraction or a text such as `one year` fails validation. | Test |
| FR-039-AC-7 | The `control` manifest entry extracts `verification_interval_days` as the authored number into the `Control` record, and leaves the record key absent when the frontmatter key is absent. | Test |

## Dependencies

- **Upstream**: [FR-004](./FR-004-role-schemas.md) object declaration schemas and semantic-core `SemanticId`.
- **Downstream**: `agent-ix/quoin` FR-249 projects these authored fields and reports an absent verification reference or retention statement as a dossier gap. A reader that judges the age of evidence can compare `verification_interval_days` with the time of the newest run.
