---
id: FR-055
title: "A QSL rule checks access logs as an offline monitor"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-057"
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
  - target: "ix://agent-ix/filament-spec-language/FR-641"
    type: "depends_on"
  - target: "ix://agent-ix/filament-spec-language/FR-643"
    type: "depends_on"
  - target: "ix://agent-ix/filament-spec-language/FR-644"
    type: "depends_on"
  - target: "ix://agent-ix/filament-spec-language/FR-860"
    type: "depends_on"
  - target: "ix://agent-ix/filament-driver/FR-025"
    type: "depends_on"
---
# FR-055: A QSL rule checks access logs as an offline monitor

## Description

This requirement defines the QSL access-logging rule, its record projection,
and the accepted offline result. The module-package obligation is in
[FR-005](./FR-005-executable-skeletons.md).

## Inputs

- `AccessObservation` samples in trace-position order. `kind` is the closed
  `AccessKind` enumeration with exactly `access`, `audit` and `window_close`.
  `actor`, `item` and `action` are optional strings, required on access and
  audit samples and absent on window-close samples. `classification` is an
  optional `RegulatedDataCategory` from
  [FR-023](./FR-023-regulated-data-categories-on-data-classification.md),
  required on access and audit samples and absent on window-close samples.
- `watch_categories` is an optional set of `RegulatedDataCategory` values on
  each sample. All samples in one run SHALL have the same effective set. If
  omitted on every sample, its value is `{health}`. An explicit empty set
  means no category is watched. FR-641 encodes an explicit empty set as
  `{"set":[]}`; omission is an absent optional member.
- For access and audit samples, `classification` is copied from the
  `regulated_categories` authored on the `data_classification` linked from
  the sampled asset. Emit one sample per category when several are authored.
  Confidentiality `level` values including `internal` are a separate axis and
  are not regulated categories.
- Every present value uses FR-106's typed field-value encoding. For example,
  a String is `{"kind":"string","text":"u1"}` and a set is
  `{"set":[{"kind":"string","text":"health"}]}`.

## Outputs

- The `fsl monitor` CLI writes `filament.monitor-event/1` lines followed by a
  `filament.monitor-summary/1` under FR-644. Exit 0 alone is not success
  evidence because pending also exits 0 under FR-285.
- The current batch producer is FSL's `fsl_command::command::run` over a
  `native-monitor/1` request with its `records` member; it returns one
  `filament.monitor-run/1` containing the ordered events and summary (FR-644).
  This is the decoder input for the PLAT-1557 adapter. It is not FR-286's
  `filament-outcome/1` and SHALL NOT be decoded as one.

## Behavior

- The QSL rule SHALL capture actor and item for every access whose
  classification belongs to `watch_categories`, regardless of action.
- The rule SHALL require a later audit with actor and item equal to the
  captured values before the next window-close sample. An audit before the
  access or an audit with either value different SHALL NOT satisfy the
  obligation.
- The rule SHALL treat every access with an un-watched category as having no
  audit obligation. Under the default set, a financial access is un-watched;
  `internal` SHALL NOT be used as a regulated category.
- The QSL source SHALL declare the `AccessObservation` record trace subject
  and the access, audit and window-close cases. The rule SHALL use
  per-activation actor/item captures as FR-860 defines.
- The supported offline CLI request is `native-monitor/1`, invoked as
  `fsl monitor request.json --input observations.jsonl --format json`.
  `request.json` selects the QSL package and its monitor clause. JSONL lines
  carry FR-641 position samples in FR-644 `observation` records. A sample
  line is:

  ```jsonl
  {"observation":{"sample":{"kind":{"kind":"string","text":"access"},"actor":{"kind":"string","text":"u1"},"item":{"kind":"string","text":"r1"},"action":{"kind":"string","text":"write"},"classification":{"kind":"string","text":"health"},"watch_categories":{"set":[{"kind":"string","text":"health"}]}}}}
  {"observation":{"sample":{"kind":{"kind":"string","text":"audit"},"actor":{"kind":"string","text":"u1"},"item":{"kind":"string","text":"r1"},"action":{"kind":"string","text":"write"},"classification":{"kind":"string","text":"health"},"watch_categories":{"set":[{"kind":"string","text":"health"}]}}}}
  {"observation":{"sample":{"kind":{"kind":"string","text":"window_close"},"watch_categories":{"set":[{"kind":"string","text":"health"}]}}}}
  {"progress":{"watermark":2,"completeness":{"complete":{"through":2}},"scope":"closed","execution":"closed"}}
  {"end":true}
  ```

