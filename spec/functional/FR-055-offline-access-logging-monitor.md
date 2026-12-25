---
id: FR-055
title: "An FSL rule checks access logs with the offline monitor"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-057"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-security/FR-023"
    type: "depends_on"
  - target: "ix://agent-ix/filament-spec-language/FR-106"
    type: "depends_on"
  - target: "ix://agent-ix/filament-spec-language/FR-285"
    type: "depends_on"
  - target: "ix://agent-ix/filament-spec-language/FR-640"
    type: "depends_on"
  - target: "ix://agent-ix/filament-spec-language/FR-642"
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
# FR-055: An FSL rule checks access logs with the offline monitor

## Description

The access-logging rule states that every access to an item in a watched
category is followed by an audit record with the same actor, item and action
before the next window close. The rule is FSL source, and `fsl monitor` checks a
finished log against it. Audit controls are required by 45 CFR 164.312(b).

[FR-005](./FR-005-executable-skeletons.md) owns shipping the rule file.

## Inputs

The log is a JSON Lines file with one `AccessObservation` per line and a last
line `{"end":true}`. Every member is required.

| Member | Type | Value |
|--------|------|-------|
| `kind` | `Int[0, 2]` | 0 is `access`, 1 is `audit`, 2 is `window_close` |
| `actor`, `item`, `action` | `String` | For an audit, the fields its `audit_event` names in `records_access` ([FR-057](./FR-057-audit-event-records-access.md)); empty on a window close |
| `classification` | `String` | A category of [FR-023](./FR-023-regulated-data-categories-on-data-classification.md) authored for the item; empty when it has none and on a window close |
| `stamp` (beside the sample) | string | The zero-based position of the line in the log |

`kind` is a bounded integer so that the monitor refuses an unknown kind. The
monitor refused the sample values tried for an enum declared in the rule file.

## Outputs

`fsl monitor` writes `filament.monitor-event/1` lines and then one
`filament.monitor-summary/1` line. The summary holds the result:

- `clauses[0].category`: `success`, `violation`, `pending` or `incomplete` (a
  monitor limit was reached);
- `clauses[0].settlement.position`: on a violation, the zero-based index of the
  access among the admitted observations; a refused line has no index;
- `clauses[0].settlement.horizon`: on a violation, the stamp of the window close;
- `records`: the number of lines read, including refused lines and the end line;
- `refused`: the number of refused lines.

`position` and `horizon` are decimal strings. Both are line numbers only when
`refused` is 0.

A run reports its first violation only.

## Behavior

- The rule SHALL require, for each watched access, a later audit with an equal
  actor, an equal item and an equal action before the next window close.
- The rule SHALL apply to a watched access whatever its action.
- One audit SHALL satisfy every earlier open access with the same actor, item and
  action.
- The rule SHALL define the watched categories in one function, `Watched`.
- The shipped `Watched` SHALL hold for `health` only.
- The rule file SHALL state the same categories in a `watches` line for its clause,
  as [FR-064](./FR-064-monitor-rule-from-flow-rule.md) defines it, so that a tool
  can tell a log in which the rule held from one in which it had nothing to check. A
  comment at `Watched` SHALL say that the two change together.
- A change of the text of the shipped rule file SHALL raise `formal_revision` in the
  shipped request in the same change.
- The module's tests SHALL keep, for each `formal_revision` from 2 on, the SHA-256
  digest of the rule file that the revision names, and SHALL fail when the shipped
  rule file does not have the digest kept for the shipped `formal_revision`, or
  when that revision is not the last one kept.
- The log writer SHALL write one access observation per category when an item
  has several.
- The log writer SHALL write only observation lines and one final end line.
- The reader's check SHALL refuse a log that holds any other line, a damaged line
  included, without running the monitor and without removing or changing a line.
- The reader's check SHALL refuse a log with an observation whose
  `classification` is neither the empty string nor exactly `health`,
  `personal`, `financial` or `physical_operation`, without running the monitor
  and without removing or changing a line.
