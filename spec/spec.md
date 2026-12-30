---
type: master-requirements
name: spec-objects-security
org: agent-ix
component_type: filament-object-module
implementation_language: typespec
tags:
  - security
  - identity
  - filament-module
standards_alignment:
  - iso-iec-ieee-29148
security_critical: true
---
# Master Requirements Specification

## Purpose

This document specifies the requirements for `spec-objects-security`, a Filament object module that contributes tier-2 security and identity ObjectTypes to filament-core. Security and identity specs need extractable graph entities for threats, controls, risks, vulnerabilities, anomalies, auth flows, secrets, and policies, and this module makes those concepts first-class, queryable objects rather than free prose so that implementers, reviewers, and agent generators share one authoritative definition of the domain.

## Scope

### In Scope

- The Module manifest this package publishes.
- The 39 tier-2 ObjectTypes the module contributes, covering threats/controls, anomalies, and authentication/authorization. Identity is included per ADR. Revisit this scope if identity grows past roughly 12 types.
- Namespaced data classification characteristics and explicit reclassification decisions. Reclassification includes typed links to the source and result classes, endpoint coverage checks, and path families for those links ([FR-046](./functional/FR-046-field-classification-characteristics.md) and [FR-047](./functional/FR-047-evidenced-reclassification.md)).
- A typed `vulnerability_management_plan` artifact type for recording a product's person-authored vulnerability intake, coordination, corrective-action, and communication process ([US-002](./usecase/US-002-vulnerability-management-plan.md), [FR-031](./functional/FR-031-vulnerability-management-plan-archetype.md)).
- Person-authored vulnerability lifecycle status, disposition, dates, and links to SOUP and anomaly objects ([FR-032](./functional/FR-032-vulnerability-lifecycle.md)).
- Person-authored DPIA records linked to processing activities and data-flow model elements ([FR-048](./functional/FR-048-dpia-record.md)).
- Audit findings that record the evidence read, and optionally the audit question, verdict and missing evidence ([FR-072](./functional/FR-072-audit-finding-record.md)).
- Records of asset categorisation, security zones and conduits, party responsibilities ([FR-074](./functional/FR-074-zones-categorisation-and-responsibilities.md)), patch sources, evaluations and decisions, and vulnerability assessments ([FR-075](./functional/FR-075-patch-evaluation-and-vulnerability-assessment.md)).
- The software versions an asset runs ([FR-076](./functional/FR-076-asset-runs-software.md)) and the one unit that owns a control ([FR-077](./functional/FR-077-control-owning-unit.md)).
- Controls and risks about records of other modules ([FR-078](./functional/FR-078-control-and-risk-name-any-assessable-record.md)), and links to their policies and controls ([FR-079](./functional/FR-079-control-and-finding-name-general-policies-and-controls.md)).
- Threats to, and threat models of, records of other modules, whose crossings of a trust boundary those modules check under the checks of this one ([FR-084](./functional/FR-084-threats-name-links-between-systems.md)).
- A rejected, expired or not-yet-valid control treats no risk and no threat ([FR-080](./functional/FR-080-control-not-in-force-treats-nothing.md)).
- Cedar authorization policy declarations that reference repository-owned policy and schema files, or state that they are planned ([FR-054](./functional/FR-054-authorization-policy-artifact.md), [NFR-006](./non-functional/NFR-006-authorization-policies-reference-source.md)).
- Four JSON contracts for run-time monitoring: a numbered event over the access-logging observation and the result of a monitoring session with what it covered ([FR-061](./functional/FR-061-monitor-events-and-session-result.md)), a numbered event over a write to a data sink ([FR-063](./functional/FR-063-numbered-sink-event.md)), and a numbered event over a reading ([FR-067](./functional/FR-067-numbered-reading-event.md)). A Rust crate exports them ([FR-062](./functional/FR-062-monitoring-contracts-crate.md)).
- A Rust crate that generates a run-time monitor rule from a declared flow rule about data sinks ([FR-064](./functional/FR-064-monitor-rule-from-flow-rule.md)).
- The templates, schemas, and grammars the module ships for those object types.
- The source profiles under `profiles/` (a named list of clause-set keys plus an applicability context) and the default profiles built only from publishable clause sets.
- The scope of each clause set: what it holds of its source, what it leaves out and whether that was compared ([FR-065](./functional/FR-065-clause-pack-scope.md)).
- Submission profiles whose sections on incidents show the recorded incidents ([FR-066](./functional/FR-066-submission-profiles-show-incidents.md)).
- A Rust crate for clause pack tests ([FR-083](./functional/FR-083-clause-pack-test-support-crate.md)).
- Checks of the module with the programs that use it ([FR-070](./functional/FR-070-checks-with-the-programs-that-use-the-module.md)).
- NERC CIP clause sets that ask for the impact rating of a system ([FR-049](./functional/FR-049-nerc-cip-software-evidence.md), [FR-071](./functional/FR-071-nerc-cip-access-logging-set.md)).
- One published format for a list of audit questions ([FR-073](./functional/FR-073-audit-question-list.md)).
- The semantic-module contract (issue #13): a TypeSpec source importing
  `@agent-ix/semantic-core`, the emitted JSON Schema per object type
  shipped under `spec_objects_security/schemas/`, the manifest `semantic`
  block with reference-form `data_schema`, the templates rewritten as
  executable typed fixtures with negative counterparts, and the
  security-safety rules the schemas encode (no embedded material, closed
  graded vocabularies, no granting default).

### Out of Scope

- The implementation of the service that activates the module manifest.
- Deployment topology and infrastructure, which live in the operating environment rather than this specification.
- Generated-language fixtures for the security types: the Rust, TypeScript and
  Python backends are `agent-ix/filament-core-data#21`, `#22` and `#23` over
  the TypeSpec frontend `agent-ix/filament-core-data#19`, and they are
  published only behind the promotion gate (`agent-ix/quoin#290`); the
  semantic-core language packages are `agent-ix/filament-core-data#11`. None is
  produced or faked here.
- Changes to `traceability` and `allowed_links` outside the declarations
  specified by the module's functional requirements.
  [FR-007](./functional/FR-007-control-mitigates-safety-objects.md) adds `hazard`
  and `failure_mode` to `control.allowed_links.mitigates`.
  In `agent-ix/spec-objects-safety`, the
  `hazard-has-mitigation` and `failure-mode-has-mitigation` relations are
  declared in its own manifest, and the shared element is the verb `mitigates`,
  owned by `spec-artifacts-iso` FR-004.
- Making `FR` and `NFR` documents able to declare `mitigates`. That belongs to
  `spec-artifacts-iso` and is not made here.
- Reconciling this module's `Severity` and `Likelihood` vocabularies with
  `agent-ix/spec-objects-safety`'s `hazard-severity` and `hazard-likelihood`
  lint columns. The names collide and the member sets are disjoint; a shared
  grading vocabulary is a decision for the two modules' common owner, and
  nothing here depends on the other module's members.
- Holding a copy of the module-manifest schema. The schema is owned by
  `filament-core-data`; this repository commits no copy of it. The manifest is
  checked by the engines that apply it when they read a module (FR-003-AC-7):
  `quire validate --module` refuses an unknown top-level key and, since Quire
  CLI 0.57.0, an unknown `semantic.*` key, each by name, and `quoin module
  install` refuses bad `semantic.*`.
  (Amended 2026-12-22: the check by activation was retired with FR-001-AC-2.)
- Extraction of the declared-but-not-yet-extracted keys (`severity`,
  `likelihood`, `impact`, `status`, `level`, `trust_level`,
  `stride_category`, `effectiveness`, `lifecycle`, `material_ref`, and the
  cross-reference lists) from Markdown. `agent-ix/quoin#335` owns the mapping
  question and the extractor is `agent-ix/quire-rs` once a mapping is
  published, but that ticket's body scopes itself to the ten
  `spec-objects-business` keys and names none of this module's — so these keys
  are disclaimed here and claimed nowhere yet, which is recorded rather than
  assumed away. The schemas declare them as optional so the engine can fill
  them without a schema change, and eight of them carry an item rule over
  `fields` that enforces the obligation today.
- Widening the typed-table constraint reader. `pattern` is in semantic-core's
  closed `ConstraintKeyword` set but the reader of the pinned Quire CLI rejects it
  (`agent-ix/quire-rs#397`), and a multi-valued `enumValues` is either split
  into bogus keywords or silently truncated to its first member
  (`agent-ix/quire-rs#401`, filed by this ticket). Neither is worked around by
  inventing a cell form here; the closed vocabularies live in emitted enum
  schemas instead, and FR-005 says why.
- Naming what a module load refused: `agent-ix/quire-rs#221` (an unknown
  manifest key empties the model silently) and `agent-ix/quire-rs#394`.
  FR-003-AC-6's "naming the key or the path" half is blocked on them and is
  carried as an explicit expected failure.
- Editing any corpus repository or vendored fixture; the legacy-form sweep
  and corpus promotion (`agent-ix/quoin#291`).
- Hosting the semantic-core schema bundle. Every module schema `$ref`s
  `https://schemas.agent-ix.org/semantic-core/<declared version>/<Model>.json`, and nothing
  in this repository serves that host; a consumer resolves it from the
  `@agent-ix/semantic-core` package, and publishing the bundle is
  `agent-ix/filament-core-data#11`. The module's own tests resolve every such
  reference against the installed package rather than over the network, and
  say so.
- Runtime security enforcement: nothing here authenticates, authorizes, or
  encrypts anything. The module declares the vocabulary a specification uses
  to describe those mechanisms.


## System Overview

### System Description

`spec-objects-security` is a data-only npm package: a hand-written manifest, JSON Schemas emitted from TypeSpec on `@agent-ix/semantic-core`, authoring templates, clause sets and source profiles. The npm package ships no runtime code. Beside it, the repository holds two Rust crates for run-time monitoring, which other repositories use from a revision of it (FR-062 and FR-064), and a Rust crate for clause pack tests (FR-083). The module is consumed as a Filament Module: Quoin installs it into the module registry of a user, and Quoin and Quire then read the declared object types and artifact types from it.

### Intended Users

The Filament platform, its spec authors, and its agent CLI generators (minijinja-cli), which rely on the module's contributions to author and validate security and identity artifacts.

## Requirements Architecture

The specification is organized into the standard requirement classes, each in its own directory:

- `stakeholder/` — StR-XXX stakeholder requirements.
- `functional/` — FR-XXX functional requirements.
- `integration/` — IT-XXX integration tests.
- `usecase/` — US-XXX user stories.

FR-001 publishes the manifest; FR-002 emits the
schemas; FR-003 declares the semantic contract in the manifest; FR-004 fixes
each type's role-distinct schema; FR-005 makes the templates executable
fixtures; FR-006 encodes the module's security rules into those schemas.
FR-031 defines the vulnerability-management plan artifact type; FR-032 defines
person-authored vulnerability lifecycle facts and graph links.
[FR-046](./functional/FR-046-field-classification-characteristics.md) defines
namespaced classification characteristics.
[FR-047](./functional/FR-047-evidenced-reclassification.md) defines explicit
classification changes and their supporting evidence.
FR-054 defines the authorization-policy artifact and its references to Cedar
policy and schema files. NFR-006 keeps those source files outside the module.
Integration tests in
`integration/` verify the Quoin-install boundary and the use beside the governance module; the other
external boundary, the Quire engine (loader, extraction, record surface), has
no IT artifact of its own — the FR-003, FR-005 and FR-006 test harness is this
module's Quire contract test, and the Quire CLI is the one that the Makefile
pins (FR-005 Inputs).

The tests are Rust (`cargo test`, a test-only package that is never published) and observe the module through the Quire CLI and Quoin: strict validation of the corpus in `tests/fixtures/valid/` and of the invalid cases beside it, `quire extract --semantic`, `quire clauses evaluate`, `quire publish-check` and `quoin module install` in an empty home (IT-002). The tests of the submission packages need one more program, the package consumer that `PACKAGE_CONSUMER` names; `make consumer-acceptance` runs them. A criterion marked `Test` whose former pytest read the manifest, an emitted schema or a hand-built record directly, rather than an authored document through Quire, is verified by inspection of that file from 2026-12-20, when the Python tooling was removed.

## References

- ISO/IEC/IEEE 29148 — Requirements engineering.
- `agent-ix/filament-core-data` — owner of the module-manifest schema.
- The component's source repository and README.
- `agent-ix/filament-core-data` FR-031..FR-034 (semantic-core grammar,
  scalars, JSON Schema projection, lowering) and ADR-0005 (TypeSpec source).
- `agent-ix/quoin` FR-070..FR-075 (semantic-module contract, mappings,
  `data_schema`, legacy forms, package manifests).
- `agent-ix/quire-rs` FR-069..FR-072 (contract at load, typed Properties,
  clauses and operations, extraction surface).
- `agent-ix/spec-objects-business#4`, the reference migration this module follows.
