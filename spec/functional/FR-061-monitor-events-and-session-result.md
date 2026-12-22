---
id: FR-061
title: "Numbered monitor events and a session result state what a monitor covered"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-055"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-security/FR-057"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-security/FR-002"
    type: "depends_on"
  - target: "ix://agent-ix/filament-spec-language/FR-644"
    type: "depends_on"
---
# FR-061: Numbered monitor events and a session result state what a monitor covered

## Description

The log of [FR-055](./FR-055-offline-access-logging-monitor.md) does not show
what is missing from it. A log that lost an access, and a log of a source that
stopped sending, can both read as `success`. This requirement defines two JSON
contracts that let a reader tell silence from compliance:

- the numbered event, for a live stream or a file: one FR-055 observation with
  its source, sequence number and time, and at each window close the source's
  own count of what it sent;
- the monitoring session result: what one run of a monitor over such events
  covered, and its outcome.

Both are TypeSpec models of this module, shipped as schemas under
[FR-002](./FR-002-emitted-json-schemas.md). This requirement runs no monitor. It
states the rules a tool that runs one has to follow.

## Inputs

- The FR-055 observation. `AccessObservation` is the JSON form of the record of
  the same name in the FR-055 rule file. It adds no member to that record, and
  its categories are those of
  [FR-023](./FR-023-regulated-data-categories-on-data-classification.md) or the
  empty string.
- The audit fields that [FR-057](./FR-057-audit-event-records-access.md) names.

## Outputs

| Contract | Schema file | `schema` member |
|----------|-------------|-----------------|
| Numbered event | `NumberedMonitorEventV1.json` | `numbered-monitor-event/v1` |
| Session result | `MonitoringSessionResultV1.json` | `monitoring-session-result/v1` |

The `$id` is `https://schemas.agent-ix.org/agent-ix/spec-objects-security/`
followed by the file name. A change that refuses a document v1 accepts, or that
changes the meaning of a member, takes a new model with the next version.

### Numbered event

One JSON object, on one line of a stream or file.

| Member | Value |
|--------|-------|
| `schema` | `numbered-monitor-event/v1` |
| `source` | The name of the system that sent the event |
| `sequence` | An integer from 1 |
| `time` | When the source recorded the event, by the source's clock |
| `observation` | The `observation` member of an FR-055 log line, unchanged |
| `window` | On a window close only: `opened`, `events` and `accesses` |

In `window`, `opened` is the time from which the source counted, `events` the
number of events it sent in the window without the close itself, and `accesses`
how many of them were accesses, whatever their category. The window ends at the
`time` of the close.

An FR-055 `stamp` is a position in one log, so an event has none. The FR-055 log
of a window is the `observation` of each of its events and of its close, in
sequence order and stamped from 0, and then the end line.

### Monitoring session result

One JSON object for one source, one rule and one session.

| Member | Value |
|--------|-------|
| `schema` | `monitoring-session-result/v1` |
| `source` | The `source` of the events |
| `period` | `start` and `end` of the period the session was to cover |
| `covered_until` | The end of the coverage that is complete from `period.start` on |
| `windows` | The number of window closes received |
| `events` | `expected` and `seen` numbers of events |
| `subjects` | `expected` and `seen` numbers of subject events |
| `gaps` | `count`, and `ranges` of missing sequence numbers, each with `first` and `last` |
| `violations` | `count`, and `positions`, each with `window_sequence` and `event_sequence` |
| `rule` | `authority`, `identity`, `clause`, `digest` and `request_digest` |
| `fsl_version` | The semantic version that the `fsl` executable prints |
| `outcome` | `pass`, `nothing_observed`, `violation` or `incomplete` |
| `reasons` | Why the outcome is not `pass`; empty for `pass` |

A subject event is an event of the kind a rule is about. For the FR-055 rule it
is an access, whatever its category, and `subjects.expected` is the sum of
`window.accesses`. The result names no other concept of the FR-055 rule, so that
another rule can use it.

The reasons are a closed list:

| Reason | Outcome | Meaning |
|--------|---------|---------|
| `rule_violated` | `violation` | The rule does not hold in a complete window |
| `no_subject_event` | `nothing_observed` | The source confirmed that it sent no subject event |
| `sequence_gap` | `incomplete` | A sequence number is missing |
| `sequence_conflict` | `incomplete` | A number is not above the last one, and the event is no duplicate |
| `event_refused` | `incomplete` | A line is damaged, breaks the event schema or names another source |
| `window_mismatch` | `incomplete` | A window close disagrees with the events or the close before it |
| `stream_cut` | `incomplete` | The events end inside a window, or the windows do not reach from `period.start` to `period.end` |
| `no_window` | `incomplete` | No window close was received |
| `verdict_undecided` | `incomplete` | The monitor decided neither way, or reached a limit |
| `monitor_failed` | `incomplete` | The monitor did not start, was killed or refused its input |
| `rule_changed` | `incomplete` | The rule file or the request changed during the session |

