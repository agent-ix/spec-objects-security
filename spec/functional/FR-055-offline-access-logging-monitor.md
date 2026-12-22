---
id: FR-055
title: "A QSL rule checks access logs as an offline monitor"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-054"
    type: "depends_on"
  - target: "ix://agent-ix/filament-spec-language/FR-283"
    type: "depends_on"
  - target: "ix://agent-ix/filament-spec-language/FR-285"
    type: "depends_on"
  - target: "ix://agent-ix/filament-driver/FR-025"
    type: "depends_on"
---
# FR-055: A QSL rule checks access logs as an offline monitor

## Description

The access-logging monitor SHALL be authored as QSL clauses over ordered
`AccessObservation` samples. For each monitored access, it SHALL capture the
actor and item from that access activation and require a later audit
observation with the same actor and item before the next `window_close`.
Classification and action selection SHALL be explicit in the rule. The monitor
SHALL distinguish a settled match, a violation and an unfinished prefix.

## Inputs

- QSL clauses over `AccessObservation` samples with `kind`, `actor`, `item`,
  `action` and `classification` values.
- The recorded observations supplied to FSL's offline monitor request.

## Outputs

- FSL monitor events and summary (or refusal outcome) for the supplied finite
  prefix, with the FR-285 status and exit code.

## Behavior

- The rule source SHALL be QSL data compiled and checked by FSL; this
  requirement SHALL NOT be implemented by an independent Rust or Python
  evaluator.
- The rule SHALL treat `access`, `audit` and `window_close` as the only known
  observation kinds. An unknown kind SHALL be refused before any passing
  verdict is produced.
- For each access observation whose classification is `health` or another
  explicitly watched classification and whose action is the configured
  record-read action, the rule SHALL capture that observation's actor and item
  for that activation.
- The rule SHALL require a later `audit` observation with actor and item equal
  to the captured values before the next `window_close` observation. An audit
  before the access SHALL NOT satisfy that obligation.
- An access in an unwatched classification SHALL NOT create an audit
  obligation. An audit with a different actor or item SHALL NOT satisfy an
  obligation.
- A `window_close` before a matching audit SHALL settle the corresponding
  obligation as a violation.
- When the finite prefix ends while an obligation has neither matched audit
  nor a closing window, the monitor SHALL report pending; pending SHALL NOT be
  reported as a pass.
- The rule SHALL use QSL's per-activation capture semantics. QSL FR-860
  demonstrates a captured value retained for its activation, while the offline
  `Monitor` path in FR-283 checks the supplied `Samples` trace. This is the
  supported actor/item correlation path; no general-purpose value-capture
  workaround is required.
- The current driver contract for offline execution is
  `fsl monitor <request-file>` from filament-driver FR-025. The request is
  `native-monitor/1`; `--input <file>` optionally supplies JSON Lines and
  otherwise records come from standard input. The driver emits
  `filament.monitor-event/1` entries followed by `filament.monitor-summary/1`
  or an outcome document and uses the FR-285 exit code. The older `quire
  monitor` name and `quire.monitor-trace/1` label are not current contracts.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-055-AC-1 | A QSL rule captures actor and item per watched access activation and settles the obligation only on a later audit carrying equal actor and item before the next `window_close`; an earlier audit, another actor, or another item does not satisfy it. | Test |
| FR-055-AC-2 | Unwatched classifications create no obligation; a matching audit settles the watched access; a closing window without a match produces a violation with FR-285 exit 10. | Test |
| FR-055-AC-3 | A finite prefix ending with an open obligation produces pending status and exit 0, and the result is not represented as a pass. | Test |
| FR-055-AC-4 | An unknown `kind` is refused before a passing verdict, and the offline driver invocation `fsl monitor <request-file> [--input <file>]` emits the documented monitor summary or refusal outcome with the corresponding FR-285 exit behavior. | Test |
| FR-055-AC-5 | The executable rule is QSL source evaluated through the offline FSL monitor path; no separate Rust or Python monitor implementation is needed. | Inspection |

## Dependencies

- **Upstream**: [FR-054](./FR-054-audit-event-records-access.md),
  [FSL FR-283](ix://agent-ix/filament-spec-language/FR-283),
  [FSL FR-285](ix://agent-ix/filament-spec-language/FR-285),
  [filament-driver FR-025](ix://agent-ix/filament-driver/FR-025)
