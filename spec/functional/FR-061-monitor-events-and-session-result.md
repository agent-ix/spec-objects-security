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

- the numbered event, for a live stream or a file: one observation with
  its source, sequence number and time, and at each window close the source's
  own count of what it sent. This requirement defines the event for the FR-055
  observation; [FR-063](./FR-063-numbered-sink-event.md) defines a second one, for
  a write to a data sink, and [FR-067](./FR-067-numbered-reading-event.md) a third,
  for a reading;
- the monitoring session result: what one run of a monitor over such events
  covered, and its outcome.

Both are TypeSpec models of this module, shipped as schemas under
[FR-002](./FR-002-emitted-json-schemas.md). This requirement runs no monitor. It
states the rules a tool that runs one has to follow. They are the same for the three
events, apart from the differences for readings that FR-067 states.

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
| Session result | `MonitoringSessionResultV2.json` | `monitoring-session-result/v2` |
| Session result, first version | `MonitoringSessionResultV1.json` | `monitoring-session-result/v1` |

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
of a window is the `observation` of each event in its range and of its close, in
sequence order and stamped from 0, and then the end line.

### Monitoring session result

One JSON object for one source, one rule and one session.

| Member | Value |
|--------|-------|
| `schema` | `monitoring-session-result/v2` |
| `criterion` | The id of the one criterion that the session was recorded for |
| `record` | The contract of the events: `numbered-monitor-event/v1`, `numbered-sink-event/v1` or `numbered-reading-event/v1` |
| `source` | The `source` of the events |
| `period` | `start` and `end` of the period the session was to cover |
| `covered_until` | The end of the coverage that is complete from `period.start` on |
| `span` | `first_sequence` and `last_sequence`: the first number of the session and that of the last window close received. `opened` and `closed`: `opened` of the first window close received and `time` of the last. There exactly when `windows` is above 0 |
| `windows` | The number of window closes received |
| `events` | `expected` and `seen` numbers of events |
| `subjects` | `expected` and `seen` numbers of subject events |
| `watched` | `count` of the subject events that the rule had to check, the number `unclassified`, and `first` and `last`, the earliest and the latest `time` of a watched one, both exactly when `count` is above 0 |
| `gaps` | `count`, and `ranges` of missing sequence numbers, each with `first` and `last` |
| `violations` | `count`, and `positions`, each with `window_sequence` and `event_sequence` |
| `faults` | Why a source of readings could not state them all: a list out of `cancelled`, `killed`, `late`, `limit`, `monitor_stopped`, `no_end`, `out_of_order`, `refused`, `repeated` and `unclear` |
| `lines` | `count` and `digest` of the lines that the session took |
| `rule` | `authority`, `identity`, `clause`, `digest` and `request_digest` |
| `replaces_rule` | The digests of earlier rule files and requests that this rule replaces, as a person stated them; often empty |
| `fsl_version` | The release that the `fsl` executable prints: three numbers with points between them |
| `ended` | `false` in the record of a session that has not ended, or `true` |
| `outcome` | `pass`, `nothing_observed`, `violation` or `incomplete` |
| `reasons` | Why the outcome is not `pass`; empty for `pass` |

Version 1 has neither `criterion`, `record`, `span`, `watched`, `faults`, `lines`,
`replaces_rule` nor `ended`. Every other member is the same. Its schema stays, so that
a stored result can be read. It does not say for which criterion the session was
recorded, what the session followed or what the rule had to check.

Every number of events, windows, gaps, violations and lines in a result or a window
close is an integer from 0 to 9007199254740991, the largest that every JSON reader
holds exactly.

A reader SHALL refuse a result with a `record` that it does not know, because it
cannot say what a subject event is there.

A subject event is an event of a kind a rule is about:

| Event | Subject event | `subjects.expected` |
|-------|---------------|---------------------|
| `numbered-monitor-event/v1` | An access, whatever its category | The sum of `window.accesses` |
| `numbered-sink-event/v1` | A write of a kind that the clause name of the rule states ([FR-064](./FR-064-monitor-rule-from-flow-rule.md)), whatever its category | The sum of the counts in `window.writes` for these kinds |
| `numbered-reading-event/v1` | A reading, kind 1 ([FR-067](./FR-067-numbered-reading-event.md)) | The sum of `window.readings` |

