# CISA submission acceptance

The Quoin source-selection and export acceptance is pending Quoin FR-245 and
FR-246, along with the CISA profile generators in FR-249, FR-250 and FR-251.
No end-to-end export is claimed by this repository's tests.

In a disposable repository declaring `cisa/ssd-attestation@1.0` as a source
profile, omit producer component-provenance evidence and omit both a producer
signature and a qualifying marked 3PAO attachment. Run Quoin applicability,
dossier generation, and DOCX export. Inspect both the exported package index
and generated JSON:

- Under **Provided by the client**, inspect the `provenance` and `signature`
  entries. They must show the `component-provenance` and `signed-attestation`
  producer items and their descriptions. The signed-attestation description
  must state the two evidence paths: producer signature, or producer-marked
  3PAO option with a qualifying assessment attached. It must leave acceptance
  to the agency.
- Under **Gaps**, inspect the generic `client_item_unconfirmed` rows keyed by
  section/item IDs for both `provenance` / `component-provenance` and
  `signature` / `signed-attestation`. Both missing items must be represented;
  no signature-specific gap prose is required.

Record the producer-item descriptions and both gap rows from the generated
JSON and exported DOCX as acceptance evidence. Do not infer agency acceptance
or rejection from these records.

The shipped `CAR-1` is an example expected record ID, not an approval
assertion or a universal repository ID. A repository with another record ID
can provide a distinct profile such as
`module-root/submissions/cisa-ssd-attestation-1.0-repo-specific.yaml`,
declaring `name: cisa-ssd-attestation-1.0-repo-specific` and its own
`approvalRecords`. Load that module root with `--module module-root` and
select the profile with `--submission cisa-ssd-attestation-1.0-repo-specific`;
do not load two roots that expose the same profile name. Pass the matching
Engineering Assurance result using the repeatable `--approval-trail` option.
The report becomes complete only for the matching supplied record; listing an
ID in a profile does not create approval evidence. Without a supplied trail,
`DOS-APPR` reports the exact record missing and `DOS-PKG` shows the approval
document incomplete.
