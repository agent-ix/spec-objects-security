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
  - target: "ix://agent-ix/filament-spec-language/FR-641"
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

This requirement defines the QSL access-logging rule, its sample projection,
and the offline verdict contract. The package source obligation is in
[FR-005](./FR-005-executable-skeletons.md).

## Inputs

- `AccessObservation` samples in trace-position order. `AccessKind` is a
  closed enumeration with exactly `access`, `audit` and `window_close`;
  `AccessObservation.kind` has type `AccessKind`. `actor`, `item`
  and `action` are optional strings, required for `access` and `audit` and
  absent for `window_close`. `classification` is an optional
  `RegulatedDataCategory` from
  [FR-023](./FR-023-regulated-data-categories-on-data-classification.md),
  required for `access` and `audit` and absent for `window_close`.
- A `watch_categories` set of zero or more `RegulatedDataCategory` values.
  Its intended default is `{health}` when omitted; an explicitly empty set
  means no category is watched. The current FR-283 `MonitorRequest` and FR-644
  `native-monitor/1` request have no member for this set. The current path can
  express only a QSL-source constant, not an omitted versus explicit-empty
  caller value.
- For `access` and `audit`, each sample's category is copied from the
  `regulated_categories` authored on the `data_classification` linked from
  its asset. Emit one sample per category when several are authored.
  Confidentiality `level` values, including `internal`, are a separate axis
  and are not regulated categories.
- FR-641 sample positions use FR-106 field-value encodings. A String value is
  `{"kind":"string","text":"u1"}`; absent optional members are omitted.

## Outputs

- FR-283's in-process `Monitor` returns a `MonitorOutcome` with one
  `MonitorRecord` per selected clause. FR-286 can render that result as a
  `filament-outcome/1` document with operation `monitor`.
- FR-644's separate driver command emits `filament.monitor-event/1` entries
  and a `filament.monitor-summary/1`. Its exit code alone does not distinguish
  success from pending because both map to exit 0 under FR-285.

## Behavior

- The QSL rule SHALL capture actor and item per watched access activation.
- The QSL rule SHALL require a later audit with actor and item equal to those
  captured values before the next `window_close`, for every action on a
  watched category, including `write`.
- The QSL rule SHALL NOT treat an audit before the access, or an audit with a
  different actor or item, as satisfying the obligation.
- An access whose category is outside `watch_categories` SHALL create no
  violation obligation. With the default `{health}`, a `financial` access is
  unwatched; `internal` is not an allowed category value.
- The QSL `AccessObservation` declaration SHALL close `kind` to the three
  named values so an unknown value fails typed sample admission.
- The current FR-283 trace input is `MonitorTrace::Samples`, a finite sequence
  with no explicit open/closed scope member. Under the infinite-trace Prefix
  mode, the FSL temporal engine returns `Pending` for the whole `on each`
  clause even when all observed activations match, because future activations
  remain possible (`fsl-eval` origin/main `05d8d31`,
  `temporal::engine::execute`). Under a closed event-position profile, EOF
  closes the sample trace, so an access without a domain `window_close` can
  violate at EOF. The current API cannot produce the ticket's three distinct
  results: matching window=`Tested`, missing audit at window close=`Violated`,
  and no close at end of open prefix=`Pending`.
- FR-283 `MonitorRecord.position` identifies the access activation. Its
  optional `decisive` is populated for recognized aggregate occurrences; the
  current captured nonaggregate rule has no report field that identifies the
  `window_close` position. The ticket's requirement to name both positions
  needs an upstream report-field contract and implementation.
- The FR-283 Samples producer is an in-process library entry, not a CLI.
  `fsl run` accepts a `native-run/1` temporal selection and emits the run
  operation document. `fsl monitor` invokes FR-644's `MonitorSession` and
  emits event/summary documents. No current command invokes FR-283 over
  `Samples` and emits FR-286's `filament-outcome/1` monitor envelope. PLAT-1557
  therefore has no runnable producer for its declared `quire-outcome/1`
  decoder input. Before PLAT-1445 can meet its CLI criterion or PLAT-1557 can
  consume `Tested`, an upstream FSL/driver prerequisite must designate or add
  an offline request/command that invokes FR-283 over `Samples` and writes
  FR-286's current monitor envelope.
