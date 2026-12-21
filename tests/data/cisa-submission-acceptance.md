# CISA submission acceptance

The Quoin source-selection and export acceptance is pending Quoin FR-245 and
FR-246, along with the CISA profile generators in FR-249, FR-250 and FR-251.
No end-to-end export is claimed by this repository's tests.

In a disposable repository declaring `cisa/ssd-attestation@1.0` as a source
profile, omit producer component-provenance evidence and omit both a producer
signature and a qualifying marked 3PAO attachment. Run Quoin applicability,
dossier generation, and DOCX export. Inspect the exported package index's
**Documents** cell for the provenance and signature sections: both entries
must appear as client-evidence gaps. The signature gap must describe missing
signature/3PAO-option evidence; it must not imply that the agency accepts or
rejects the submission. Record the rendered gap entries from the exported
DOCX and generated JSON as acceptance evidence.