## Behavior

### The source

- A source SHALL number its events from 1 in steps of 1, window closes
  included. The number belongs to the source and SHALL NOT start again, neither
  at a window close nor at a restart.
- A source that cannot read its last number back after a restart SHALL continue
  above every number it may have used. The jump shows as a gap, and the session
  in which it falls is incomplete.
- A source SHALL send a window close at the end of every window, also when it
  sent nothing else in it. Zero is a valid count, and only a close with
  `accesses` 0 confirms that no access was sent.
- `window.opened` SHALL be the `time` of the source's previous window close, or,
  for its first window and after a time in which it did not record, the time it
  began to record.
- A `time` SHALL be an RFC 3339 date and time with an offset, `Z` or `+hh:mm`.
  Times are compared as instants, never as text.
- A `source` SHALL be the name of a system, taken from the configuration of the
  deployment. It SHALL NOT name a person or a record, or be built from a value
  in an event.

### The consumer

- Order SHALL be the order of the sequence numbers. A consumer SHALL NOT order
  events by time.
- Two events with the same source and sequence number whose members are all
  equal are duplicates. A consumer SHALL drop the copy and count the event once.
- Any other event whose number is not above the last one received, a late event
  included, is a `sequence_conflict`. It does not fill a gap.
- A gap is a longest run of numbers that were not received, between the first
  number of the session and the last number received. The first number of the
  session is the lower of the first number received and the `sequence` of the
  first window close less its `events`.
- A window is complete when its close was received and all of these hold:
  - every number from the `sequence` of the close less `events`, up to the close,
    was received;
  - `accesses` equals the number of accesses received in it;
  - when a close was received before it, its first number follows that close and
    `opened` equals the `time` of that close.
- A consumer SHALL run the rule only on a complete window. In a window that lost
  an event the missing event may be the one that satisfies the rule.
- A session SHALL begin with the first event of the file or stream. A consumer
  that joins a running stream SHALL begin it after the next window close it
  receives. A consumer SHALL NOT skip an event of a file.

### The tool that writes the result

- `period.start` and `period.end` SHALL be the period asked for. Where none was
  asked for, `start` is `opened` of the first window, and `end` is the later of
  the `time` of the last window close and that of the last event received. With
  no such value, both are the time at which the session ended.
- `covered_until` SHALL be the end of the last window for which it and every
  window before it are complete and decided, when the first window opened no
  later than `period.start`. Otherwise, and when there is no such window, it
  equals `period.start`. It can be after `period.end`, because a window seldom
  closes at the exact time asked for.
- `events` and `subjects` SHALL count the windows whose close was received:
  `expected` the numbers the source stated, `seen` the events received, without
  the closes and without duplicates.
- The outcome SHALL be the first of these that applies:
  1. `violation`: the rule does not hold in a complete window, whatever the other
     windows show. An `incomplete` reason that also applies is listed too.
  2. `incomplete`: a reason of that outcome applies.
  3. `nothing_observed`: `subjects.expected` and `subjects.seen` are 0.
  4. `pass`.
- A `pass` and a `nothing_observed` SHALL have `expected` equal to `seen` in both
  counts and `covered_until` not before `period.end`.
- `violations` SHALL hold the first violation of each window in which the rule
  does not hold. `window_sequence` is the number of the window close and
  `event_sequence` that of the event the monitor names, or of the close when it
  names none.
- `gaps.count` and `violations.count` SHALL be the full numbers. Their lists hold
  at most the first 100 entries, in sequence order.
- `rule.authority` and `rule.identity` SHALL be those of the monitor request's
  program source, and `rule.clause` the one clause the result is about. A request
  with several clauses gives one result for each.
- `rule.digest` SHALL be the SHA-256 digest of the bytes of the rule file, and
  `rule.request_digest` that of the monitor request, both read when the session
  begins. A result SHALL NOT be written for a request that names a further source
  file, because no digest here covers it.
- The tool SHALL compare both files with the digests after each run of the
  monitor, and SHALL NOT use the verdict of a run after which they differ.
- A result SHALL NOT hold a person, an item or any other content of an event.
  Its text members are closed lists or bounded patterns, and every object
  refuses an unknown member.