- The current `fsl monitor request.json --input observations.jsonl --format
  json` command is a separate FR-644 route. Its output is not an FR-283
  `MonitorOutcome` or a `Tested` monitor envelope. FR-641 position samples
  use tagged FR-106 values; the following stream illustrates the current
  encoding, not a full native-monitor request:

  ```jsonl
  {"observation":{"sample":{"kind":{"kind":"string","text":"access"},"actor":{"kind":"string","text":"u1"},"item":{"kind":"string","text":"r1"},"action":{"kind":"string","text":"write"},"classification":{"kind":"string","text":"health"}}}}
  {"observation":{"sample":{"kind":{"kind":"string","text":"audit"},"actor":{"kind":"string","text":"u1"},"item":{"kind":"string","text":"r1"},"action":{"kind":"string","text":"write"},"classification":{"kind":"string","text":"health"}}}}
  {"observation":{"sample":{"kind":{"kind":"string","text":"window_close"}}}}
  {"end":true}
  ```

  FR-641's record-sample finite path in `fsl run` instead takes a
  `native-run/1` temporal clause selection and renders the run operation; the
  CLI does not select FR-283's `Monitor` operation or emit the monitor
  `Tested` item expected by PLAT-1557.

  ```jsonl
  {"observation":{"sample":{"kind":{"kind":"string","text":"access"},"actor":{"kind":"string","text":"u1"},"item":{"kind":"string","text":"r1"},"action":{"kind":"string","text":"write"},"classification":{"kind":"string","text":"health"}}}}
  {"observation":{"sample":{"kind":{"kind":"string","text":"audit"},"actor":{"kind":"string","text":"u1"},"item":{"kind":"string","text":"r1"},"action":{"kind":"string","text":"write"},"classification":{"kind":"string","text":"health"}}}}
  {"observation":{"sample":{"kind":{"kind":"string","text":"window_close"}}}}
  {"end":true}
  ```

- An FR-644 CLI check SHALL inspect each relevant summary clause's `category`
  and `settled` fields, not exit code alone. The check SHALL reject the run as
  evidence if any event has `clause: null` and a refusal disposition, even if
  a later summary clause is successful.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-055-AC-1 | The QSL rule states that every watched access, including a write, requires a later audit with matching actor and item before the next window close; an earlier audit or either mismatched value does not satisfy it. | Inspection |
| FR-055-AC-2 | On the current FR-283 `Samples` Prefix path, an `on each` clause remains `Pending` even when all current accesses have matching audits and closes. The requirement to obtain `Tested` for that complete sample window is unmet pending an upstream scope/disposition route. | Analysis |
| FR-055-AC-3 | On a current FR-283 captured nonaggregate `Samples` result, `position` names the access activation, but the report has no close-position field. The criterion that names the close position is unmet pending an upstream report-field contract. | Analysis |
| FR-055-AC-4 | With default watch set `{health}`, a `financial` access creates no violation obligation; with an explicit set `{financial}`, a financial access without a matching audit before close is a violation. The current open-prefix `on each` route does not claim `Inactive` or `Tested` for these cases. | Analysis |
| FR-055-AC-5 | The current command `fsl monitor request.json --input observations.jsonl --format json` emits FR-644 events and summary, not FR-283's `filament-outcome/1` monitor envelope; `fsl run` emits the run operation document. No current CLI supplies the PLAT-1557 decoder's monitor input. | Inspection |
| FR-055-AC-6 | The current route has no caller binding for `watch_categories`. Omission can only use a rule-source constant; explicit empty and non-default caller sets need an upstream request contract. | Analysis |

## Dependencies

- **Upstream**: [FR-054](./FR-054-audit-event-records-access.md),
  [FR-023](./FR-023-regulated-data-categories-on-data-classification.md),
  [FSL FR-283](ix://agent-ix/filament-spec-language/FR-283),
  [FSL FR-285](ix://agent-ix/filament-spec-language/FR-285),
  [FSL FR-286](ix://agent-ix/filament-spec-language/FR-286),
  [FSL FR-328](ix://agent-ix/filament-spec-language/FR-328),
  [FSL FR-330](ix://agent-ix/filament-spec-language/FR-330),
  [FSL FR-641](ix://agent-ix/filament-spec-language/FR-641),
  [FSL FR-644](ix://agent-ix/filament-spec-language/FR-644),
  [FSL FR-860](ix://agent-ix/filament-spec-language/FR-860),
  [filament-driver FR-025](ix://agent-ix/filament-driver/FR-025)
- **Downstream**: PLAT-1557 depends on the upstream FR-283 CLI/envelope
  prerequisite above; the FR-644 event/summary wire is not an alias for its
  declared `quire-outcome/1` input.