- For a complete window, the producer SHALL close the progressed scope with a
  FR-641 progress assertion after the window-close sample. The finite closed
  Prefix then evaluates every `on each` activation and can report success or
  violation. For an unfinished observation prefix, the producer SHALL leave
  scope and execution open; `end` adds no closure, so the clause remains
  pending. This uses FR-328's finite-prefix semantics without treating a
  domain `window_close` as trace EOF.
- For an event settled by a window-close sample, the FR-644 event SHALL carry
  `position` equal to the close sample's position.
- The FR-644 event's `disposition.position` SHALL identify the access
  activation.
- The PLAT-1557 adapter SHALL retain both event positions in evidence.
- A success evidence record requires a settled summary clause with category
  `success`. A pending summary clause SHALL NOT be recorded as a pass. A
  violation summary clause uses category `violation` and FR-285 exit 10.
- FR-644 continues after a refused stream record. The PLAT-1557 adapter SHALL
  reject a run as evidence if any event has `clause: null` and a refusal
  disposition, even if a later summary clause is successful.
- The FR-283 one-shot `MonitorTrace::Samples` API remains a library contract,
  not the command producer: an infinite-prefix `on each` clause can remain
  pending even when all samples observed so far match, because further
  activations are possible. The accepted complete-window path is FR-644's
  progressed `MonitorSession` with an explicit closed progress assertion; the
  accepted unfinished-prefix path uses open progress.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-055-AC-1 | With a closed progressed trace containing health write access at position 0, matching audit at position 1 and window-close at position 2, `fsl monitor request.json --input observations.jsonl --format json` emits a settled summary clause with category `success`, exit 0; the same rule rejects a prior audit or an audit with wrong actor or item as a match. | Test |
| FR-055-AC-2 | With a closed progressed trace containing health access at position 0 and window-close at position 1 without matching audit, the summary disposition has category `violation`, exit 10, and activation `position` 0; the event that settles it has event `position` 1, identifying the window close. | Test |
| FR-055-AC-3 | With access at position 0 and no window-close or matching audit, an open progressed trace ending after position 0 has summary category `pending`, `settled` false, exit 0, and is not recorded as passing evidence. | Test |
| FR-055-AC-4 | With default `watch_categories` omitted, a financial access with a close produces no violation; with `watch_categories` explicitly set to `[financial]`, a financial access without a matching audit before close produces a violation. An explicit empty set produces no watched access obligations. | Test |
| FR-055-AC-5 | A sample whose `kind` is not in `AccessKind` produces a refusal event. If valid observations occur before and after it, the PLAT-1557 adapter rejects the whole `filament.monitor-run/1` as evidence even if the summary also contains a success category. | Test |
| FR-055-AC-6 | `fsl_command::command::run` over the equivalent `native-monitor/1` program/clause request with its required `records` file returns a `filament.monitor-run/1` whose events and summary match `fsl monitor` over the same samples; the adapter consumes this named envelope and does not treat it as FR-286 `filament-outcome/1`. | Test |
| FR-055-AC-7 | FR-641 sample positions use tagged FR-106 field values; `watch_categories` is omitted on every sample for default `{health}`, repeated as a nonempty set for a selected watch set, and repeated as `{"set":[]}` for an explicit empty set. | Test |

## Dependencies

- **Upstream**: [FR-057](./FR-057-audit-event-records-access.md),
  [FR-023](./FR-023-regulated-data-categories-on-data-classification.md),
  [FSL FR-283](ix://agent-ix/filament-spec-language/FR-283),
  [FSL FR-285](ix://agent-ix/filament-spec-language/FR-285),
  [FSL FR-286](ix://agent-ix/filament-spec-language/FR-286),
  [FSL FR-328](ix://agent-ix/filament-spec-language/FR-328),
  [FSL FR-330](ix://agent-ix/filament-spec-language/FR-330),
  [FSL FR-641](ix://agent-ix/filament-spec-language/FR-641),
  [FSL FR-643](ix://agent-ix/filament-spec-language/FR-643),
  [FSL FR-644](ix://agent-ix/filament-spec-language/FR-644),
  [FSL FR-860](ix://agent-ix/filament-spec-language/FR-860),
  [filament-driver FR-025](ix://agent-ix/filament-driver/FR-025)
- **Downstream**: PLAT-1557 SHALL decode `filament.monitor-run/1` and preserve
  both FR-644 event positions; its prior `quire-outcome/1` expectation is
  stale and must be updated before implementation.
