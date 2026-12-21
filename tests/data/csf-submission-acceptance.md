# CSF 2.0 consumer acceptance

Use a Quoin executable containing the security-controls generator from
[Quoin #1315](https://github.com/agent-ix/quoin/pull/1315). For export, install
the process artifact module containing the corresponding dossier document
schema from [spec-artifacts-process #213](https://github.com/agent-ix/spec-artifacts-process/pull/213),
this security module, and its upstream modules. Use the same module roots
for generation and export.

## Profile loading

Set `QUOIN` to the absolute path of the compatible executable. From the
security module worktree, run the named integration test:

```sh
ix-build run --class point --units 2 --memory 6GB -- cargo test --locked --test submissions -j 4 -- \
  quoin_validates_the_actual_profile_and_rejects_unknown_document_kinds --ignored --exact --test-threads=4
```

The shipped profile produces `DOS-PKG.md`. Changing one section's
`documents` to a YAML block list containing `unknown-dossier-kind` exits 2
and identifies that value.

## Export with a known verification gap

In a disposable Git fixture repository with a configured author, include an
FR with a test criterion and omit any test binder or run evidence for that
criterion. Add `.ix/source-profile.yaml` as shown below. The installed
security module supplies the named base profile and the additional CSF set.

```yaml
profile: web-app-baseline
add:
  - authority: nist
    id: csf
    version: "2.0"
```

Run these commands from the fixture root. Set `QUIRE` to the absolute path to
the compatible Quire executable. Quoin uses the installed modules for
profile evaluation, generation, and export.

```sh
"$QUOIN" profile evaluate > csf-applicability.json
jq -e '.sets[] | select(.key == {authority: "nist", id: "csf", version: "2.0"})
  | .report.clauses | length == 106 and all(.outcome == "binding")' csf-applicability.json

"$QUOIN" dossier generate --submission nist-csf-2.0 --version 1.0 \
  --applicability csf-applicability.json --json > csf-generate.json
rg -F '| ID.IM-testing | Improvements from security tests | applies |' dossier/DOS-PKG.md
jq -e '.documents[] | select(.id == "DOS-PKG") | any(.gaps[];
  .gap_kind == "section_document_incomplete" and .subject == "ID.IM-testing"
  and (.detail | contains("DOS-VR")))' csf-generate.json

git add dossier
git commit -m "Record the CSF acceptance fixture dossier"

"$QUOIN" dossier export --submission nist-csf-2.0 --version 1.0 \
  --applicability csf-applicability.json --to docx --output csf.docx --quire "$QUIRE" --json
test -s csf.docx
```

Generation can exit 1 with an incomplete document. Check the JSON and the
package table for the specific gap above. The exported bundle should start
with the CSF package index and retain that applicability and gap.

The draft PR recorded generation of the package against the Quoin security
fixture. The source profile and gap-preserving export checks await the
compatible Quoin and process module builds.
