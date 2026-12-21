# NIS2 consumer acceptance

Use a Quoin executable with the FR-244–FR-246 submission profile and
applicability options, a Quire CLI supporting clause-set-v1, and the process
artifact module with the submission-package document kind. Install the upstream
modules in a disposable configuration root and use the same roots throughout.
The pinned test tools alone may lack the submission-capable Quoin or process
schema. Set `QUOIN` to the compatible absolute executable path and `MODULES_DIR`
to the directory containing the compatible module roots. `QUIRE` defaults to the
pinned tool installed by `make modules`.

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
an isolated configuration, checks an undeclared repository, then evaluates the
important/other and essential/cloud contexts. For both it generates DOS-PKG
with intentional missing evidence. It commits the cloud package and exports a
DOCX, verifying its applicability and gap content. An incomplete package
returns exit 1; the test requires that exit, actual JSON and a valid exported
archive. It distinguishes this deliberate result from a source or export error.

The software component and release records support the SBOM, vulnerability and
change evidence. The client supplies the machine-readable SBOM, finding and
change records, the reviewed security-controls document (until a registered
generator supports it), and entity and supplier-programme evidence. The package
lists those inputs as unconfirmed. The implementing Regulation section and
cloud-significance section apply to the cloud service case. The DNS section is
excluded, as are all regulation-specific sections for the other-sector case.
