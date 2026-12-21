# CRA consumer acceptance

Run this procedure with a Quoin executable implementing FR-244–FR-246
(`dossier generate|check|export --submission`) and Quire with the
dossier document schemas, this module and its upstream module dependencies.
Use the same module roots for source-profile evaluation, generation and
export. Check `quoin dossier generate --help` for the submission options
before the consumer run.

The module tests exercise the installed Quire engine, all four product
classes, missing and invalid class context, the submission's exact clause
references, and the shipped package.

## Consumer run evidence

The code lead executed the procedure using Quoin main (0.44.0), the npmjs
Quire CLI 0.57.0, and the process artifact module from
`spec-artifacts-process` main.

- The source-profile evaluation selected `eu/cra-2024-2847@2024-11-20`
  with the class-II route applying and the class-I and critical routes
  excluded.
- Generation produced the expected incomplete release record and
  unconfirmed machine-readable SBOM and signed-declaration items. The
  declaration remains unsigned.
- Export wrote a valid DOCX and inspection confirmed the same
  applicability and gap rows. The command exited 1 because the deliberately
  omitted evidence left the package incomplete.

Reproducing this export with published modules requires the upstream
release containing support for the `submission-package` document kind.
Published `spec-artifacts-process` v0.42.0 rejects that kind.
Published Quoin 0.43.0 also rejects `--submission`; the demonstrated
consumer used Quoin main with that interface.

## Product declares CRA context

In a disposable Git repository with a configured author and a `spec/`
directory containing a product specification, create `.ix/source-profile.yaml`.

```yaml
profile: eu-cra-2024-2847
context:
  cra-product-class: important-class-ii
```

Include a threat model, vulnerability management plan and a component
inventory if desired; omit the release snapshot, release verification
result, machine-readable SBOM and signed declaration. Use the ordinary
Quoin configuration with the CRA module installed along with its
dependencies.

From the fixture root, set `QUOIN` and `QUIRE` to the absolute paths of
the compatible executables. Evaluate and generate:

```sh
"$QUOIN" profile evaluate > cra-applicability.json
"$QUOIN" dossier generate --submission eu-cra-2024-2847 --version 1.0 \
  --applicability cra-applicability.json --json > cra-generate.json
```

Generation may exit 1 because the deliberately omitted inputs produce
gaps. Verify that the source-profile evaluation contains the exact key
`eu/cra-2024-2847@2024-11-20`, with `Art32(3)` and `Annex-I.I.1`
binding, `Art32(2)` and `Art32(4)` not binding.

Inspect the package index `dossier/DOS-PKG.md` and generation report.
The class-II section shall state `applies`. The class-I and critical
sections shall state `does not apply`. The product-description or
components section shall include `DOS-REL incomplete (N gaps)` with a
positive gap count. In the JSON entry for `DOS-PKG`, find
`section_document_incomplete` for `DOS-REL` and
`client_item_unconfirmed` for the components section's
`machine-readable-sbom`, and for the declaration section's
`signed-declaration`. The unsigned template cannot satisfy that item.

Commit the generated dossier and export it with the same evaluation and
inputs:

```sh
git add .ix spec dossier
git commit -m "Record CRA fixture dossier"
"$QUOIN" dossier export --submission eu-cra-2024-2847 --version 1.0 \
  --applicability cra-applicability.json --to docx --output cra.docx \
  --quire "$QUIRE" --json
```

Open the exported DOCX. Its opening package index shall preserve the
class-II, class-I and critical applicability cells and the release-record,
machine-readable SBOM and signed-declaration gap information. Record
those cells and the matching generation report gap details in the
acceptance evidence. A missing bundle, inconsistent row or missing gap
fails the procedure.
