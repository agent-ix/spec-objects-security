---
id: FR-066
title: "Submission profiles show the recorded incidents"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-034"
    type: depends_on
  - target: "ix://agent-ix/spec-objects-security/FR-041"
    type: depends_on
  - target: "ix://agent-ix/spec-objects-security/FR-042"
    type: depends_on
  - target: "ix://agent-ix/spec-objects-security/FR-043"
    type: depends_on
  - target: "ix://agent-ix/spec-objects-security/FR-049"
    type: depends_on
---
# FR-066: Submission profiles show the recorded incidents

## Description

A repository can hold incident records with their notices. The reader of a
package on incident handling or reporting asks for them. A section that only
asks the client for evidence hides an incident that is on record.

## Behavior

- Each section in the table SHALL select the document kind `incidents`, beside
  the documents and client items it already names. That document lists every
  incident in the scope, or says that there is none.

| Profile | Sections |
|---------|----------|
| `nis2-2024-2690` | `incident-management`, `implementing-technical-measures`, `implementing-incident-significance` |
| `eu-cra-2024-2847` | `vulnerability-reporting`, `incident-reporting`, `reporting-coordination` |
| `nerc-cip-software-2026` | `incident-reporting` |
| `nist-csf-2.0` | `DE.AE`, `RS.MA`, `RS.AN`, `RS.CO`, `RS.MI`, `RC.RP`, `RC.CO` |
| `nist-sp800-82r3-ot` | `ir` |
| `dod-cmmc-level-2` | `incident-response` |

- The client items SHALL stay. The document does not show the receipt of an
  authority, and it does not decide whether an incident is significant or
  whether a report is sufficient.
- The profiles `dora-ict-change-management`, `soc2-iso27001-audit-period`,
  `sox-itgc-audit-period` and `cisa-ssd-attestation-1.0` select `incidents`
  already. The profile `nist-ssdf-1.1` has no clause on incidents.
- A profile added later whose section cites a clause on handling or reporting
  incidents SHALL select `incidents` there.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-066-AC-1 | Every section in the table selects `incidents` once and keeps its client items. | Test |
| FR-066-AC-2 | In every shipped submission profile, each section whose title names an incident, or that cites a clause whose title names an incident in the sets `nis2-2024-2690`, `cra-2024-2847`, `cip-software` or `cmmc-level-2`, selects `incidents`; the exceptions are listed in the test with their reason. | Test |

## Dependencies

The generator of the `incidents` document owns its content. The `incident`
record type is that of `spec-objects-operational` (FR-007).