- When [FR-023](./FR-023-regulated-data-categories-on-data-classification.md)
  gains a category, the reader's check SHALL accept it too.
- The log writer SHALL split a log that is too long for one run at a window
  close, and number the lines of each part from 0.
- A reader SHALL count a log as a pass only when the reader's check accepted it,
  the exit status is 0, `refused` is 0, the category is `success`, the log ends
  with the end line, and `records` equals its number of lines.

The exit status alone does not show a pass: a pending run exits 0, and so does
a run that refused a line and found no violation in the others. The monitor
stops at the first end line and also accepts a log without one, so a cut log can
exit 0 with category `success`. A request that is refused exits 20, and an
`incomplete` run exits 22.

FSL FR-644 also defines control lines. A `checkpoint` line makes the monitor
write a file, and neither `refused` nor `records` shows it.

One log covers a bounded period. In a log where each access has its own actor
and its own item, the default `accounting.work_units` limit,
1000000, stopped the example at observation 380 with a close after every audited
access, at 185 with a close after every 50, at 164 with 100 audited accesses in
one window, and at 116 with 120 accesses open together. A log of 182
observations with a close after every 45 audited accesses completed. The command
option `--limit accounting.work_units=<n>` raises the limit; the request has no
member for it. The work and the running time grow steeply with the length of
the log, roughly with its cube, so a long log is split at a window close rather
than run whole under a raised limit.

### Example

The rule:

```text
language "ix:native" edition "1-draft";
profile v = "filament.value.complete/v1";
profile t = "filament.temporal.timed/v1";
dimension Time;
unit position : Time = rational(1, 1);

// kind: 0 access, 1 audit, 2 window_close
record AccessObservation {
  kind: Int[0, 2];
  actor: String;
  item: String;
  action: String;
  classification: String;
}

// The `watches` line below states the same categories. Change both together.
function Watched using v(classification: String): Boolean pure {
  classification = "health"
}

// watches AccessIsAudited: categories health
temporal AccessIsAudited using t over (o: AccessObservation) clock "observations"
  on each (a: AccessObservation) when (a.kind = 0 and Watched(a.classification)) {
  capture actor: String = a.actor;
  capture item: String = a.item;
  capture action: String = a.action;
  holds(not (o.kind = 2)) until
    holds(o.kind = 1 and o.actor = actor and o.item = item and o.action = action)
}
```

The request, `request.json`, beside the rule file:

```json
{"format": "native-monitor/1", "request": {
  "models": [],
  "program": {"source": {"file": "access_logging.fsl", "authority": "agent-ix",
    "identity": "access-logging", "document": "AccessLogging", "formal_revision": 2}},
  "clocks": {"observations": {"kind": "timed", "unit": "position"}},
  "clauses": [{"name": "AccessIsAudited"}],
  "trace": {"kind": "timed"}}}
```

The log of case 2, `log.jsonl`:

```json
{"observation":{"sample":{"kind":{"integer":"0"},"actor":{"kind":"string","text":"u1"},"item":{"kind":"string","text":"r1"},"action":{"kind":"string","text":"read"},"classification":{"kind":"string","text":"health"}}},"stamp":"0"}
{"observation":{"sample":{"kind":{"integer":"2"},"actor":{"kind":"string","text":""},"item":{"kind":"string","text":""},"action":{"kind":"string","text":""},"classification":{"kind":"string","text":""}}},"stamp":"1"}
{"end":true}
```

The command:

```text
fsl monitor request.json --input log.jsonl --format json
```

Its settlement: `{"basis":"closed-scope","horizon":"1","position":"0","step":"2","trigger":"decided"}`.

### Expressiveness check

The rule can be stated in FSL. The check ran the example with `fsl` 0.3.1 over
the logs below. `A`, `U` and `C` are an access, an audit and a window close. The
action of an access or audit is `read` unless one follows its item. Each log except
case 13 ends with the end line. The results are those of the monitor run on each
log as it is, without the reader's check.

