---
id: FR-067
title: "Number the readings of a source for a monitoring session"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-061"
    type: "extends"
  - target: "ix://agent-ix/spec-objects-security/FR-064"
    type: "extends"
  - target: "ix://agent-ix/spec-objects-security/FR-062"
    type: "references"
---
# FR-067: Number the readings of a source for a monitoring session

## Description

Some rules are about what a system measures and not about who reads a record:
"whenever the store is at 8 degrees or warmer, the alarm is on". A *reading* is one
set of named values that a source took at one moment. The contract
`numbered-reading-event/v1` carries readings into a monitoring session of
[FR-061](./FR-061-monitor-events-and-session-result.md). A reading is no access and
no write to a data sink, and SHALL NOT be sent as one.

The event is a third contract beside `numbered-monitor-event/v1` and
`numbered-sink-event/v1`, and no new version of either.

## Outputs

| Contract | Schema file | `schema` member |
|----------|-------------|-----------------|
| Numbered reading event | `NumberedReadingEventV1.json` | `numbered-reading-event/v1` |

### The event

One JSON object on one line.

| Member | Value |
|--------|-------|
| `schema` | `numbered-reading-event/v1` |
| `source`, `sequence`, `time` | As in FR-061 |
| `observation.sample.kind` | `{"integer":"0"}` window close, `{"integer":"1"}` reading, `{"integer":"2"}` fault |
| Other members of `observation.sample` | The values. Only in a reading and in a window close |
| `window` | Only in a window close: `opened`, `events` and `readings` |
| `fault` | Only in a fault: `cause` |

- The name of a value SHALL match `^[a-z][a-z0-9_]{0,63}$` and SHALL NOT be `kind`.
  A value SHALL be `{"boolean":true}`, `{"boolean":false}`, or an integer from
  -9007199254740991 to 9007199254740991, written as decimal text without a leading
  zero and not as `-0`, such as `{"integer":"9"}`. The integer in a `watches` line
  has the same form. A text SHALL be refused, so a reading holds no person and no
  free text.
- A reading SHALL have at least one value. A window close SHALL have the values of
  the readings with 0 and `false`, because a rule reads every member of its record.
  So a window close has at least one value too, and SHALL be refused with any other
  one.
- `window.events` SHALL count the events of the window without its close,
  `window.readings` the readings among them. Both are equal, because a fault belongs
  to no window.

Example:

```json
{"schema":"numbered-reading-event/v1","source":"cold-store-2","sequence":7,"time":"2026-03-02T08:01:00Z","observation":{"sample":{"kind":{"integer":"1"},"temperature_c":{"integer":"9"},"alarm":{"boolean":true}}}}
{"schema":"numbered-reading-event/v1","source":"cold-store-2","sequence":8,"time":"2026-03-02T08:01:00Z","observation":{"sample":{"kind":{"integer":"0"},"temperature_c":{"integer":"0"},"alarm":{"boolean":false}}},"window":{"opened":"2026-03-02T08:00:00Z","events":1,"readings":1}}
{"schema":"numbered-reading-event/v1","source":"cold-store-2","sequence":9,"time":"2026-03-02T08:02:00Z","observation":{"sample":{"kind":{"integer":"2"}}},"fault":{"cause":"late"}}
```

## Behavior

### Faults

A source often knows more than its numbers show. It SHALL send a fault when one of
these applies:

| `cause` | Meaning |
|---------|---------|
| `late` | A reading came later than the source allows |
| `repeated` | A reading came more than once |
| `out_of_order` | A reading came after a later one, by its number or its time |
| `refused` | Something arrived that is no usable reading |
| `cancelled` | The recording was cancelled |
| `limit` | The recording was stopped at a limit |
| `killed` | The recording was killed, or had not ended |
| `monitor_stopped` | A check that the source itself ran on the readings was stopped before its end |
| `no_end` | The recording has no end mark |
| `unclear` | What is known about the recording contradicts itself or cannot be read |

- The cause is a statement of the source. A consumer SHALL show it as such and SHALL
  NOT take a better outcome from it.
- A fault about a reading SHALL directly follow the window close of that reading,
  with nothing but other such faults between, and the source SHALL send it without
  delay. Faults that are about no single reading SHALL be the last events.
- A source SHALL send every cause that applies.

### How a session treats readings

The rules of FR-061 apply, with `readings` as the number of subject events, and with
these differences:

- A fault is received and uses its number. It is in no window, and the monitor SHALL
  NOT get it.
- A window close with a fault since the window close before it is a
  `window_mismatch`. A fault as the last event received is a `stream_cut`.
- A fault SHALL NOT keep the rule from running on another window. The number of a
  fault directly before a range does not show that the window began earlier.
- A window whose range holds a fault SHALL NOT be run. The fault does not count as an
  event seen in that window.
- When a period was asked for, a session SHALL also take the faults that directly
  follow the window close that ends it. It takes lines until the next event that is
  no fault, the end of the input, or the end of a wait that the tool states; that
  next event is no part of the session. When its number is not the one after the
  last number received, the session SHALL give `sequence_gap` for the numbers
  between, because a fault can have been among them.
