---
id: FR-051
title: "The module ships IT audit and operational-resilience reader profiles"
type: FR
relationships:
  - target: "ix://agent-ix/quoin/FR-180"
    type: depends_on
  - target: "ix://agent-ix/quoin/FR-181"
    type: depends_on
  - target: "ix://agent-ix/spec-objects-security/FR-020"
    type: depends_on
  - target: "ix://agent-ix/spec-objects-security/FR-041"
    type: references
  - target: "ix://agent-ix/spec-objects-security/FR-043"
    type: references
---
# FR-051: The module ships IT audit and operational-resilience reader profiles

## Description

The module SHALL ship submission profiles for SOX IT general-control readers,
SOC 2 and ISO 27001 audit readers, and DORA ICT change-management readers. The
profiles organize existing Dossier records and explicitly name material that
the records do not supply. They are evidence layouts for the reader named by
each profile; they do not decide legal or audit scope, control effectiveness,
or conformity.

The SOX profile SHALL cover the control-period population, samples, identified
deficiencies and fixes. The SOC 2 and ISO 27001 profile SHALL organize
change-management and secure-development evidence for a declared audit period
and system boundary. The DORA profile SHALL organize ICT changes, approvals,
verification and release linkage. Each SHALL name the period-specific or
organization-level evidence a client must provide where the existing Dossier
records cannot supply it.

No SOX, SOC 2, ISO 27001 or DORA clause set is declared by this requirement.
Those profiles SHALL not invent clause references or copy framework text. A
section without clause references means only that the profile includes the
reader's evidence section; it does not establish that a law, standard, audit
criterion or control applies. The existing CRA and NIS2 profiles remain
governed by FR-041 and FR-043 respectively.

## Behavior

- The module SHALL ship
  `submissions/sox-itgc-audit-period.yaml`,
  `submissions/soc2-iso27001-audit-period.yaml`, and
  `submissions/dora-ict-change-management.yaml`, each using
  `submission-profile-v1`.
- Each section SHALL name registered Dossier document kinds or
  client-provided items. Sections SHALL state their reader evidence purpose
  and SHALL name period-specific or organization-level evidence absent from
  the generated documents.
- The SOX profile SHALL identify control-period population, samples, observed
  deficiencies and remediation evidence as separate reader sections or
  explicit client items.
- The SOC 2 and ISO 27001 profile SHALL map change-management and
  secure-development evidence to existing Dossier records and SHALL identify
  the audit period, system boundary, audit samples and external attestations
  or statements the client supplies.
- The DORA profile SHALL map ICT change records, approvals, verification and
  release evidence to existing Dossier records and SHALL identify the
  remaining client-supplied period and oversight evidence.
- These three profiles SHALL not name clause sets or claim that a control is
  implemented, effective or compliant.
- With applicable Dossier modules installed, each profile SHALL generate a
  submission package from an example repository. The package SHALL retain the
  reader's section list and concrete missing-evidence gaps. Existing CRA and
  NIS2 profiles SHALL continue to generate packages with their declared
  source-profile applicability and evidence gaps.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-051-AC-1 | The three new files parse as `submission-profile-v1`, use the exact names in this requirement, contain no invented clause references, and list only registered Dossier document kinds or client-provided evidence. | Test |
| FR-051-AC-2 | SOX reader output separates control-period population, samples, deficiencies and fixes, and lists each missing audit-period item under client-provided evidence. | Test |
| FR-051-AC-3 | The SOC 2 and ISO 27001 reader output maps change-management and secure-development records, and identifies the audit period, system boundary and external audit materials as client-provided evidence. | Test |
| FR-051-AC-4 | The DORA reader output maps ICT change, approval, verification and release evidence and names evidence that remains client-provided. | Test |
| FR-051-AC-5 | Example-repository generation produces a package for each new profile with the requested sections and concrete missing-evidence gaps. The existing CRA and NIS2 profiles retain their applicable and excluded section results and gaps when generated from their example contexts. | Demonstration |

## Dependencies

- **Upstream**: [FR-020](./FR-020-source-profile-format.md) and Quoin FR-180/FR-181 provide the public source-profile and clause-applicability contracts used by CRA and NIS2 generation. This requirement defines the reader package sections and evidence mappings.
- **Related profiles**: [FR-041](./FR-041-cra-submission-profile.md) and [FR-043](./FR-043-nis2-risk-management-and-reporting.md).
