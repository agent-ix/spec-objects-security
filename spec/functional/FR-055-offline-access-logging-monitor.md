---
id: FR-055
title: "A QSL rule checks access logs as an offline monitor"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-054"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-security/FR-023"
    type: "depends_on"
  - target: "ix://agent-ix/filament-spec-language/FR-283"
    type: "depends_on"
  - target: "ix://agent-ix/filament-spec-language/FR-285"
    type: "depends_on"
  - target: "ix://agent-ix/filament-spec-language/FR-286"
    type: "depends_on"
  - target: "ix://agent-ix/filament-spec-language/FR-328"
    type: "depends_on"
  - target: "ix://agent-ix/filament-spec-language/FR-330"
    type: "depends_on"
  - target: "ix://agent-ix/filament-spec-language/FR-860"
    type: "depends_on"
  - target: "ix://agent-ix/filament-driver/FR-025"
    type: "depends_on"
---
# FR-055: A QSL rule checks access logs as an offline monitor

## Description

This requirement defines the QSL rule source, its sample contract, and the
offline dispositions for access logging. The module-package obligation is in
[FR-005](./FR-005-executable-skeletons.md); this requirement defines evaluation
and verdict behavior.

## Inputs

- `AccessObservation` samples in trace-position order. `kind` is the closed
  `AccessKind` vocabulary (`access`, `audit`, `window_close`). `actor`, `item`
  and `action` are optional strings, required on `access` and `audit` samples
  and absent on `window_close`. `classification` is an optional
  `RegulatedDataCategory` from
  [FR-023](./FR-023-regulated-data-categories-on-data-classification.md),
  required on `access` and `audit` samples and absent on `window_close`.
- A `watch_categories` set parameter with zero or more
  `RegulatedDataCategory` values, defaulting to `{health}` when the caller
  supplies none.
- For `access` and `audit`, each sample's classification is one category
  authored in the regulated categories of the `data_classification` linked
  from the sampled asset. A sample is emitted once for each authored category
  when the asset has several. Confidentiality `level`
  values (`public`, `internal`, `confidential`, `restricted`, `unknown`) are a
  separate axis and SHALL NOT be treated as regulated categories.

## Outputs

- FR-283 `MonitorOutcome` records, one per selected clause, with `Tested`,
  `Violated` or `Pending` disposition as the trace decides.
- For the driver path, FR-644 `filament.monitor-event/1` lines and one
  `filament.monitor-summary/1` whose per-clause `category`, `settled` and
  `disposition` are authoritative. Exit 0 alone does not mean success because
  pending also exits 0 under FR-285.

## Behavior

- The FSL offline `Monitor` SHALL evaluate the QSL source over `Samples`, with
  a record-trace-subject clause and the
  `filament.temporal.infinite-trace/v1` profile for the finite,
  position-counted prefix.
- The QSL rule SHALL use per-activation captures for actor and item, as
  specified by FR-860.
- The QSL rule SHALL check each `window_close` as a safety condition: a
  matching audit after the captured access and before that close must already
  exist.
- When a close occurs without that match, the FSL offline `Monitor` SHALL
  report a violation at the access activation, with `decisive.position` equal
  to the close position.
- When a prefix ends without a close or matching audit, the FSL offline
  `Monitor` SHALL report pending, never passing evidence.
- FR-328 supplies these finite-prefix dispositions; FR-860-AC-3 supplies the
  per-activation capture semantics. The verification witness SHALL exercise a
  matched access, a close without a match, and an unmatched access with no
  close under this profile.
- For each `access` sample whose `classification` belongs to the watched set,
  the QSL rule SHALL capture its actor and item at that activation.
- For each captured access, the QSL rule SHALL require a later `audit` sample
  with both captured values equal before the next `window_close`.
- An audit before the access, with another actor, or with another item SHALL
  NOT satisfy the obligation.
- The QSL rule SHALL create the obligation for every action on a watched
  category, including a `write` action.
- An access whose regulated category is not in the watched set SHALL create no
  obligation. Under the default set, `financial` is unwatched; `internal` is
  not a member of `RegulatedDataCategory` and SHALL NOT be used as a category
  fixture.
- An unknown `kind` SHALL fail typed sample admission before a passing record
  can be emitted.
- The offline CLI acceptance check SHALL reject the entire run if any
  `filament.monitor-event/1` has `clause: null` and a refusal disposition, even
  if a later summary reports a successful clause; FR-644 continues after a
  refused stream record.
