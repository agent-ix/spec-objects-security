# Submission package tests

These tests make the submission packages of this module with the package consumer: the
program that evaluates the source profile of a repository, writes the documents of a
submission package and exports them (FR-070). `make test` does not run them.

## Run the tests

```sh
make modules
make consumer-acceptance PACKAGE_CONSUMER=/absolute/path/to/the/consumer
```

The consumer must be version 0.2.0 or later. The NIS2, CRA and NERC CIP profiles need a
consumer with the document kind `exposure-report`, which entered at v0.2.0-23: v0.2.0 refuses
to load them, and the version check, which reads only `major.minor.patch`, does not catch it.
The DOCX export needs Pandoc, Engineering
Assurance and the Mermaid converter `mmdr`. They are found on the `PATH`, or named by
`PANDOC`, `ENGINEERING_ASSURANCE` and `MMDR`; the file that `MMDR` names must be called
`mmdr`. `QUOIN` and `QUIRE` can name
other programs than the ones that `make modules` installs. Every module is installed in an
empty home, so your own modules stay as they are.

The example repositories have no evidence. Generation and export of their packages exit 1,
and the tests compare the gaps.

| Test | Criteria |
|---|---|
| `package_consumer`: CSF 2.0 | FR-034-AC-4 |
| `package_consumer`: SSDF 1.1 | FR-036-AC-4, FR-036-AC-6 |
| `package_consumer`: CISA attestation form | FR-038-AC-5 |
| `package_consumer`: class obligations | FR-030-AC-8 |
| `submissions`: document kinds of three profiles | FR-034-AC-2, FR-036-AC-2, FR-036-AC-6, FR-038-AC-2 |
| `nis2` | FR-043-AC-2, FR-043-AC-4 |
| `nerc_cip` | FR-049-AC-2, FR-049-AC-3 |
| `plat2377_profiles`: three reader profiles, CRA and NIS2 | FR-041-AC-4, FR-043-AC-4, FR-052-AC-5 |
| `clauses`: discharge | FR-058-AC-2 |
| `cmmc`: the package of an example repository | FR-069-AC-6 |
| `cmmc`: what closes a practice | FR-069-AC-7 |

## Record of runs

The last complete run: `make modules` and `make consumer-acceptance` on 2026-12-23, at commit
`18e76dd530b261ac650c95b20e625327c8d98b6b` of this repository, on Linux x86_64. It exited 0,
all 13 ignored tests passed and the tree stayed clean. The versions were: package consumer
0.2.0-89, Quire 0.59.0 (engine 0.73.1), Pandoc 3.14, Engineering Assurance 0.20.0 and `mmdr`
0.3.1.

| Suite | Test | Result |
|---|---|---|
| `clauses` | `discharge_accepts_declared_kind_and_refuses_wrong_kind` | ok |
| `cmmc` | `no_test_run_and_no_scan_alone_closes_a_practice` | ok |
| `cmmc` | `the_package_shows_a_covered_an_open_and_a_not_applicable_practice` | ok |
| `nerc_cip` | `utility_consumer_exports_applicability_and_missing_evidence` | ok |
| `nis2` | `declared_nis2_repository_exports_applicability_and_gaps` | ok |
| `package_consumer` | `class_obligations_follow_the_component_requirements_relation` | ok |
| `package_consumer` | `a_cisa_package_shows_the_missing_provenance_and_signature` | ok |
| `package_consumer` | `an_ssdf_package_shows_the_missing_verification_and_release_evidence` | ok |
| `package_consumer` | `a_csf_package_shows_the_missing_verification_evidence` | ok |
| `plat2377_profiles` | `example_repository_generation_reports_sections_applicability_and_gaps` | ok |
| `submissions` | `consumer_accepts_the_csf_profile_and_rejects_unknown_document_kinds` | ok |
| `submissions` | `consumer_accepts_the_cisa_profile_and_rejects_unknown_block_list_kinds` | ok |
| `submissions` | `consumer_accepts_the_ssdf_profile_and_rejects_unknown_block_list_kinds` | ok |

Whoever runs all of them again replaces this record with the same facts.

## Approval records

`CAR-1` in the SSDF and CISA profiles is an example of a record ID that is expected. It
does not say that an approval exists. For another record ID, copy the profile in a module of
your own, give it another `name`, and put your IDs in `approvalRecords`. Do not load two
modules that have a profile with the same name. Give the result of Engineering Assurance for
the record with `--approval-trail`. Without it, `DOS-APPR` reports the record as missing and
`DOS-PKG` shows that document as incomplete.
