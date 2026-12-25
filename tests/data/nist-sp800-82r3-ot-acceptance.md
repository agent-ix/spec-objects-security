# NIST SP 800-82 Rev. 3 OT overlay consumer acceptance

Install the security module in the repository's IX configuration. Select the
profile and supply the system's impact level in `.ix/source-profile.yaml`:

```yaml
profile: nist-sp800-82r3-ot
context:
  baseline: low
```

Use a package consumer that accepts `source-profile-ot-v1`. Its `profile evaluate` command produces the
applicability input for `generate --submission nist-sp800-82r3-ot`.
Commit the generated documents before `export --submission
nist-sp800-82r3-ot --to docx`. Pass the same applicability file and generation
options to both commands. An incomplete package still exports and exits `1`.

The shared supply chain section requests a component inventory and release
record. If a repository requires approval trails, its own submission profile
must name the exact change assurance record IDs in `approvalRecords`.

## Run the acceptance test

Run `make modules`, then `make consumer-acceptance`. `PACKAGE_CONSUMER`, `PANDOC`,
`ENGINEERING_ASSURANCE` and `MMDR` name the programs.

For each impact level the OT test installs this checkout's security module into
an isolated IX home, selects the shipped source profile, evaluates the shipped
SP 800-53 set, generates the submission in a scratch repository, exports it to
DOCX and checks these witnesses:

| Baseline | Selected | Added | Removed | Selected enhancement |
|---|---|---|---|---|
| Low | `PE-12`; excludes `PE-17`, `PE-18`, `PE-22` and `SC-10` | `AU-4(1)` | | `AU-4(1)` |
| Moderate | `PE-12`, `PE-17`, `PE-22`; excludes `PE-18` and `SC-10` | `PE-22`, `AU-4(1)` | `SC-10` | `AU-4(1)` |
| High | `PE-12`, `PE-17`, `PE-18`, `PE-22`; excludes `SC-10` | `PE-22`, `AU-4(1)` | `SC-10` | `AU-4(1)` |

Each export must also show `PM-1` as an organization-scope control, include
the client gaps for physical and environmental protection and program
management, and show the mapped software evidence for SA, CM, SI and SR.