The kind is the one in the event. `subjects` holds totals. For sink events the
comparison of a window with its close is made for each kind by itself, as Windows
and gaps says. The result names no other concept of a rule, so that another rule can
use it.

The reasons are a closed list:

| Reason | Outcome | Meaning |
|--------|---------|---------|
| `rule_violated` | `violation` | The rule does not hold in a window it was run on |
| `no_subject_event` | `nothing_observed` | The source confirmed that it sent no subject event |
| `sequence_gap` | `incomplete` | A sequence number is missing |
| `sequence_conflict` | `incomplete` | A number is not above the last one received, and the event is no duplicate |
| `event_refused` | `incomplete` | A line is damaged, breaks the event schema or names another source |
| `window_mismatch` | `incomplete` | A window close disagrees with the events or with the close before it |
| `stream_cut` | `incomplete` | The last event received is no window close, or the windows do not reach from `period.start` to `period.end` |
| `no_window` | `incomplete` | No window close was received |
| `verdict_undecided` | `incomplete` | The monitor decided neither way or reached a limit, or a limit of the tool was reached |
| `monitor_failed` | `incomplete` | The monitor did not start, refused its input, or was killed for another reason than a limit of the tool, or the tool was told to stop it and left a window on which the rule had to be run |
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
  sent nothing else in it. Zero is a valid count, and only a close that states 0
  subject events confirms that none was sent.
- `window.opened` SHALL be the `time` of the source's previous window close, or,
  for its first window and after a time in which it did not record, the time it
  began to record.
- A `time` SHALL be an RFC 3339 date and time with an offset, `Z` or `+hh:mm`.
  Times are compared as instants, never as text. A source SHALL write a leap
  second as second 59 or as the following second, never as second 60.
- A `source` SHALL be the name of a system, taken from the configuration of the
  deployment. It SHALL NOT name a person or a record, or be built from a value
  in an event.

### What the consumer counts as received

- A session SHALL read events of one contract, which is fixed before it begins. An
  event of another contract breaks the schema and is refused.
- For `numbered-sink-event/v1`, a tool SHALL refuse a rule whose clause name states
  no kinds, before the session begins. Which writes count as subject events would
  be unknown.
- A tool SHALL refuse a rule file without a `watches` line for its clause
  ([FR-064](./FR-064-monitor-rule-from-flow-rule.md)) before the session begins, for
  each of the three events. It SHALL NOT count any event as watched by such a
  rule. What the rule had to check would be unknown.
- Order SHALL be the order of the sequence numbers. A consumer SHALL NOT order
  events by time.
- A consumer SHALL refuse a line that is damaged, breaks the event schema or
  names another source (`event_refused`).
- A line is damaged when it is not exactly one JSON object in valid UTF-8. An
  empty line is damaged, and so is a line with an unpaired surrogate, such as
  `\ud800`, in a text. A line break after the last line does not make an empty
  line.
- A line is damaged also when it repeats a member, when a `time` names no real
  instant or has the second 60, when an integer is written as `-0` or with a
  fraction or an exponent, such as `41.0`, and when it is longer than a limit for
  a line that the tool states.
- Two events with the same source and sequence number whose members are all
  equal are duplicates. A consumer SHALL drop the copy and count the event once.
- Any other event whose number is not above the last one received, a late event
  included, is a `sequence_conflict`.
- Every other event is received. A refused line and a conflicting event are not:
  their number fills no gap, and they are in no window and no count. The first
  event received with a number stands.
- A refused window close is therefore a lost one:
  - with an event received before it and one after it, its number is a gap;
  - when events of its window were received and no close after them, they are in
    an unfinished window, which is a `stream_cut`;
  - without an event received before it, it gives no gap and no `stream_cut` of
    its own;
  - when no other close was received, `no_window` applies.
- A session SHALL begin with the first event of the file or stream. A consumer
  that joins a running stream SHALL begin it after the next window close it
  receives. A consumer SHALL NOT skip an event of a file before the end of the
  session.