- For the FR-283 outcome, `Tested` maps to category `success`, exit 0;
  `Violated` maps to `violation`, exit 10; and `Pending` maps to `pending`,
  exit 0 and SHALL NOT be represented as passing evidence. Refusal and other
  categories retain their FR-285 mapping.
- The current CLI is the separate FR-644/driver interface:
  `fsl monitor request.json --input observations.jsonl --format json`.
  `request.json` is a `native-monitor/1` request; each JSONL line is a record
  or an end record `{"end": true}`. The canonical JSONL records for the
  positive example are:

  ```jsonl
  {"observation":{"sample":{"kind":"access","actor":"u1","item":"r1","action":"write","classification":"health"}}}
  {"observation":{"sample":{"kind":"audit","actor":"u1","item":"r1","action":"write","classification":"health"}}}
  {"observation":{"sample":{"kind":"window_close"}}}
  {"end":true}
  ```
  Its output is a sequence of event documents followed by a summary, not the
  FR-283 outcome envelope. A CLI success fixture SHALL require
  `summary.clauses[i].settled == true` and
  `summary.clauses[i].category == "success"`; a pending fixture SHALL require
  `settled == false` and category `pending`. A refusal event invalidates that
  fixture regardless of the process exit code. This is the current driver
  contract; the former `quire monitor` name and `quire.monitor-trace/1` label
  are stale. FR-283's Document trace profile, when used by a library caller,
  is `filament.monitor-trace/1` and is not the FR-644 request or event wire.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-055-AC-1 | Under FR-283's `Samples` trace and infinite-trace profile, a watched health write access at position 0, a later matching audit at position 1 and `window_close` at position 2 yields a `Tested` record, category `success`, exit 0; a prior audit, wrong actor or wrong item leaves the access unmatched. | Test |
| FR-055-AC-2 | A watched health access followed by `window_close` without a matching audit yields `Violated`, category `violation`, exit 10; this also holds when the only audit has the wrong actor or item or when the only matching audit precedes the access. The record's activation `position` identifies the access and its `decisive.position` identifies the close that made the violation observable. | Test |
| FR-055-AC-3 | A watched access followed by end of finite prefix without a matching audit or `window_close` yields `Pending`, category `pending`, exit 0, and no `Tested` record. | Test |
| FR-055-AC-4 | With default watch set `{health}`, a financial access with matching audit followed by `window_close` yields `Inactive`, category `success`; with `watch_categories: [financial]`, that same trace yields `Tested`, category `success`. The test does not encode `internal` as a category because it is a confidentiality level, not a regulated-data category. | Test |
| FR-055-AC-5 | A sample whose `kind` is outside the closed vocabulary is refused during admission. In a CLI stream with valid records before and after that malformed sample, the output may contain a refusal event and later clause status, but the run is rejected as evidence and cannot be accepted as a pass. | Test |
| FR-055-AC-6 | `fsl monitor request.json --input observations.jsonl --format json` emits `filament.monitor-event/1` lines and one `filament.monitor-summary/1`; success requires each relevant summary clause to be settled with category `success`, while pending requires unsettled status and category `pending`. Exit 0 by itself does not distinguish them. | Test |
| FR-055-AC-7 | The QSL `Monitor` `Samples` path and the FR-644 CLI path are treated as distinct wire contracts: a CLI event/summary is not accepted as an FR-283 outcome document or as a `Tested` `MonitorRecord`. | Inspection |

## Dependencies

- **Upstream**: [FR-054](./FR-054-audit-event-records-access.md),
  [FR-023](./FR-023-regulated-data-categories-on-data-classification.md),
  [FSL FR-283](ix://agent-ix/filament-spec-language/FR-283),
  [FSL FR-285](ix://agent-ix/filament-spec-language/FR-285),
  [FSL FR-286](ix://agent-ix/filament-spec-language/FR-286),
  [FSL FR-328](ix://agent-ix/filament-spec-language/FR-328),
  [FSL FR-330](ix://agent-ix/filament-spec-language/FR-330),
  [FSL FR-860](ix://agent-ix/filament-spec-language/FR-860),
  [filament-driver FR-025](ix://agent-ix/filament-driver/FR-025)
- **Downstream**: PLAT-1557 evidence ingestion depends on FR-283 record
  dispositions and SHALL separately adapt any FR-644 CLI summary; its
  currently named `quire-outcome/1` expectation is not a wire alias for the
  driver event/summary format.