| Case | Log | Category | Exit | Access, close | `refused` |
|------|-----|----------|------|---------------|-----------|
| 1 | `A(health,u1,r1) U(u1,r1) C` | `success` | 0 | none | 0 |
| 2 | `A(health,u1,r1) C` | `violation` | 10 | 0, 1 | 0 |
| 3 | `A(health,u1,r1) U(u2,r1) C` | `violation` | 10 | 0, 2 | 0 |
| 4 | `A(financial,u1,r1) C` | `success` | 0 | none | 0 |
| 5 | `A(health,u1,r1)` | `pending` | 0 | none | 0 |
| 6 | `A(health,u1,r1)`, a line of `kind` 3, `U(u1,r1) C` | `success` | 0 | none | 1 |
| 7 | case 2 with action `write` | `violation` | 10 | 0, 1 | 0 |
| 8 | `A(health,u1,r1) U(u1,r2) C` | `violation` | 10 | 0, 2 | 0 |
| 9 | `A(health,u1,r1) A(health,u2,r2) U(u1,r1) C` | `violation` | 10 | 1, 3 | 0 |
| 10 | `A(health,u1,r1) A(health,u2,r2) U(u2,r2) U(u1,r1) C` | `success` | 0 | none | 0 |
| 11 | `U(u1,r1) A(health,u1,r1) C` | `violation` | 10 | 1, 2 | 0 |
| 12 | a line of `kind` 3, `A(health,u1,r1) C` | `violation` | 10 | 0, 2 | 1 |
| 13 | case 1 cut from a longer log at a line boundary, no end line | `success` | 0 | none | 0 |
| 14 | case 1, then `A(health,u2,r2) C` and a second end line | `success` | 0 | none | 0 |
| 15 | case 1 with `{"checkpoint":"rel.json"}` before the end line | `success` | 0 | none | 0 |
| 16 | 100 audited accesses, each with its own actor and item, `C` after every 50th | `incomplete` | 22 | none | 0 |
| 17 | case 1, then `A(health,u2,r2)` cut in the middle of its line, then `C` | `success` | 0 | none | 1 |
| 18 | `A(health,u1,r1) U(u1,r1) C A(health,u2,r2) C` | `violation` | 10 | 3, 4 | 0 |
| 19 | `A(Health,u1,r1) C` | `success` | 0 | none | 0 |
| 20 | `A(health,u1,r1) A(health,u1,r1,write) U(u1,r1) C` | `violation` | 10 | 1, 3 | 0 |
| 21 | `A(health,u1,r1) A(health,u1,r1) A(health,u1,r1,write) U(u1,r1) U(u1,r1,write) C` | `success` | 0 | none | 0 |

Case 6 is not a pass, because `refused` is 1. Its refused line has an event with
`clause` null, category `refusal` and the line's zero-based number in `record`.
In case 12 the access is on line 1 and has position 0.

Cases 13 to 15, 17 and 19 are not passes. Case 13 has no end line. In case 14
`records` is 4 and the log has 7 lines. The reader's check refuses cases 15 and
17. Without it, case 15 wrote `rel.json` with `records` equal to its 5 lines, and
in case 17 `refused` is 1. The reader's check refuses case 19, because `Health`
is not a category of FR-023. `Watched` does not hold for it, so the monitor alone
reports no violation.

Case 16 split at its first close gives `success` for both parts. With the 80th
access unaudited, the whole log under a raised limit gives a violation at 159,
200, and the parts give `success` and a violation at 58, 99: the same two lines,
since the first part has 101 observations.

