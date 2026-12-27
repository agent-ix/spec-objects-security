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
and the source clause's `id` identify the rule; a consumer-owned sidecar does
not duplicate its deadline, recipient or contents. This module defines
the source data and its versioned wire schema. The reporting-clock consumer
loads the raw installed source file using the module manifest and validates
the extension under its own contract; ordinary clause evaluation is
unchanged.

## Behavior

- A clause set that carries reporting obligations SHALL declare
  `reportingObligationSchema: "reporting-packs/v1"`.
- A clause MAY carry a nonempty `reportingObligations` array. Each record
  SHALL name a nonempty `regime` key, exact nonempty `stage` key, tagged
  `deadline`, nonempty `recipient`, nonempty `recipientKinds`, and nonempty
  `contents` array of original summaries. Optional nonempty `conditions`, `citations` and `note` SHALL
  preserve authored facts without adding reproduced legal text. Notes SHALL
  retain legal qualifications such as `without undue delay`, applicable-only
  contents, recipients that succeed a named organization, and legal exceptions
  without asking the clock to decide them. All listed conditions apply
  together.
- `recipientKinds` SHALL name, without repetition, the kinds of notice that can
  answer the obligation: `authority`, `regulator`, `customer`, `supplier` or
  `other`, as the `Kind` column of an incident notice writes them (FR-007 of
  `spec-objects-operational`). `internal` is not in the list: a report that a
  law asks for goes to somebody outside the organization. A consumer SHALL NOT
  count a notice of another kind as the report, whatever its stage. The kind
  does not prove who received the notice: `recipient` stays the text that a
  person compares.
- A source that names several recipients, each owed its own notice, SHALL
  have one stage for each recipient, so that a notice to one does not answer
  the duty to another. CIP-008-6 R4 therefore has separate stages for E-ISAC
  and for NCCIC in its initial and update rules of both regimes. The NCCIC
  records' note SHALL say that they apply only to an entity subject to United
  States jurisdiction; the pack does not decide that.
- The enclosing clause set's `authority`, `id` and `version`, together with
  the containing clause's `id`, SHALL be the stable source reference. NERC
  records SHALL also name the specific R4 part in `citations`.
- A deadline SHALL use one of the closed `ReportingDeadlineV1` forms:
  `aware_hours`, `aware_days`, `determination_hours`,
  `determination_hours_within_awareness`, `fix_days`, `information_days`,
  `trust_aware_hours`, `after_report_hours`, `after_report_months`,
  `handled_month`, `on_request`, `no_deadline` or `cip_attempt_next_day`. Parameterized forms use positive integer hours,
  days or months.
- `determination_hours_within_awareness` SHALL carry `hours` and
  `awareHours`. The report is due `hours` after the determination and not
  later than `awareHours` after awareness. When the determination itself is
  later than `awareHours` after awareness, only the first limit applies.
- `after_report_hours` and `after_report_months` SHALL carry the exact
  `stage` of an earlier report of the same regime and an `occurrence`,
  `first` or `latest`. The deadline counts from the instant at which that
  report was sent, so a report sent late moves the next deadline. A stage
  MAY name itself with `latest` when a report recurs; the last report sent
  then starts the period of the next one.
- The month of CRA Article 14(4)(c) and of NIS2 Article 23(4)(d) and (e) SHALL
  be `after_report_months` from the first report of the regime's notification
  stage. Only a notification that was sent starts it: neither the early
  warning nor a time without a report does.
- When a source sets a period without naming the event that starts it, or
  requires a report without a period, the source record's note SHALL say so.
  A period without a named start SHALL NOT use a start event that the note
  presents as the source's own.
- An older consumer of `reporting-packs/v1` refuses a record with a form or a
  member that it does not know. A pack that uses a new form or member SHALL
  therefore state in its README what needs an updated consumer.
- Regime and stage values SHALL remain data keys, not new Rust enum members.
  Adding a source record that uses an existing deadline and condition form
  SHALL require no consumer code change.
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
- For the NIS2 24-hour trust-provider deadline, the shorter maximum SHALL
  apply only when the significant incident impacts provision of the provider's
  trust services. Provider status by itself is not that trigger.
