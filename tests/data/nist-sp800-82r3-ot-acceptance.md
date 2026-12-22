# NIST SP 800-82 Rev. 3 OT overlay consumer acceptance

Install the security module in the repository's IX configuration. Select the
profile and supply the system's impact level in `.ix/source-profile.yaml`:

```yaml
profile: nist-sp800-82r3-ot
context:
  baseline: low
```

Use a Dossier build that accepts `source-profile-ot-v1`. `dossier profile evaluate` produces the
applicability input for `dossier generate --submission nist-sp800-82r3-ot`.
Commit the generated documents before `dossier export --submission
nist-sp800-82r3-ot --to docx`. Pass the same applicability file and generation
options to both commands. An incomplete package still exports and exits `1`.

The shared supply chain section requests a component inventory and release
record. If a repository requires approval trails, its own submission profile
must name the exact change assurance record IDs in `approvalRecords`.

## Run the acceptance test

Use the Dossier binary described above and Quoin `0.45.1` for local module installation
and the legacy refusal checks. Set `DOSSIER` and `QUOIN` to their absolute executable
paths. Set `OT_EXPORT_BIN_DIR` to the directory containing Pandoc `3.14` and
Engineering Assurance `0.12.1`.

Run `make modules` for the Quire CLI that `tools/package.json` pins. Install the following published modules
into a separate npm prefix. Set `OT_EXPORT_MODULES_DIR` to that prefix's
`node_modules/@agent-ix` directory:

- `spec-artifacts-iso` `0.30.0`
- `spec-artifacts-process` `0.43.0`
- `spec-objects-architecture` `0.15.0`
- `spec-objects-business` `0.14.0`
- `spec-objects-safety` `0.11.0`

```bash
ix-build run --units 2 --memory 6GB -- cargo test --locked -j 4 \
    --features ot-export --test submissions --test ot_export -- --test-threads=4
```

The test installs this checkout's security module into an isolated IX home.
For each impact level it selects the shipped source profile, evaluates the
shipped SP 800-53 set, regenerates the submission into a scratch directory and
compares it with the committed fixture. It exports the matching committed
documents to DOCX and checks these witnesses:

| Baseline | Selected | Added | Removed | Selected enhancement |
|---|---|---|---|---|
| Low | `PE-12`; excludes `PE-17`, `PE-18`, `PE-22` and `SC-10` | `AU-4(1)` | | `AU-4(1)` |
| Moderate | `PE-12`, `PE-17`, `PE-22`; excludes `PE-18` and `SC-10` | `PE-22`, `AU-4(1)` | `SC-10` | `AU-4(1)` |
| High | `PE-12`, `PE-17`, `PE-18`, `PE-22`; excludes `SC-10` | `PE-22`, `AU-4(1)` | `SC-10` | `AU-4(1)` |

Each export must also show `PM-1` as an organization-scope control, include
the client gaps for physical and environmental protection and program
management, and show the mapped software evidence for SA, CM, SI and SR.

The legacy test checks that Quoin `0.45.1` refuses `source-profile-ot-v1`, and that
both submission commands refuse the `requiredAssetFields` evidence requirement
instead of writing an OT package with ordinary applicability.
