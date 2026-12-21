# NIST SP 800-82 Rev. 3 OT overlay consumer acceptance

The module profiles name the existing SP 800-53 Rev. 5 base control IDs from
Appendix F Table 22. They do not encode control enhancements or Table 22's
baseline-specific additions and removals. End-to-end acceptance is pending
PLAT-2487, which tracks Quoin's FR-181 overlay-evaluation extension, plus
package rendering and export in Quoin FR-245 and FR-246.

With an overlay-aware Quoin build, use a disposable repository selecting
`nist-sp800-82r3-ot` and separately set the existing `baseline` context to
`low`, `moderate` and `high`. A named witness records their name, the baseline,
and the exported package id for each run. Inspect only the named package
applicability entries below. This is a witness set, not an exhaustive list;
other controls and enhancements remain unasserted by this procedure.

| Baseline | Expected state for named witnesses in exported applicability |
|---|---|
| Low | `PE-12` is present/selected; `PE-17` and `PE-22` are absent/not selected; `AU-4(1)` is present as an OT-added enhancement. |
| Moderate | `PE-12` and `PE-17` are present/selected; `PE-22` is present as an OT addition; `SC-10` is absent as an OT removal; `AU-4(1)` is present as an OT-added enhancement. |
| High | `PE-12`, `PE-17` and `PE-18` are present/selected; `PE-22` is present as an OT addition; `SC-10` is absent as an OT removal; `AU-4(1)` is present as an OT-added enhancement. |

For each baseline:

1. Confirm the package identifies each named control/enhancement with the expected presence or absence and matching
   Table 22 action (`Select`, `Add`, or `Remove`) against SP 800-53B. Do not infer expected states for unlisted items.
2. Generate and export the package using
   `nist-sp800-82r3-ot`. Inspect the package index for the client-provided
   evidence sections and their missing-item gaps.
3. Inspect SA, CM, SI and SR sections to confirm their registered software
   evidence documents appear with applicability and gaps from the same
   baseline evaluation.

Record the generated applicability and gap JSON plus the exported package
index for all three impact levels. Until Quoin supports the Table 22 overlay
selection and tailoring, these results are pending and the source profile's
baseline context alone does not establish OT overlay applicability.