- When a period was asked for, a session SHALL end at the first window close
  received whose `time` is not before `period.end`, for a file as for a stream.
  No line after it is part of the session, except as
  [FR-067](./FR-067-numbered-reading-event.md) states for readings. A tool that
  knows of such a line SHALL say so beside the result, which has no member for it.
- A session also ends when the input ends, or when the tool ends it: at a signal,
  at a limit, or because no such window close arrived in time. The tool SHALL
  judge every event that it received before that end. The exceptions are
  `rule_changed` and a tool that is told to stop the monitor, after which no
  window is run. When a tool that is told to stop leaves a window on which the
  rule had to be run, it SHALL give the reason `monitor_failed`, and that window
  is not covered.

### Windows and gaps

- The range of a window is the numbers from the `sequence` of its close less
  `events` up to the number before the close. It is empty when `events` is 0.
- A window has no range when it would begin below 1, which is when `events` is
  not below `sequence`, or when it would begin at or before the close received
  before it. Its count is then used for nothing.
- The first number of the session is the first number of the range of the first
  window close received, when that has a range, and else the first number
  received.
- A gap is a longest run of numbers that were not received, up to the last number
  received (`sequence_gap`). The search for gaps begins with the lower of the
  first number of the session and the first number received. No gap holds a number
  below 1.
- So when the close of the first window is lost and events of that window were
  received, those events are below the first number of the session, and the lost
  close is a gap below it. A session that ends before them is then not followed by
  this one, and no number between the two counts as covered.
- Each of these is a `window_mismatch`:
  - a window close without a range;
  - a window of which every event was received, but not the number of subject
    events that its close states. For sink events, this holds for each kind of the
    rule by itself: one prompt less and one tool call more than stated is a
    mismatch, although the totals are equal;
  - a window whose range does not begin with the number after the close received
    before it, or whose `opened` is not the `time` of that close;
  - a window close whose `time` is before its `opened`;
  - a received event that is no close, is in no range and has a number below that
    of the last window close received.
- Of the counts in `window.writes`, only those for the kinds of the rule are
  compared with the events. A close that is wrong about another kind gives no
  `window_mismatch`. It changes no outcome, because the rule is not about that kind.
- An event after the last window close is in an unfinished window (`stream_cut`).
  So every event received is in one window, in the unfinished one, or gives a
  `window_mismatch`.
- A session that received no event gives `no_window` and no `stream_cut`, also
  when a period was asked for.

### Which windows are run and which are covered

These are two questions. The first is about the events of one window, the second
about what lies between windows.

- A consumer SHALL run the rule on a window when all of these hold:
  - it has a range, and every number of the range was received;
  - the number of subject events that the close states equals the number of them
    received in the range, for sink events for each kind of the rule by itself;
  - the number before the range is not that of a received event that is no window
    close and no fault of [FR-067](./FR-067-numbered-reading-event.md), which would
    show that the window began earlier than its close states;
  - no `sequence_conflict` with a number of the range came before the close.
- A consumer SHALL NOT run the rule on any other window. An event that is missing
  or doubtful there may be the one that satisfies the rule.
- A consumer MAY set limits on the events in a window, on the time and the output
  of one run and on the lines of a session, and SHALL state them. A window over
  the limit of events is not run, a run over the limit of time or output is
  stopped, and a session ends at the limit of lines. Each of these is a
  `verdict_undecided`, and no such window is covered.
- A lost close, or a restart between two windows, does not stop the rule from
  running on the window after it. A violation found there is a `violation`, with
  the incomplete reasons beside it.
- A window is covered when the rule was run on it and decided, and the window
  gives no `window_mismatch`.
- An event that is no close and is in no range leaves the window that closes
  after it uncovered when its `time` is not before that window's `opened`; an
  earlier one is of an earlier window and gives `window_mismatch` alone.

### The tool that writes the result

- `period.start` and `period.end` SHALL be the period asked for. A period is asked
  for with both times. A tool SHALL refuse one time without the other, and an end
  that is before the start; the two may be the same instant. Where no period was
  asked for, `start` is `opened` of the first window close received, and `end`
  is the latest of `start`, the `time` of the last window close and that of the
  last event received. Without a window close, both are the time at which the
  session ended.
