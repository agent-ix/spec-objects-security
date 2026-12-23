# Submission package tests

These tests make the submission packages of this module with the package consumer: the
program that evaluates the source profile of a repository, writes the documents of a
submission package and exports them (FR-070). `make test` does not run them.

## Run the tests

```sh
make modules
make consumer-acceptance PACKAGE_CONSUMER=/absolute/path/to/the/consumer
```

The consumer must be version 0.2.0 or later. The DOCX export needs Pandoc, Engineering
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

No complete run of the export tests is recorded yet. Whoever runs all of them records the run
here: the date, the commit of this repository, the versions of the package consumer, Quire,
Pandoc, Engineering Assurance and `mmdr`, the host system and the result of each test.

## Approval records

`CAR-1` in the SSDF and CISA profiles is an example of a record ID that is expected. It
does not say that an approval exists. For another record ID, copy the profile in a module of
your own, give it another `name`, and put your IDs in `approvalRecords`. Do not load two
modules that have a profile with the same name. Give the result of Engineering Assurance for
the record with `--approval-trail`. Without it, `DOS-APPR` reports the record as missing and
`DOS-PKG` shows that document as incomplete.
