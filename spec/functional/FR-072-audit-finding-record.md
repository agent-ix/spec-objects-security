---
id: FR-072
title: "An audit finding records what was read and what is missing"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/US-001"
    type: implements
  - target: "ix://agent-ix/spec-objects-security/FR-004"
    type: depends_on
---
# FR-072: An audit finding records what was read and what is missing

## Description

An `audit_finding` SHALL record the evidence that its author read. It can also
record the audit question it answers, the verdict on that question and the
evidence that is missing. These are authored statements. The module SHALL check
that the record is complete; it SHALL NOT judge evidence or derive a verdict.

## Inputs

- A Markdown object with `type: audit_finding`, whose frontmatter carries
  `evidence_read` and, optionally, `question`, `verdict` and `missing`.
- What would close the finding stays in the `## Recommendation` section.

## Outputs

- The `AuditFinding` schema with the four keys, the `EvidenceRead` support schema
  and the `AuditVerdict` vocabulary, so a consumer of findings validates the same
  record.

## Behavior

- `evidence_read` SHALL be a list of at least one entry. Each entry SHALL have a
  non-blank `file` and MAY have a non-blank `place` within that file, with no
  other key.
- A finding without `evidence_read`, or with an empty list, SHALL fail
  validation. This holds for a finding with any verdict, including
  `cannot_judge`.
- `question` SHALL be a non-blank identifier of the audit question, as the
  question list states it.
- `verdict` SHALL be one of `conforms`, `conforms_in_part`, `minor`, `major` and
  `cannot_judge`.
- A finding SHALL carry `question` and `verdict` together, or neither.
- `missing` SHALL be a list of at least one non-blank statement when present.
  A finding whose `verdict` is other than `conforms` SHALL carry it.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-072-AC-1 | A finding with `question`, `verdict`, `evidence_read` and `missing` validates, and extraction holds the four authored values unchanged. | Test |
| FR-072-AC-2 | A finding without `evidence_read`, with an empty list, with an entry without a `file`, with a blank `file` or `place`, or with another key in an entry fails validation. | Test |
| FR-072-AC-3 | A finding with `question` and no `verdict`, with `verdict` and no `question`, with a blank `question` or with a verdict outside the vocabulary fails validation. | Test |
| FR-072-AC-4 | A finding with a verdict other than `conforms` and no `missing` fails validation, as does an empty `missing` list or a blank statement in it. A `conforms` finding without `missing` validates. | Test |

## Compatibility

An `audit_finding` authored for an earlier release has no `evidence_read` and
fails validation until its author states what was read. The other three keys
are optional for such a finding.

## Dependencies

- **Upstream**: [FR-004](./FR-004-role-schemas.md) defines the `AuditFinding` declaration record.
- **Downstream**: a package consumer that reads audit findings.