The rule uses the timed profile with the position as the stamp. A bounded form
of it under the event-position profile, over a progressed trace, reported
`success` for case 9, so that profile is not a substitute.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-055-AC-1 | Cases 1 and 10 give category `success`, `refused` 0 and exit 0. | Test |
| FR-055-AC-2 | Case 2 gives category `violation`, `settlement.position` 0, `settlement.horizon` 1 and exit 10. | Test |
| FR-055-AC-3 | Case 3 (wrong actor) and case 8 (wrong item) each give category `violation`, access position 0, close position 2 and exit 10. | Test |
| FR-055-AC-4 | Case 4 gives no violation with the shipped `Watched`, and a violation when `Watched` also holds for `financial`. | Test |
| FR-055-AC-5 | Case 5 gives category `pending` and exit 0, and is not counted as a pass. | Test |
| FR-055-AC-6 | Case 6 gives `refused` 1 and a refusal event with `record` 1, and is not counted as a pass although it exits 0. | Test |
| FR-055-AC-7 | Case 7 (action `write`) gives category `violation` and exit 10. | Test |
| FR-055-AC-8 | Case 9 gives category `violation`, access position 1, close position 3 and exit 10. | Test |
| FR-055-AC-9 | Case 11 (audit before the access) gives category `violation`, access position 1, close position 2 and exit 10. | Test |
| FR-055-AC-10 | Case 12 gives `settlement.position` 0, `settlement.horizon` 2 and `refused` 1. | Test |
| FR-055-AC-11 | Case 13 is not counted as a pass, because the last line of its log is not the end line. | Test |
| FR-055-AC-12 | Case 14 gives `records` 4 for a log of 7 lines and is not counted as a pass. | Test |
| FR-055-AC-13 | The reader's check refuses case 15, the monitor does not run and no file is written. | Test |
| FR-055-AC-14 | Case 16 gives category `incomplete` and exit 22 and is not counted as a pass; each of its two parts, split at the first window close, gives category `success`. | Test |
| FR-055-AC-15 | The reader's check refuses case 17 and leaves the log unchanged; the monitor run on that log gives `refused` 1. | Test |
| FR-055-AC-16 | Case 18 (unaudited access in the second window) gives category `violation`, access position 3, close position 4 and exit 10. | Test |
| FR-055-AC-17 | The reader's check refuses case 19, and a log whose `classification` is `HEALTH` or `health,financial`, without running the monitor; the monitor run on case 19 gives category `success`, exit 0 and `refused` 0, and it is not counted as a pass. | Test |
| FR-055-AC-18 | Case 20 (two actions, one audit) gives category `violation`, access position 1, close position 3 and exit 10; the line at position 1 is the access whose action is `write`. | Test |
| FR-055-AC-19 | Case 21 (one audit for each action, the `read` audit for two accesses) gives category `success`, `refused` 0 and exit 0. | Test |
| FR-055-AC-20 | For the empty classification and each of the four categories, one access without an audit gives a violation with the shipped rule exactly when its `watches` line has that category. | Test |
| FR-055-AC-21 | The shipped rule file has the digest kept for the shipped `formal_revision`, which is the last revision kept. A rule file with other text under the same revision, and a higher revision without a kept digest, each fail the test. | Test |
| FR-055-AC-22 | The shipped `request.json` is the request shown here in every member but `formal_revision`, which FR-055-AC-21 governs: the source authority `agent-ix` and identity `access-logging`, the one clause `AccessIsAudited`, and the timed clock `observations`. | Test |

## Dependencies

- **Upstream**: [FR-057](./FR-057-audit-event-records-access.md) names the audit
  fields; [FR-023](./FR-023-regulated-data-categories-on-data-classification.md)
  owns the categories.
- **Upstream**: FSL FR-644 (request, log, events, summary), FR-643 (settlement),
  FR-642 (timed clause), FR-640 (clock), FR-860 (captures), FR-106 (field
  values) and FR-285 (exit status); filament-driver FR-025 (the command).
- **Downstream**: the evidence adapter of PLAT-1557 reads the log and
  the `filament.monitor-summary/1` line of this command.
  [FR-061](./FR-061-monitor-events-and-session-result.md) numbers the
  observations of this log, unchanged, and states what a session covered.
