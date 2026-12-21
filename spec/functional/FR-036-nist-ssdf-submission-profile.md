---
id: FR-036
title: "The module ships the NIST SSDF 1.1 submission profile"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-035"
    type: "extends"
  - target: "ix://agent-ix/quoin/FR-244"
    type: "references"
  - target: "ix://agent-ix/quoin/FR-249"
    type: "depends_on"
  - target: "ix://agent-ix/quoin/FR-250"
    type: "depends_on"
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
- Each `documents` entry SHALL name a document kind registered by Quoin.
- The release-integrity section SHALL list the release SBOM and component provenance as separate client-provided
  evidence items so their absence is reported as missing evidence.
- The profile SHALL NOT state that any task is carried out or that a section is satisfied.
- The profile names `security-controls` and `approval-trail`, so it needs quoin with FR-249 and FR-250.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-036-AC-1 | Every clause id of `nist/ssdf@1.1` is named by exactly one section, and every named id is declared by the set. | Test |
| FR-036-AC-2 | Quoin accepts the shipped profile's document kinds and rejects an unregistered kind supplied in a YAML block list. | Test (pending Quoin FR-249 and FR-250) |
| FR-036-AC-3 | The npm archive contains `submissions/nist-ssdf-1.1.yaml` at that path with content equal to the source profile. | Test |
| FR-036-AC-4 | With a declared source profile that adds `nist/ssdf@1.1`, applicability reports all 42 SSDF clauses as `binding`. When a test criterion in `PW.7-PW.8` has no binder or run evidence, generated `DOS-PKG` records a gap for missing verification evidence. The DOCX package index shows that section as applicable; its Documents cell includes `DOS-ANOM` and a `DOS-VR incomplete (N gaps)` entry whose positive gap count matches the generated package index. | Consumer test and DOCX inspection (pending Quoin FR-245, FR-246, FR-249 and FR-250) |
| FR-036-AC-5 | The release section names separate client-provided `release-sbom` and `component-provenance` items. | Test |
| FR-036-AC-6 | When neither release evidence item is supplied, generated `DOS-PKG` contains a separate missing-evidence gap naming each item. | Consumer acceptance pending Quoin FR-245, FR-246, FR-249 and FR-250 |

## Dependencies

- **Upstream**: [FR-035](./FR-035-nist-ssdf-clause-set.md); quoin FR-244 (format), FR-249 (`security-controls`), FR-250
  (`approval-trail`).
- **Downstream**: quoin FR-245 and FR-246 read the profile; PLAT-2392.