### What the schemas do not enforce

JSON Schema does not compare two members. A reader of a result SHALL refuse one
that breaks a rule it can check: `expected` and `seen` that differ, or a
`covered_until` before `period.end`, on a `pass` or `nothing_observed`; a
`period.end` or `covered_until` before `period.start`; a range whose `last` is below its `first`; and a `count`
that does not fit its list. A reader SHALL also refuse a document that repeats a
member, which many JSON parsers accept.

A pattern cannot tell a system name from a person's name, and it accepts a day
that a month does not have.

### What stays undetected

These losses leave no trace in the events:

- an access or audit that the source never numbered, or numbered with a wrong
  kind, actor, item or category;
- a loss before the first or after the last event received, when no period was
  asked for. The period and `covered_until` then show only what was covered;
- a source whose clock is wrong;
- accesses that a rule does not watch. A `pass` says that accesses were sent and
  that the rule held, not that one was in a watched category.

A numbered stream holds the actor and item of each observation. It needs the same
protection as the FR-055 log.

### Relation to the other monitor requirements

FR-055 stays as it is: its log, its reader's check and its pass conditions apply
to the log of each window. The rules that
[FR-056](./FR-056-runtime-monitor-boundary-rule-gaps.md) and
[FR-059](./FR-059-display-and-sink-rules-as-runtime-monitors.md) classify stay
uncheckable at run time, and no event carries the sink fields of
[FR-060](./FR-060-audit-event-records-sink.md). A result for such a rule becomes
possible when its observation contract exists. As FR-059 requires for a missing
value, a missing event never gives a non-violation here.
[FR-058](./FR-058-clause-output-evidence-producers.md) names no producer for this
result.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-061-AC-1 | An event without `schema`, `source`, `sequence`, `time` or `observation` is refused, and the message names the missing member. | Test |
| FR-061-AC-2 | A window close without `window`, or whose `window` lacks `opened`, `events` or `accesses`, is refused, and the message names the missing member. A close with `events` 0 and `accesses` 0 is accepted. | Test |
| FR-061-AC-3 | An access or audit with a `window`, a close with a nonempty actor, item, action or classification, and a close with `events` 0 and `accesses` 1 are each refused. | Test |
| FR-061-AC-4 | The observations of the shipped FR-055 log are accepted unchanged in events, and `AccessObservation` has exactly the members of the record in the shipped rule file. A kind of 3, a category FR-023 does not name and an unknown member are refused. | Test |
| FR-061-AC-5 | A `time` without an offset, a `sequence` that is 0, negative, fractional or text, and a `source` that is empty, over 64 characters, or holds an upper-case letter, a space or `@` are each refused. | Test |
| FR-061-AC-6 | From example streams of accepted events, the sequence numbers and window counts alone give the missing number of a lost event, a lost first event and a lost close, the number of a duplicate, a window that was cut, a window that is empty and confirmed, and a disagreeing access count. The complete stream gives none of these. | Test |
| FR-061-AC-7 | A result without any one member of the Outputs table, at the top level or nested, is refused, and the message names it. | Test |
| FR-061-AC-8 | A result with a member `person`, `actor` or `item` in any of its objects, the entries of its lists included, is refused, and the message names it. | Test |
| FR-061-AC-9 | A result for each outcome is accepted, for `violation` also with a gap beside it and for `incomplete` with each of its reasons. | Test |
| FR-061-AC-10 | Each of these is refused: a `pass` with a gap, a reason, a violation, no window, no event or no subject event; a `nothing_observed` with a subject event, a gap or no window; a `violation` without an event, a position or `rule_violated`; an `incomplete` without a reason, with a violation, or with a reason of another outcome; a gap without `sequence_gap` or the reverse; no window without `no_window` or the reverse. | Test |
| FR-061-AC-11 | Every text member the result schema reaches is a constant, a closed list or an anchored pattern with a maximum length, and no member name or listed value holds `access`, `audit`, `actor` or `item`. | Test |
| FR-061-AC-12 | The FR-055 log made from each window of the complete example stream passes the FR-055 reader's check and gives category `success` in `fsl monitor`. | Test |

## Dependencies

- **Upstream**: [FR-055](./FR-055-offline-access-logging-monitor.md) owns the
  observation, the log and the rule;
  [FR-057](./FR-057-audit-event-records-access.md) names the audit fields;
  [FR-002](./FR-002-emitted-json-schemas.md) owns the emitted schemas; FSL FR-644
  owns the monitor request and summary.
- **Downstream**: the monitoring command of PLAT-1555 reads the events and writes
  the result.
