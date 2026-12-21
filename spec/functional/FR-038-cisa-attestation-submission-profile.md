---
id: FR-038
title: "The module ships the CISA secure software development attestation submission profile"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-037"
    type: "extends"
  - target: "ix://agent-ix/quoin/FR-244"
    type: "references"
  - target: "ix://agent-ix/quoin/FR-249"
    type: "depends_on"
  - target: "ix://agent-ix/quoin/FR-250"
    type: "depends_on"
  - target: "ix://agent-ix/quoin/FR-251"
    type: "depends_on"
---
# FR-038: The module ships the CISA secure software development attestation submission profile

## Description

The module SHALL ship `submissions/cisa-ssd-attestation-1.0.yaml`, a quoin `submission-profile-v1` document (quoin
FR-244) that lays out the attestation items of [FR-037](./FR-037-cisa-attestation-clause-set.md) over the dossier
documents quoin generates: environment access and monitoring with the security controls and incidents documents,
supply chain and provenance with the SOUP list, release record and approval trail, and vulnerability checks and
handling with the verification report, anomalies and vulnerability management plan. Environment layout, access
details, the disclosure program, component provenance, and the completed attestation are items the producer supplies.
For the CISA form's third-party assessment option, the producer marks that option on the form and attaches an
assessment from a FedRAMP-certified or agency-approved 3PAO; the agency decides acceptance.

## Behavior

- The profile SHALL name every item of `cisa/ssd-attestation@1.0` in exactly one section, and no item the set does not
  declare.
- Each section SHALL name only document kinds quoin registers, or client-provided items in this module's own words.
- The profile SHALL NOT state that any item is met.
- The profile SHALL list the completed, producer-supplied form as client evidence. Missing signature/3PAO-option
  evidence and missing component provenance SHALL appear as gaps during source selection and export; those Quoin
  procedures remain pending.
- The profile names `security-controls`, `approval-trail` and `incidents`, so it needs quoin with FR-249 to FR-251.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-038-AC-1 | Every item of `cisa/ssd-attestation@1.0` is named by exactly one section, and every named id is declared by the set. | Test |
| FR-038-AC-2 | Quoin accepts the shipped profile's document kinds and rejects an unregistered kind supplied in a YAML block list. | Test (pending Quoin FR-249, FR-250 and FR-251) |
| FR-038-AC-3 | The npm archive contains `submissions/cisa-ssd-attestation-1.0.yaml` at that path with content equal to the source profile. | Test |
| FR-038-AC-4 | The profile lists separate producer-provided `component-provenance` and `signed-attestation` evidence; the completed form requires either a producer signature or a marked 3PAO option with a qualifying attached assessment. | Test and inspection |
| FR-038-AC-5 | In the pending Quoin source-selection/export procedure, a declared source profile with missing component provenance and missing form signature/qualifying 3PAO evidence shows both as client-evidence gaps in the exported package. | Acceptance pending Quoin FR-245, FR-246, FR-249, FR-250 and FR-251 |

## Dependencies

- **Upstream**: [FR-037](./FR-037-cisa-attestation-clause-set.md); quoin FR-244, FR-249, FR-250 and FR-251.
- **Downstream**: quoin FR-245 and FR-246 read the profile; PLAT-2392.
