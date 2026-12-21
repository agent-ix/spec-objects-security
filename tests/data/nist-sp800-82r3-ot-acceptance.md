# NIST SP 800-82 Rev. 3 OT overlay consumer acceptance

The module profiles name the existing SP 800-53 Rev. 5 base control IDs from
Appendix F Table 22. They do not encode control enhancements or Table 22's
baseline-specific additions and removals. End-to-end acceptance is pending the
Quoin overlay-aware source-selection and report behavior in FR-180 and
FR-244–FR-246.

With an overlay-aware Quoin build, use a disposable repository selecting
`nist-sp800-82r3-ot` and separately set the existing `baseline` context to
`low`, `moderate` and `high`. For each baseline:

1. Run applicability and compare selected controls and enhancements with the
   corresponding Appendix F Table 22 column, including its add/remove
   differences from SP 800-53B.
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
