---
id: FR-036
title: "The module ships the NIST SSDF 1.1 submission profile"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-035"
    type: "extends"
  - target: "ix://agent-ix/quoin/FR-244"
    type: "references"
---
# FR-036: The module ships the NIST SSDF 1.1 submission profile

## Description

The module SHALL ship `submissions/nist-ssdf-1.1.yaml`, a quoin `submission-profile-v1` document (quoin FR-244) that lays
out the SSDF 1.1 tasks ([FR-035](./FR-035-nist-ssdf-clause-set.md)) over the dossier documents quoin generates. Tasks a
product's records can show (software security requirements, threat modelling, tracked design decisions, design review,
third-party components, code review and testing, release integrity and provenance, vulnerability handling) sit in
sections with the documents that show them. Tasks about the organisation and its development environment (roles and
training, the toolchain, environment and code-repository protection, coding and build standards, secure defaults and
root cause analysis) are items the client supplies.

## Behavior

- The profile SHALL name every clause of `nist/ssdf@1.1` in exactly one section, and no clause the set does not declare.
- Each section SHALL name only document kinds quoin registers, or client-provided items in this module's own words.
- The profile SHALL NOT state that any task is carried out or that a section is satisfied.
- The profile names `security-controls` and `approval-trail`, so it needs quoin with FR-249 and FR-250.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-036-AC-1 | Every clause id of `nist/ssdf@1.1` is named by exactly one section, and every named id is declared by the set. | Test |
| FR-036-AC-2 | Every `documents` entry is a document kind quoin registers. | Test |
| FR-036-AC-3 | `package.json` `files` and the npm staging payload list `submissions`. | Test |

## Dependencies

- **Upstream**: [FR-035](./FR-035-nist-ssdf-clause-set.md); quoin FR-244 (format), FR-249 (`security-controls`), FR-250
  (`approval-trail`).
- **Downstream**: quoin FR-245 and FR-246 read the profile; PLAT-2392.