- A tool MAY write a result for a session that has not ended, so that a violation is
  recorded when it is found. Such a result SHALL be the one of a session that was
  asked for the same `start` and ended at the last window close judged so far:
  `period.end` is the `time` of that close, or `period.start` when that is later.
  Its `ended` SHALL be `false`, and that of every other result `true`.
- `criterion` SHALL be the criterion that the tool was told to record the session for.
  A tool SHALL refuse an id that the schema does not accept before the session begins.
- `span.first_sequence` SHALL be the first number of the session as Windows and gaps
  defines it, also when that event was not received.
- A subject event is **watched** when the `watches` lines of the rule file for the clause
  ([FR-064](./FR-064-monitor-rule-from-flow-rule.md)) say so. `watched.count` SHALL count
  the watched events among those that `subjects.seen` counts, and `unclassified` those
  among them that have no category, whether they are watched or not.
- `lines` SHALL count every line that the session took until it ended: also a refused
  line, a repeated event and the window close that ends the session, and no line before
  its first event or after its end. `lines.digest` is the SHA-256 digest of the bytes of
  these lines in their order, each followed by one line feed. A carriage return belongs
  to its line. A last line without a line feed counts as if it had one. For a line that
  the tool did not keep, because it is over the limit of its length, the tool SHALL put a
  text there that no line within the limit can be, and SHALL state it.
- `faults` SHALL be empty unless `record` is `numbered-reading-event/v1`, and with the
  outcomes `pass` and `nothing_observed`. `faults` and `replaces_rule` SHALL be in
  alphabetical order.
- `covered_until` SHALL be the `time` of the last window close for which that
  window and every window before it are covered, when the first window opened no
  later than `period.start` and that `time` is not before `period.start`.
  Otherwise it equals `period.start`. It can be after `period.end`, because a
  window seldom closes at the exact time asked for. For readings,
  [FR-067](./FR-067-numbered-reading-event.md) states further windows that it does
  not reach.
- `windows` SHALL count every window close received. `events` and `subjects`
  SHALL count the windows that have a range: `expected` the numbers their closes
  state, `seen` the events received in the ranges. For sink events, both numbers
  of `subjects` are totals over the kinds of the rule. They can be equal in a session
  in which a window states other numbers for the single kinds than were received.
  The outcome is then still `incomplete` with `window_mismatch`, or `violation` with
  that reason beside it. The result has no member that says which kind differs. A
  tool SHOULD say it beside the result.
- The outcome SHALL be the first of these that applies:
  1. `violation`: the rule does not hold in a window it was run on, whatever the
     rest shows. Every `incomplete` reason that also applies is listed too. The
     window may be empty, because a window close alone can break a rule.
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
  program source, and `rule.clause` the one clause the result is about. A tool
  SHALL give one result for each clause of a request with several, or refuse such
  a request before the session begins.
- The tool SHALL refuse a request whose `authority` or `identity` the result
  schema does not accept, before it starts the session, and SHALL NOT change such
  a name. `fsl` 0.3.1 accepts any text that is not blank, line breaks and `@`
  included. The result accepts at most 128 ASCII letters, digits and `.`, `_`,
  `:`, `/`, `-`, with a letter or digit at both ends, such as `demo:wind` or
  `ix://acme/orders`.
- The tool SHALL refuse an `fsl` whose version is not three numbers with points
  between them, such as `0.4.0-rc.1`, before it starts the session. The result
  schema does not accept such a version.
- `rule.digest` SHALL be the SHA-256 digest of the bytes of the rule file, and
  `rule.request_digest` that of the monitor request, both read when the session
  begins. A result SHALL NOT be written for a request that names a further source
  file, because no digest here covers it.
- The tool SHALL compare both files with the digests after each run of the
  monitor and once more when the session ends. When they differ, it SHALL give
  the reason `rule_changed`, SHALL NOT use the verdict of that run, and SHALL NOT
  run the rule again in the session.
- A result SHALL NOT hold a person, an item or any other content of an event.
  Its text members are closed lists or bounded patterns, and every object
  refuses an unknown member.