- NIS2 Article 23(1) SHALL have a `no_deadline` rule of kind `customer` on
  clause `23.1` for the notice to service recipients, with the "where
  appropriate" and "without undue delay" qualifications in its note.
- CRA Article 14(8) SHALL preserve the prompt notice duty to impacted users;
  extending notice to all users is conditional on appropriateness.
- The deadline variants SHALL encode outer timing limits. Where the source
  also requires action without undue delay, the source record's note SHALL
  retain that promptness qualification so the clock does not treat the outer
  limit as the full compliance condition. Conditions on individual contents
  or updates SHALL remain explicit in the source record.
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
| FR-051-AC-1 | Generated `ReportingObligationV1` and `ReportingDeadlineV1` schemas describe a sealed record with required fields and exactly the supported tagged deadline variants; tests assert exact tags, required parameters, sealing and positive parameter bounds. | Test |
| FR-051-AC-2 | CRA records are attached to the exact `eu/cra-2024-2847@2024-11-20-data2` clauses and preserve Article 14 recipients, prompt timing qualifications, contents, timing and conditions from the cited paragraphs. | Test and inspection |
| FR-051-AC-3 | NIS2 records are attached to `eu/nis2-2024-2690@2024-10-17-data2` clauses `23.1` (recipient notice) and `23.4(a)`–`23.4(e)`; applicable-only early-warning contents, prompt reporting, the trust-service impact trigger, and mutually exclusive ongoing/non-ongoing final-report paths are preserved. | Test and inspection |
| FR-051-AC-4 | CIP-008 records are attached to `nerc/cip-software@2026-12-23-data2` clause `CIP-008-6-R4`, cite Parts 4.1, 4.2 and 4.3 as applicable, give E-ISAC and NCCIC one stage each with the United States condition in the NCCIC note, preserve successors and the legal exception, and give initial and per-attribute updates the required Part 4.1 contents. | Test and inspection |
| FR-051-AC-5 | Each reporting record has one nonempty source-clause identity, nonempty recipients and nonblank contents, and no duplicate `(regime, stage)` pair exists in the module's current reporting records. | Test |
| FR-051-AC-6 | Clause outcomes for the extended CRA, NIS2 and CIP-008 packs match outcomes for markerless copies with the reporting extension removed; a markerless source pack loads and evaluates. | Test |
| FR-051-AC-7 | The schemas of `aware_days`, `determination_hours_within_awareness`, `after_report_hours` and `after_report_months` accept a complete record and refuse a missing parameter, a zero, an unknown `occurrence` and an extra member. | Test |
| FR-051-AC-8 | `ReportingObligationV1` requires `recipientKinds` and refuses an empty list, a repeated kind, `internal` and an unknown kind. Each CRA, NIS2 and CIP-008 record that names a CSIRT, ENISA, an authority or E-ISAC lists exactly `authority` and `regulator`; the notices to CRA users and to NIS2 service recipients list exactly `customer`. | Test |
| FR-051-AC-9 | The CRA final report on a severe incident and the NIS2 final and progress reports count one month from the first report of their regime's notification stage, and no record uses `after_notification_month`. | Test |

## Dependencies

- [FR-040](./FR-040-cra-clause-set.md), [FR-043](./FR-043-nis2-risk-management-and-reporting.md) and [FR-049](./FR-049-nerc-cip-software-evidence.md) own the source clause sets.
- The deadline-calculation consumer owns rule evaluation and incident inputs; PLAT-2423 owns installed-pack discovery and raw extension consumption.
- PLAT-2497 owns the versioned Incident producer contract and fixture.

## Sources

- Regulation (EU) 2024/2847, Article 14:
  <https://eur-lex.europa.eu/eli/reg/2024/2847/oj/eng>
- Directive (EU) 2022/2555, Article 23:
  <https://eur-lex.europa.eu/eli/dir/2022/2555/oj?locale=en>
- NERC CIP-008-6, Requirement R4:
  <https://prod.nerc.com/standards/reliability-standards/cip/cip-008-6>
