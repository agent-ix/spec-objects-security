---
id: FR-042
title: "The module ships an SP 800-82 Rev. 3 OT overlay report profile over SP 800-53"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-017"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-security/FR-020"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-security/FR-021"
    type: "depends_on"
---
# FR-042: The module ships an SP 800-82 Rev. 3 OT overlay report profile over SP 800-53

## Description

NIST SP 800-82 Rev. 3 (September 2023) Appendix F Table 22 specifies OT control baselines by impact level using
existing NIST SP 800-53 Rev. 5 control IDs. This requirement uses the final Rev. 3 publication
([NIST SP 800-82 Rev. 3](https://doi.org/10.6028/NIST.SP.800-82r3)), not the initial public draft of Rev. 4. The
source profile names the existing `nist/sp800-53@5.2.0` set, and the submission profile routes the Table 22 base
control IDs by family. The selectable source profile lives at `profiles/nist-sp800-82r3-ot.yaml`. The selecting
repository supplies `context.baseline` as `low`, `moderate` or `high`.

The submission profile records the union of base control IDs by family. The package consumer (FR-070) evaluates the selected Table 22
column, applies its control and enhancement additions and removals over SP 800-53B, and records organization-scope
Program Management controls separately. The package consumer carries that evaluation through package generation and DOCX export.

## Behavior

- The module SHALL ship `profiles/nist-sp800-82r3-ot.yaml`, a selectable `source-profile-ot-v1` profile naming only
  `nist/sp800-53@5.2.0`, with no baseline context value.
- The module SHALL ship `submissions/nist-sp800-82r3-ot.yaml`, a `submission-profile-v1` profile that references the
  unique base control IDs in Appendix F Table 22, grouped by the family encoded in the existing clause set.
- The profile SHALL add no clause, control or enhancement text.
- The `sa`, `cm`, `si` and `sr` sections SHALL name registered software-evidence document kinds. Each other Appendix F
  family section SHALL list a client-provided evidence item. The `ir` section names the `incidents` document as well
  ([FR-066](./FR-066-submission-profiles-show-incidents.md)).
- The shared `sr` section SHALL route software evidence to the component inventory and release record. The package consumer requires
  exact repository record IDs for an approval trail, so a repository that needs that trail declares its IDs in its own
  submission profile.
- The `cm` section SHALL require the `asset_kind` field of inventoried assets in the security controls document. An
  older submission parser that cannot enforce this requirement refuses the profile.
- The profiles SHALL NOT claim that a control or enhancement is implemented or satisfied.
- When a repository selects `nist-sp800-82r3-ot`, the package consumer SHALL preserve the selected Table 22 applicability, including
  baseline differences and enhancement membership, when generating and exporting the report.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-042-AC-1 | The source profile is selectable by the package consumer, declares `source-profile-ot-v1`, names exactly `nist/sp800-53@5.2.0`, has no context, and carries no control text. | Test |
| FR-042-AC-2 | Every Table 22 base control ID appears once in the submission profile, every ID resolves to the existing set, and each section contains only IDs from its declared family. | Test |
| FR-042-AC-3 | The `sa`, `cm`, `si` and `sr` sections use registered software evidence. The `cm` section requires asset kinds. All other listed families have client-provided evidence, and `ir` the `incidents` document as well. Neither profile contains copied control text. | Test and inspection |
| FR-042-AC-4 | The npm archive contains both OT profile files at their source paths with byte-for-byte identical content. | Test |
| FR-042-AC-5 | A repository that selects the shipped profile exports a DOCX for each impact level. Each DOCX shows the named Table 22 selections, additions, removals and enhancements, the mapped software evidence, and the missing client evidence gaps in the acceptance procedure. | Test |
| FR-042-AC-6 | Quoin 0.45.1 refuses the installed OT source profile at schema validation and the OT submission at section validation. Neither command emits an ordinary result under the OT profile name. | Test |

## Dependencies

- **Upstream**: [FR-017](./FR-017-module-declares-nist-and-asvs-clause-sets.md), [FR-020](./FR-020-source-profile-format.md),
  and [FR-021](./FR-021-default-source-profiles.md).
- **Consumer**: the package consumer (FR-070): source profile selection, OT evaluation, submission package
  generation and export, including the security controls generator. The data formats are specified in Quoin v0.46.0: [FR-181](https://github.com/agent-ix/quoin/blob/v0.46.0/spec/functional/FR-181-source-profile-evaluation.md),
  [FR-244](https://github.com/agent-ix/quoin/blob/v0.46.0/spec/functional/FR-244-submission-profile.md), [FR-245](https://github.com/agent-ix/quoin/blob/v0.46.0/spec/functional/FR-245-submission-package-document.md),
  [FR-246](https://github.com/agent-ix/quoin/blob/v0.46.0/spec/functional/FR-246-submission-package-export.md) and
  [FR-249, security controls, access and data flows](https://github.com/agent-ix/quoin/blob/v0.46.0/spec/functional/FR-249-dossier-security-controls.md).
