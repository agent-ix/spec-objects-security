---
id: FR-070
title: "The module is tested with the programs that use it"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-003"
    type: "extends"
  - target: "ix://agent-ix/spec-objects-security/FR-055"
    type: "references"
  - target: "ix://agent-ix/spec-objects-security/FR-034"
    type: "references"
---
# FR-070: The module is tested with the programs that use it

## Description

A person who uses this module runs four other programs with it: Quire, Quoin, `fsl` for the
run-time rules, and the package consumer. The package consumer is the program that reads a
submission profile, evaluates the source profile of a repository and writes the submission
package. A rule that no program ran, or a command in the README that does not exist, can
pass a check of the files alone.

## Behavior

- `make modules` SHALL install the pinned Quire and Quoin, and the clause sets of the US health-law pack at a pinned commit (FR-021).
- `make test` SHALL run the suites that evaluate the monitor rules (FR-055 and FR-064) with the
  `fsl` that `FSL_BIN` names, or with the `fsl` on the `PATH`.
- If there is no `fsl`, then `make test` SHALL stop with an error that names `FSL_BIN`, before it
  runs a test.
- The CI workflow SHALL install `fsl` before it runs `make test`, so that CI evaluates the monitor
  rules. A CI run of `cargo test` alone would leave out those suites and pass.
- `make consumer-acceptance` SHALL run every ignored test of this repository. Those are the tests
  that need the package consumer, which `PACKAGE_CONSUMER` names. They also need Pandoc,
  Engineering Assurance and the Mermaid converter `mmdr` for the DOCX export; `PANDOC`,
  `ENGINEERING_ASSURANCE` and `MMDR` name them.
- If one of these programs is missing, then `make consumer-acceptance` SHALL stop with an error that
  names its variable, before it runs a test.
- A test SHALL refuse a package consumer older than 0.2.0, and name the version that it found.
- The NIS2, CRA and NERC CIP submission profiles name the document kind `exposure-report`. They
  need a package consumer that has this kind. It entered at v0.2.0-23; v0.2.0 refuses to load
  these profiles. The version check above reads only `major.minor.patch`, so it does not refuse
  such a consumer.
- The README SHALL give commands that run as they are written, in the order of the README, in an
  empty home and an empty project. This applies to its sections "Install this module via npm" and
  "How this module is used". The commands install the module and check a first record.
- The test of these commands SHALL read them from the README. It replaces only the name of the
  published package, by the package that `npm pack` makes from this checkout.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-070-AC-1 | `make test` calls `cargo test` with the feature `monitor-integration` and the named `fsl`. With an `FSL_BIN` that names no program it exits nonzero, names `FSL_BIN` and starts no test. | Test |
| FR-070-AC-2 | `make consumer-acceptance` calls `cargo test` for the ignored tests. For each of `PACKAGE_CONSUMER`, `PANDOC`, `ENGINEERING_ASSURANCE` and `MMDR` that names no program it exits nonzero, names that variable and starts no test. | Test |
| FR-070-AC-3 | The version check accepts 0.2.0, 0.2.0 with commits after it, and later versions. It refuses 0.1.9 and a text without a version. | Test |
| FR-070-AC-4 | In an empty home, each README command exits zero and none is reported as deprecated. Afterwards Quoin lists the module, and the README's `quire validate` accepts the first record and refuses it without its STRIDE category. | Test |
| FR-070-AC-5 | A README with an unknown command, with a module directory that holds no manifest, or with a deprecated command fails the check of FR-070-AC-4, and the failure names that command. The same check fails for a package without its skeletons, and for a module version that Quoin refuses. | Test |
| FR-070-AC-6 | In the CI workflow, a step runs `make test`, and an earlier step installs `fsl` and puts it on the `PATH`. | Test |

The network is needed for FR-070-AC-4: at its first use of the catalog, Quoin installs its default
modules. The global install of the Quire CLI from npm is not run.

## Dependencies

- **Upstream**: [FR-003](./FR-003-semantic-manifest-contract.md),
  [FR-034](./FR-034-nist-csf-submission-profile.md),
  [FR-055](./FR-055-offline-access-logging-monitor.md),
  [FR-064](./FR-064-monitor-rule-from-flow-rule.md)
- **Downstream**: none