### What the schemas do not enforce

JSON Schema does not compare two members. A reader of a result SHALL refuse one
that breaks a rule it can check: `expected` and `seen` that differ, or a
`covered_until` before `period.end`, on a `pass` or `nothing_observed`; a
`period.end` or `covered_until` before `period.start`; a range whose `last` is
below its `first`; and a `count` that does not fit its list. A reader SHALL also
refuse a document that repeats a member, which many JSON parsers accept.

In version 2 it SHALL also refuse:

- a `faults` or `replaces_rule` that is not in alphabetical order;
- a `watched.count` or `watched.unclassified` above `subjects.seen`, and a
  `watched.first` after `watched.last`;
- a `lines.count` below `windows` and `events.seen` together, because each window close
  and each event is a line;
- a `span.last_sequence` below `span.first_sequence`, and a listed violation that does
  not lie between the two;
- on a `pass` or `nothing_observed`: a `span` with more or fewer numbers than `windows`
  and `events.seen` together, one that opened after `period.start`, and one that closed
  before `period.end`.

A pattern cannot tell the name of a system or a rule from a person's name, and it
accepts a day that a month does not have and the second 60.

### What stays undetected

These losses leave no trace in the events:

- an access or audit that the source never numbered, or numbered with a wrong
  kind, actor, item or category;
- a loss before the first or after the last event received, when no period was
  asked for. The period and `covered_until` then show only what was covered;
- the loss of whole windows before the first event received, when a period was
  asked for and they close at or before `period.start`. They are outside that
  period;
- a source whose clock is wrong;
- subject events that a rule does not watch. A `pass` says that subject events
  were sent and that the rule held, not that one was in a watched category, or
  that each kind the rule is about was among them. `watched` says how many were in a
  watched category. A reader SHALL NOT read a `pass` with a `watched.count` of 0 as
  evidence that the rule held.

For sink events, [FR-063](./FR-063-numbered-sink-event.md) names further losses, and
for readings [FR-067](./FR-067-numbered-reading-event.md) does.

A numbered stream holds the actor and item of each observation. It needs the same
protection as the FR-055 log.

### Relation to the other monitor requirements

