# NIS2 consumer acceptance

Use a Quoin executable with the FR-244–FR-246 submission profile and
applicability options, the registered `security-controls` document kind,
and support for the current module's `traceability.path_families` manifest member.
Use a Quire CLI supporting clause-set-v1, and the process
artifact module with the submission-package document kind. Install the upstream
modules in a disposable configuration root and use the same roots throughout.
The pinned test tools alone may lack the submission-capable Quoin or process
schema. Set `QUOIN` to the compatible absolute executable path and `MODULES_DIR`
to the directory containing the complete compatible module roots, including the
application, business and operational modules. The artifact modules' contracts
are installed first. `QUIRE` defaults to the pinned tool installed by
`make modules`.

The source profile is selected from `.ix/source-profile.yaml`, for example:

```yaml
profile: nis2-2024-2690
context:
  entity-type: essential
  sector: cloud-computing
```

For entities declaring the implementing regulation's services, select the
matching service value (e.g. `dns-service`, `tld-registry`, `cloud-computing`,
`data-centre`, `content-delivery-network`, `managed-service`,
`managed-security-service`, `online-marketplace`, `online-search-engine`,
`social-networking-platform` or `trust-service`). Other NIS2 sectors use the
named broad sectors or their residual `-other` values. Assess each material
service scope separately where an entity provides several services.

Run the named ignored test `declared_nis2_repository_exports_applicability_and_gaps`
with the repository's focused Cargo configuration. It installs the modules in
an isolated configuration, checks an undeclared repository, and verifies that
missing or unrecognized entity type cannot bind clauses even for a covered
service. It then evaluates the important/other and essential/cloud contexts.
For both it generates DOS-PKG
with intentional missing evidence. It commits the cloud package and exports a
DOCX, verifying its applicability and gap content. An incomplete package
returns exit 1; the test requires that exit, actual JSON and a valid exported
archive. It distinguishes this deliberate result from a source or export error.

The threat model and generated Security controls, access and data flows
report (`dossier/DOS-SEC.md`) support the general risk and safeguards
requirements. The software component and release
records support Article 21(2)(e) SBOM, vulnerability and change evidence.
The client supplies the machine-readable SBOM, finding and change records,
all-hazards assessment, and entity and supplier-programme evidence. The
package lists those inputs as unconfirmed. The implementing Regulation section and
cloud-significance section apply to the cloud service case. The DNS section is
excluded, as are all regulation-specific sections for the other-sector case.

## Earlier consumer run evidence

On 2026-12-21 the earlier acceptance used Quoin 0.44.0 from source revision
`f3bca43166484a428408b0e8acf155ecb57dd46c`, Quire 0.57.0 and the process
module from revision `84b7f30c5c591f69640a83934468800f8b6f0f71`. The
remaining modules came from the pinned test tools and Quoin's isolated
default module installation. Published Quoin 0.43.0 lacks the submission
interface, and the published process schema lacks the submission-package
document kind.

On the earlier module schema, the clause tests passed for all eleven covered services and the three
other-sector contexts. The consumer test (ix-build r5794) passed with the
real toolchain. It observed no set for the undeclared repository, general
clauses only for the important/other context, and the implementing technical
and cloud significance sections applying for the essential/cloud context.
The exported DOCX contained the applicable cloud and technical sections,
excluded DNS section, missing threat model, component and release documents,
and the named client evidence gaps. Generation and export both reported
incomplete evidence, as intended for the fixture.

## Resolved runtime prerequisite

The merged module now declares `traceability.path_families`. Quoin main
revision `89ecee649c7e5b597223b382a70dfde6af0e4945` (source build r5886,
reported version 0.44.0) still pins quire-rs v0.71.0. The direct current-module
installation probe exits 1 with `QM026_PACK_LOAD_FAILED` and the diagnostic
`unknown field path_families in the traceability section`. Quire 0.58.0
(engine 0.72.0) accepts the schema. Current-module consumer acceptance requires
a Quoin runtime with the compatible engine. The earlier export used a
different module schema and does not establish current acceptance.

The current focused test request r5890 ran four tests and exited 101.
All three ordinary contract tests passed, including both valid entity types,
all eleven covered services, residual sector cases, missing and invalid
entity or sector values, and the section-level evidence mapping. The named
consumer failed at module installation with the same `QM026_PACK_LOAD_FAILED`
diagnostic. No current-module export was produced.

After selecting the reviewed controls report as a client input, the affected
section-mapping test passed in request r5896 and strict Clippy passed in
r5898. Quoin PR #1335 (PLAT-2488) addresses the embedded-engine prerequisite.

## Current-module consumer result

The merged Quoin commit `c403977303ab05acf75799846fbd01d89fce6d86`
(tag v0.45.1) embeds quire-rs v0.72.0 at `eeb122d58f7ebf1023e50d7890d76696f8447687`.
The ticket-local archive build r5905 passed; its CLI reports 0.45.0 because
a source archive has no Git tag metadata and the Cargo package version is
0.45.0. The full extracted source comparison matched the commit's archive
contents. The consumer used Quire 0.58.0 and the same compatible process
module revision recorded above.

On Security base `fe58f3fad4512c99bd3333c46b7e1f5e45df0cad`, test head
`0eaf8f65e46a4e6d0be4c45e22bab08ed2af8e8c`, request r5908 passed all
four tests, including the named real consumer (83.57 s, exit 0).
The runtime successfully installed the module with `traceability.path_families`,
then evaluated the undeclared, missing/unknown entity, important/other
and essential/cloud contexts. It generated and exported the cloud DOCX.
The generated DOS-SEC had `no_security_control` and exactly three
`clause_without_control` gaps for binding clauses 21.2, 21.2.f and 21.4.
The package's product-and-system-risk section had a
`section_document_incomplete` gap for DOS-SEC, alongside the other
repository and client gaps and the expected section applicability.
The export command returned 1 for incomplete evidence and wrote the DOCX,
which the test opened and inspected successfully.

The separately queued optional strict Clippy request r5909 was cancelled
before admission (exit 130, `not-started/cargo`). The earlier strict Clippy
run r5898 passed.

## Shipped-module integration result

After PR #92 merged, the NIS2 set was registered in the actual module
manifest and FR-043 linked in the functional index. The isolated consumer
now copies the complete shipped module without changing its manifest.
On Security base `58543b158df108f57561c1a498a749c3669a8628` and tested
source head `c9209052c8010b0bfea6e17cad067796b7c7777e`, request r5914
passed both affected tests (2 passed, 0 failed, 2 filtered out, 71.48 s,
exit 0). The manifest/profile assertion and all real consumer assertions
passed against the final module, including DOS-SEC and DOCX export.

Quire publish-check accepted the complete shipped module and FR-043 strict
grammar validation passed. A local npm archive contained the manifest,
clause set, source profile and submission profile, all byte-identical to
the source module; the manifest contained the NIS2 entry. Archive SHA-256
`f700a0793b95aa7abf8c08491dd15263fc245c31ac8f107a21d4be7376b0cee0`.