- `covered_until` SHALL NOT be the `time` of a window close when the event with the
  next number is a fault, or is missing although a later event is known.
- A window with a reading that the monitor refuses, because it lacks a value of the
  rule, has a value that the rule does not know, or has one outside the range that
  the rule declares, SHALL give `monitor_failed`, and the session SHALL NOT be a
  `pass`. A violation that the monitor finds in that window stays one. The
  `refused` count of the monitor shows such a reading; its exit status does not
  ([FR-055](./FR-055-offline-access-logging-monitor.md)).
- In a result, `events.seen` and `subjects.seen` are equal, and so are
  `events.expected` and `subjects.expected` when each window close states equal
  counts. `lines.count` SHALL be at least `windows`, `events.seen` and the number of
  causes in `faults` together.

A source that measured the same reading twice sends the fault `repeated`. An exact
copy of an event is one event that was delivered twice, and FR-061 drops it.

A source that wants a violation to be found although a neighbouring reading was lost
closes a window after each reading.

### What a rule on readings watches

A rule file states in `watches` lines
([FR-064](./FR-064-monitor-rule-from-flow-rule.md)) which readings its clause is
about:

```text
// watches AlarmWhenWarm: readings with temperature_c at least 8
// watches EveryReading: any reading
```

- After `readings with `, the name of a value and a space, the line SHALL have
  `at least <integer>`.
- A reading is watched when it meets every line of the clause. A reading that lacks
  the value, or has no integer there, is not watched.
- Lines about readings and lines about categories for one clause SHALL be an error,
  whatever clause it is.
- The reading function of FR-064 SHALL say whether the lines of a clause are about
  readings. A tool for the other events SHALL refuse such a rule before it reads the
  first one. Another function SHALL give the two forms of the line for a clause, so
  that a tool can show them.

### What stays undetected

- A fault that the source does not send. The events cannot show that a reading came
  late or was measured wrongly.
- A recording of which no event is handed over.
- A cut after a window close without a fault, when no period was asked for.
- A fault that arrives after the wait of a session with a period.
- Events before the first one of a session, when no session came before it. A source
  that knows that its first readings were lost sends a window close without events
  first and leaves out their numbers after it.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-067-AC-1 | The schema accepts the three example events. It refuses a text value, a reading without a value, a value named `Kind`, a kind of 3, an unknown cause, a `window` on a reading or a fault, a `fault` on a reading or a window close, a value on a fault, a window close without `window` or without a value or with another value than 0 and `false`, and an unknown member. It accepts the integers at both ends of the range and refuses the next one beyond each, a leading zero and `-0`. | Test |
| FR-067-AC-2 | An access event and a sink event break this schema, and each event of this schema breaks theirs. | Test |
| FR-067-AC-3 | For a clean stream, one with a violation, one without a reading and one with a lost reading, the reference reader gives `pass`, `violation`, `nothing_observed` and `incomplete` with `sequence_gap`; for one with a reading that lacks a value of the rule it gives `incomplete` with `monitor_failed`; and `fsl monitor` gives the recorded verdict on each window that is run. | Test |
| FR-067-AC-4 | For each cause, a clean stream with that fault between two windows gives `incomplete` with `window_mismatch`, and one with it at the end gives `incomplete` with `stream_cut`. A window close without events and then a fault gives `stream_cut` and no `no_window`. A last fault followed by a window close without events gives `window_mismatch` and no `stream_cut`. A clean stream with a fault at any place gives no `pass`, and the result has its cause. With a period that ends at the window close before a fault, the result is `incomplete` with `stream_cut` and has the cause; with that fault lost, it is `incomplete` with `sequence_gap`. `covered_until` does not reach a window close that a fault follows. | Test |
| FR-067-AC-5 | A violation in the window directly after a fault is found. The outcome is `violation`, with `window_mismatch` beside it. A window whose range holds a fault is not run. | Test |
| FR-067-AC-6 | The function that reads `watches` lines gives the readings at the limit and above as watched, and one below it as not watched. A line about readings never gives an access or a write as watched, and a line about categories never a reading. With `any reading` each is watched. It refuses an unknown condition, a number with a fraction, and lines of both kinds for one clause, with the number of the line. It says which kind the lines are, and reads back both forms that the crate gives to show. | Test |
| FR-067-AC-7 | The contracts crate exports the schema, its id and every example stream of this requirement with its rule, request, verdicts and expected session. Each exported valid result over readings has the counts stated above. | Test |

## Dependencies

- **Upstream**: [FR-061](./FR-061-monitor-events-and-session-result.md) owns the
  numbered event, the session rules and the result, with the members `record` and
  `faults`; [FR-064](./FR-064-monitor-rule-from-flow-rule.md) owns the `watches` line
  and the crate that reads it; [FR-002](./FR-002-emitted-json-schemas.md) owns the
  emitted schemas.
- **Downstream**: [FR-062](./FR-062-monitoring-contracts-crate.md) exports the
  contract and the examples to Rust programs.