FR-055 stays as it is: its log, its reader's check and its pass conditions apply
to the log of each window. As
[NFR-009](../non-functional/NFR-009-access-monitor-rule-source.md) requires, only
FSL evaluates the access rule, in a consumer and in the tests of this
requirement. [NFR-008](../non-functional/NFR-008-generated-monitor-clause-provenance.md)
requires the same for a generated rule. Of the rules that
[FR-056](./FR-056-runtime-monitor-boundary-rule-gaps.md) classifies, the four about
data sinks can have a result here, over the events of FR-063. The two about a trust
boundary cannot. As [FR-059](./FR-059-display-and-sink-rules-as-runtime-monitors.md)
requires for a missing value, a missing event never gives a non-violation here.
[FR-058](./FR-058-clause-output-evidence-producers.md) names no producer for this
result.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-061-AC-1 | An event without `schema`, `source`, `sequence`, `time` or `observation` is refused, and the message names the missing member. | Test |
| FR-061-AC-2 | A window close without `window`, or whose `window` lacks `opened`, `events` or `accesses`, is refused, and the message names the missing member. A close with `events` 0 and `accesses` 0 is accepted. | Test |
| FR-061-AC-3 | An access or audit with a `window`, a close with a nonempty actor, item, action or classification, a close with `events` 0 and `accesses` 1, and a `window` with a further member are each refused. | Test |
| FR-061-AC-4 | The observations of the shipped FR-055 log are accepted unchanged in events. A member of an observation without its type or value, with another type or with a further member is refused, and `AccessObservation` has exactly the members of the record in the shipped rule file. A kind of 3, a category FR-023 does not name and an unknown member are refused. | Test |
| FR-061-AC-5 | A `time` without an offset, a `sequence` that is 0, negative, fractional or text, and a `source` that is empty, over 64 characters, or holds an upper-case letter, a space or `@` are each refused. | Test |
| FR-061-AC-6 | A reference reader of the session rules above, run on example streams, gives the expected outcome, reasons, gaps, violations, counts, period, `covered_until` and windows run, and each result it writes is accepted by the result schema. It evaluates no monitor rule: the verdict of each window it runs is recorded with the example, as [FR-062](./FR-062-monitoring-contracts-crate.md) states, and a recorded verdict that is missing or that no window uses is a failure. The streams are: complete, violated, confirmed empty and without events, the last also with a period asked for; a lost event, a lost first event, a lost close, a cut window and events without any close; a duplicate, a reordered pair, a skipped number and a number used twice, before and after the close of its window; a damaged line, also one with a repeated member, with a day that does not exist, with the second 60, with an integer as `41.0` or `-0`, and an empty one at the end, a refused close, also as the only, the first and the last line and for a window without events, and an event of another source; a wrong access count, an understated count that leaves an event in no window, a count that is not below its number, with and without events before it, one that reaches the close before and a close before its own `opened`; a restart inside a window, one between windows and one with a jump in the numbers, and a violation after a lost close and after a restart. | Test |
| FR-061-AC-7 | A result of either version without any one member that its version has in the Outputs table, at the top level or nested, is refused, and the message names it. A result of either version that lists a reason twice is refused. This holds for `span` when there is a window, and for `watched.first` and `watched.last` when an event was watched. | Test |
| FR-061-AC-8 | A result with a member `person`, `actor` or `item` in any of its objects, the entries of its lists included, is refused, and the message names it. | Test |
| FR-061-AC-9 | A result for each outcome is accepted, for `violation` also with a gap beside it and in a window without events, and for `incomplete` with each of its reasons. So is a violation of a session that has not ended. | Test |
| FR-061-AC-10 | In both versions of the result, each of these is refused: a `pass` with a gap, a reason, a violation, no window, or 0 as an `expected` or `seen` number of events or subject events; a `nothing_observed` with an `expected` or `seen` subject event, a gap, no window, no reason or another reason; a `violation` without a window, a position or `rule_violated`, or with `no_subject_event`; an `incomplete` without a reason, with a violation, or with a reason of another outcome; a gap without `sequence_gap` or the reverse; no window without `no_window` or the reverse; no window with any number of events or subject events above 0; a `count` of 0 with an entry in its list, or above 0 with none; a list of gaps or of violation positions with more than 100 entries. | Test |
| FR-061-AC-11 | Every text member the result schema reaches is a constant, a closed list or an anchored pattern with a maximum length, and no member name or listed value holds `access`, `audit`, `actor` or `item`. | Test |
| FR-061-AC-12 | For each window that the reader runs in an example stream, the FR-055 log made from it passes the FR-055 reader's check, and `fsl monitor` gives the recorded verdict, for a violation at the recorded event. A recorded verdict that differs, is missing or belongs to no such window is a failure. | Test |
| FR-061-AC-13 | Over every generated stream of up to three windows with up to two events each, from a source that follows this requirement, with and without restarts that leave events without a close or time unrecorded, and with the verdict that the rule holds in every window: the complete stream gives `pass`, or `nothing_observed` without an access, but `incomplete` after a restart or without a close; and removing any one event never gives `pass` or `nothing_observed`. Every window that is run, with or without a loss, holds exactly the events its source sent in it, so a loss cannot change its verdict. The only exceptions are the losses named under What stays undetected, when no period was asked for: a first event that is in the range of no window, and a last event that follows a window close. | Test |
| FR-061-AC-14 | A result for a rule that is not about access, with the identity `demo:wind`, is accepted, and so is `ix://acme/orders`. An `authority` or `identity` that is empty, over 128 characters, or holds a space, a line break or `@`, and an `fsl_version` that is not three numbers, are each refused. | Test |
| FR-061-AC-15 | With a period asked for, the reference reader ends the session at the first window close not before `period.end`. A stream with a violation, a gap or a damaged line only after that close gives the same result as the stream without what follows it. A stream whose last close is before `period.end` gives `stream_cut`. A period that ends before it starts is refused, and one that ends at the instant at which it starts is not. | Test |
| FR-061-AC-16 | A line with a repeated member, a `time` on 30 February or with the second 60, a `sequence` written as `41.0` or a count written as `-0` is `event_refused`, although a JSON Schema validator accepts such times and numbers. An empty line, a line cut short, one with two objects, one with an unpaired surrogate and one that is not valid UTF-8 are each `event_refused` too. | Test |
| FR-061-AC-17 | The reference reader of FR-061-AC-6, run on example streams of sink events, gives the expected session. The streams and outcomes are: a covered write, `pass`; an uncovered write, `violation` at its event; only writes of kinds that the rule is not about, `nothing_observed`; an event with an unknown kind, one without `categories` and one without `provider`, `incomplete` with `event_refused`; and a covered write without a window close after it, `incomplete`. No window with a refused event is run. | Test |
| FR-061-AC-18 | A window close that states one write too many or too few of a kind that the rule is about gives `window_mismatch`, and the window is not run. So does one that states a write of one such kind under another one, although the totals are equal; `subjects` then has `expected` equal to `seen`, and the outcome is `incomplete`. With the same difference in another kind the result is that of the correct stream. | Test |
| FR-061-AC-19 | A stream of access events in a session over sink events gives `incomplete` with every event refused, and so does the reverse. A sink session with a clause name without kinds is refused before it begins. | Test |
| FR-061-AC-20 | For the shipped access rule and for each generated rule, the reading function of FR-064 gives what the clause watches, and nothing when the `watches` line is taken out: nobody can then count an event as watched. That a session refuses such a rule before its first event, for both kinds of event, is tested where the session runs, in quoin FR-280-AC-50. | Test |
| FR-061-AC-21 | For every example stream and each window close that is later than all before it and not before the first window opened, the reference reader gives for the lines up to that close and a period that ends at its time, member by member, the session over the whole stream with that period asked for. `period.end` is the time of that close. That a tool writes this result for a session that has not ended is tested where the session runs, in quoin FR-280-AC-60. Over readings, the lines up to a close include the faults that directly follow it ([FR-067](./FR-067-numbered-reading-event.md)). | Test |
| FR-061-AC-22 | For the complete stream the reference reader gives the numbers 41 to 46, the time at which the first window opened and that at which the last closed, two watched events with the time of each, and 6 lines. A repeated event adds a line and nothing else. A lost first event leaves `span` as it is. When the close 43 of the first window is lost and 41 and 42 are received, `span.first_sequence` is 44, the first number of the range of the first window close received, and the gap is 43. Without a window close there is no `span`. With another category in the events nothing is watched, and without one the events are unclassified; the outcome stays `pass`. Every result that the reader writes over an example stream keeps the rules under What the schemas do not enforce. | Test |
| FR-061-AC-23 | Each of these is refused: a `criterion` that is empty or holds a space; an unknown `record`, `outcome` or reason; a number of events, windows, gaps, violations or lines below 0 or above 9007199254740991, in a result of either version or in a window close; a fault in a session over accesses, beside a `pass`, twice, or with an unknown name; an unclassified reading; a `span` or a watched time where there is none to state; a number 0 in `span`; a `lines.digest` or an entry of `replaces_rule` that is no digest; a digest that is there twice; and `ended` false with another outcome than `violation`. Each of the ten faults is accepted in an `incomplete` session over readings. | Test |
| FR-061-AC-24 | A result over each example stream is accepted as version 1 when the members that version 2 adds are taken out and `schema` names version 1. The stored examples of version 1 are accepted as that. Neither schema accepts a result of the other version. | Test |

## Dependencies

- **Upstream**: [FR-055](./FR-055-offline-access-logging-monitor.md) owns the
  observation, the log and the rule;
  [FR-057](./FR-057-audit-event-records-access.md) names the audit fields;
  [FR-002](./FR-002-emitted-json-schemas.md) owns the emitted schemas; FSL FR-644
  owns the monitor request and summary.
- **Downstream**: the monitoring command of PLAT-1555 reads the events and writes
  the result; [FR-063](./FR-063-numbered-sink-event.md) and
  [FR-067](./FR-067-numbered-reading-event.md) define the other events that these
  rules apply to; [FR-062](./FR-062-monitoring-contracts-crate.md)
  exports the contracts and the examples to Rust programs.
