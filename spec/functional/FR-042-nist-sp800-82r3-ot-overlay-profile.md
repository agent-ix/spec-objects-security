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
  - target: "ix://agent-ix/quoin/FR-180"
    type: "depends_on"
  - target: "ix://agent-ix/quoin/FR-181"
    type: "depends_on"
  - target: "ix://agent-ix/quoin/FR-244"
    type: "depends_on"
  - target: "ix://agent-ix/quoin/FR-245"
    type: "depends_on"
  - target: "ix://agent-ix/quoin/FR-246"
    type: "depends_on"
  - target: "ix://agent-ix/quoin/FR-249"
    type: "depends_on"
  - target: "ix://agent-ix/quoin/FR-250"
    type: "depends_on"
---
# FR-042: The module ships an SP 800-82 Rev. 3 OT overlay report profile over SP 800-53

## Description

NIST SP 800-82 Rev. 3 (September 2023) Appendix F Table 22 specifies OT control baselines by impact level using
existing NIST SP 800-53 Rev. 5 control IDs. This requirement uses the final Rev. 3 publication
([NIST SP 800-82 Rev. 3](https://doi.org/10.6028/NIST.SP.800-82r3)), not the initial public draft of Rev. 4. The
source profile names the existing `nist/sp800-53@5.2.0` set, and the submission profile routes the Table 22 base
control IDs by family. No control titles, descriptions or standard text are copied. The source artifact is staged at
`profiles/staged/nist-sp800-82r3-ot.yaml`. The current consumer selects only direct `profiles/<name>.yaml` files, so
this staged artifact is not selectable and this module does not present it as supported. Its `baseline` dimension is
unset for a future overlay-aware consumer to supply an impact level.

The current source-profile format cannot encode the Table 22 baseline-specific additions, removals or control
enhancements. The submission profile records the union of base control IDs by family; that list alone is not a
complete OT applicability result. Quoin MUST select the requested low, moderate or high Table 22 column, apply its
control and enhancement additions/removals over SP 800-53B, and preserve that effective applicability through package
export. Consumer applicability and export acceptance remain pending that Quoin capability.

## Behavior

- The module SHALL ship `profiles/staged/nist-sp800-82r3-ot.yaml`, a staged, non-selectable `source-profile-v1` profile naming only
  `nist/sp800-53@5.2.0`, with no baseline context value.
- The module SHALL ship `submissions/nist-sp800-82r3-ot.yaml`, a `submission-profile-v1` profile that references the
  unique base control IDs in Appendix F Table 22, grouped by the family encoded in the existing clause set.
- The profile SHALL add no clause, control or enhancement text.
- The `sa`, `cm`, `si` and `sr` sections SHALL name registered software-evidence document kinds. Each other Appendix F
  family section SHALL list a client-provided evidence item.
- The profiles SHALL NOT claim that a control or enhancement is implemented or satisfied.
- Quoin SHALL preserve the selected Table 22 impact-level applicability, including baseline differences and
  enhancement membership, when generating and exporting the report. This consumer behavior is pending an identified
  Quoin overlay-evaluation requirement; FR-180 selects profile context, and FR-181 is the current evaluation owner but
  only evaluates ordinary clause-set context, not Table 22 additions, removals or enhancements.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-042-AC-1 | The source profile names exactly `nist/sp800-53@5.2.0`, has no context, and carries no control text. | Test |
| FR-042-AC-2 | Every Table 22 base control ID appears once in the submission profile, every ID resolves to the existing set, and each section contains only IDs from its declared family. | Test |
| FR-042-AC-3 | The `sa`, `cm`, `si` and `sr` sections use registered software evidence; all other listed families have client-provided evidence, and neither profile contains copied control text. | Test and inspection |
| FR-042-AC-4 | The npm archive contains both OT profile files at their source paths with byte-for-byte identical content. | Test |
| FR-042-AC-5 | For low, moderate and high OT baselines, a named witness inspects the exported package for the baseline-specific Table 22 selected controls, additions, removals and enhancements, plus missing client evidence gaps. | Demonstration (pending Quoin overlay evaluation, FR-245 and FR-246) |

## Dependencies

- **Upstream**: [FR-017](./FR-017-module-declares-nist-and-asvs-clause-sets.md), [FR-020](./FR-020-source-profile-format.md);
  Quoin FR-180, FR-181 and FR-244.
- **Downstream**: Quoin FR-245 (security-controls), FR-246 (export), FR-249 (trace-matrix generator) and FR-250
  (approval-trail generator); PLAT-2393. Quoin FR-181 is the current evaluation owner, but its specified inputs and
  outputs do not cover Table 22 impact-level overlay additions, removals or enhancements. That capability remains
  pending an explicit extension tracked by the Quoin owner.
