# SSDF 1.1 consumer acceptance

Use a Quoin executable containing the security-controls generator from Quoin
FR-249 and the approval-trail generator from FR-250. Install the matching
process artifact module, this security module, and their upstream modules. Use
the same module roots for generation and export. Until both generators are
available, FR-036-AC-2 and FR-036-AC-4 remain pending.

## Profile loading and block-list rejection

Set QUOIN to the absolute path of the compatible executable. From the security
module worktree, run:

    ix-build run --units 2 --memory 6GB -- env QUOIN="$QUOIN" cargo test -j 4 \
      --test submissions quoin_validates_the_actual_ssdf_profile_and_rejects_unknown_block_list_kinds \
      -- --ignored --exact --test-threads=4

The shipped profile produces DOS-PKG.md. Changing a section's documents to a
YAML block list containing unknown-dossier-kind exits 2 and names that
unregistered kind.

## Declared source profile and export with a known gap

Use a disposable Git fixture repository with a configured author. Include an
FR with a test criterion and omit its test binder and run evidence, leaving the
verification-report generator without evidence for that criterion. Supply no
client evidence for either the release SBOM or component provenance. Declare
the base profile and SSDF clause set in .ix/source-profile.yaml:

    profile: web-app-baseline
    add:
      - authority: nist
        id: ssdf
        version: "1.1"

Set QUOIN and QUIRE to absolute paths for compatible executables. From the
fixture root, evaluate applicability, generate the package, and check the
known DOS-VR gap:

    "$QUOIN" profile evaluate > ssdf-applicability.json
    jq -e '.sets[] | select(.key == {authority: "nist", id: "ssdf", version: "1.1"})
      | .report.clauses | length == 42 and all(.outcome == "binding")' ssdf-applicability.json

    "$QUOIN" dossier generate --submission nist-ssdf-1.1 --version 1.0 \
      --applicability ssdf-applicability.json --json > ssdf-generate.json
    rg -F '| PW.7-PW.8 | Code review, analysis and testing | applies |' dossier/DOS-PKG.md
    jq -e '.documents[] | select(.id == "DOS-PKG") | any(.gaps[];
      .gap_kind == "section_document_incomplete" and .subject == "PW.7-PW.8"
      and (.detail | contains("DOS-VR")))' ssdf-generate.json
    jq -e '.documents[] | select(.id == "DOS-PKG") |
      ([.gaps[] | tostring | select(contains("release-sbom"))] | length) == 1' ssdf-generate.json
    jq -e '.documents[] | select(.id == "DOS-PKG") |
      ([.gaps[] | tostring | select(contains("component-provenance"))] | length) == 1' ssdf-generate.json

    git add dossier
    git commit -m "Record the SSDF acceptance fixture dossier"

    "$QUOIN" dossier export --submission nist-ssdf-1.1 --version 1.0 \
      --applicability ssdf-applicability.json --to docx --output ssdf.docx \
      --quire "$QUIRE" --json
    test -s ssdf.docx

Generation can exit 1 when a document is incomplete. Confirm the JSON contains
the verification-evidence gap and one separate gap for each unsupplied release
evidence item.

Open ssdf.docx in a DOCX reader. In the NIST Secure Software Development
Framework 1.1 evidence package index, inspect the Sections table row
PW.7-PW.8, titled Code review, analysis and testing. Its Applicability cell
must read applies. Its Documents cell includes DOS-ANOM and a DOS-VR incomplete
(N gaps) entry with a positive gap count matching the generated package index.
Inspect the DOS-VR entry within the cell; record the cell contents and its gap
count as acceptance evidence. A missing row, different applicability, or
missing verification-evidence gap fails FR-036-AC-4.

For FR-036-AC-6, in the same generated JSON verify distinct missing-evidence gaps for
release-sbom and component-provenance. A combined gap or an absent gap for
either item fails the criterion.

Execution of source-profile applicability and DOCX export is pending compatible
Quoin FR-245, FR-246, FR-249 and FR-250 generators. The profile-loading check
also remains pending FR-249 and FR-250.

The shipped `CAR-1` is an example expected record ID, not an approval
assertion or a universal repository ID. A repository with another record ID
can provide a distinct profile such as
`module-root/submissions/nist-ssdf-1.1-repo-specific.yaml`, declaring
`name: nist-ssdf-1.1-repo-specific` and its own `approvalRecords`. Load that
module root with `--module module-root` and select the profile with
`--submission nist-ssdf-1.1-repo-specific`; do not load two roots that expose
the same profile name. Pass the matching Engineering Assurance result using
the repeatable `--approval-trail` option. The report becomes complete only
for the matching supplied record; listing an ID in a profile does not create
approval evidence. With no trail supplied, `DOS-APPR` reports the exact
record missing and `DOS-PKG` shows the approval document incomplete.
