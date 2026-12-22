---
id: FR-051
title: "Source clause packs carry versioned reporting obligations"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-040"
    type: extends
  - target: "ix://agent-ix/spec-objects-security/FR-043"
    type: extends
  - target: "ix://agent-ix/spec-objects-security/FR-049"
    type: extends
---
# FR-051: Source clause packs carry versioned reporting obligations

## Description

The source regulation pack SHALL carry the structured reporting obligations
next to the clause that imposes each duty. The pack's existing clause-set key
and the source clause's `id` identify the rule; a Quoin-owned project sidecar
does not duplicate its deadline, recipient or contents. This module defines
the source data and its versioned wire schema. The reporting-clock consumer
loads the raw installed source file using the module manifest and validates
the extension under its own contract; ordinary Quire clause evaluation is
unchanged.

## Behavior

- A clause set that carries reporting obligations SHALL declare
  `reportingObligationSchema: "quoin.reporting-packs/v1"`.
- A clause MAY carry a nonempty `reportingObligations` array. Each record
  SHALL name a nonempty `regime` key, exact nonempty `stage` key, tagged
  `deadline`, nonempty `recipient`, and nonempty `contents` array of original
  summaries. Optional nonempty `conditions`, `citations` and `note` SHALL
  preserve authored facts without adding reproduced legal text. All listed
  conditions apply together.
- The enclosing clause set's `authority`, `id` and `version`, together with
  the containing clause's `id`, SHALL be the stable source reference. NERC
  records SHALL also name the specific R4 part in `citations`.
- A deadline SHALL use one of the closed `ReportingDeadlineV1` forms:
  `aware_hours`, `determination_hours`, `fix_days`, `information_days`,
  `trust_aware_hours`, `after_notification_month`, `handled_month`,
  `on_request`, `no_deadline` or `cip_attempt_next_day`. Parameterized forms
  use positive integer hours or days.
- Regime and stage values SHALL remain data keys, not new Quoin or Rust enum
  members. Adding a source record that uses an existing deadline and condition
  form SHALL require no Quoin code change.
- For records selected together, `(regime, stage)` SHALL identify one rule.
  A consumer SHALL reject duplicate pairs across selected packs. The Stage
  text in Incident notices may repeat because a rule may generate repeated
  notices.
- The module SHALL place the CRA, NIS2 and CIP-008 reporting rules beside
  their source clauses in the declared CRA, NIS2 and NERC clause sets. The
  records SHALL preserve each source's conditions and timing inputs:
  awareness, available fix or mitigation, requested updates, trust-service
  status, ongoing incident at the ordinary NIS2 final due time, handling, and
  determination of reportability or a qualifying attempt.
- For NIS2 Article 23(4)(d), the ordinary final report due one month after
  notification SHALL apply only when the incident is not ongoing at that
  ordinary due time. When it is ongoing then, Article 23(4)(e) SHALL instead
  yield a progress report at that time and a final report within one month
  after handling.
- For CIP-008-6 R4, the initial report deadlines SHALL use the Incident's
  recorded `Determined at` instant. A reportable incident is due within one
  hour; a qualifying attempt is due by the end of the next calendar day.
  Because the source names a calendar day but no time zone, a consumer SHALL
  state its time basis and SHALL NOT attribute a UTC interpretation to the
  source. Updates under Part 4.3 are due within seven calendar days of each
  newly determined or changed Part 4.1 attribute.
- This module SHALL state citations and original summaries only. It SHALL NOT
  determine whether a regulation applies to a client, whether an incident
  meets a legal trigger, whether a report was filed, or whether a report is
  sufficient.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-051-AC-1 | Generated `ReportingObligationV1` and `ReportingDeadlineV1` schemas describe a sealed record with the required fields and exactly the supported tagged deadline variants; each variant declares its tag and positive parameter bounds. | Test and generated-schema inspection |
| FR-051-AC-2 | CRA records are attached to the exact `eu/cra-2024-2847@2024-11-20` clauses and include Article 14 stages, recipients, contents, timing and conditions from the cited paragraphs. | Test and inspection |
| FR-051-AC-3 | NIS2 records are attached to `eu/nis2-2024-2690@2024-10-17` clauses `23.4(a)`–`23.4(e)`; the ordinary final report and ongoing progress/after-handling reports are mutually exclusive at the ordinary due time. | Test and inspection |
| FR-051-AC-4 | CIP-008 records are attached to `nerc/cip-software@2026-12-21` clause `CIP-008-6-R4` and cite Parts 4.1, 4.2 and 4.3 as applicable; reportable and attempt initial deadlines start at `Determined at`, and each new or changed attribute creates its own seven-day update deadline. | Test and inspection |
| FR-051-AC-5 | Each reporting record has one source-clause identity, nonempty recipients and contents, and no duplicate `(regime, stage)` pair exists in the module's current reporting records. | Test |
| FR-051-AC-6 | A non-reporting source clause set remains valid without a reporting extension marker, and Quire's existing clause evaluation of the supported packs remains unchanged. | Test |

## Dependencies

- [FR-040](./FR-040-cra-clause-set.md), [FR-043](./FR-043-nis2-risk-management-and-reporting.md) and [FR-049](./FR-049-nerc-cip-software-evidence.md) own the source clause sets.
- [Quoin FR-262](ix://agent-ix/quoin/FR-262) owns deadline calculation and incident inputs; PLAT-2423 owns installed-pack discovery and raw extension consumption.
- [Quoin FR-262](ix://agent-ix/quoin/FR-262) and PLAT-2497 own the versioned Incident producer contract and fixture.

## Sources

- Regulation (EU) 2024/2847, Article 14:
  <https://eur-lex.europa.eu/eli/reg/2024/2847/oj/eng>
- Directive (EU) 2022/2555, Article 23:
  <https://eur-lex.europa.eu/eli/dir/2022/2555/oj?locale=en>
- NERC CIP-008-6, Requirement R4:
  <https://prod.nerc.com/standards/reliability-standards/cip/cip-008-6>
