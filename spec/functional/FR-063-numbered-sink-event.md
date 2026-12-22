---
id: FR-063
title: "A numbered sink event states one observed write to a data sink"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-061"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-security/FR-023"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-security/FR-002"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-architecture/FR-015"
    type: "depends_on"
---
# FR-063: A numbered sink event states one observed write to a data sink

## Description

A rule about data sinks can be checked on a running system only when the system
says what it wrote, to which sink, and to whom. This requirement defines that
statement: the sink observation, and the numbered event that carries it. The
rules for sources, sessions, windows and results are those of
[FR-061](./FR-061-monitor-events-and-session-result.md). They apply here without
a copy.

The event is a second contract beside `numbered-monitor-event/v1`, and no new
version of it. A system that sends access events changes nothing, and one stream
holds events of one contract only.

## Inputs

- The sink kinds of architecture
  [FR-015](ix://agent-ix/spec-objects-architecture/FR-015).
- The regulated-data categories of
  [FR-023](./FR-023-regulated-data-categories-on-data-classification.md).

## Outputs

| Contract | Schema file | `schema` member |
|----------|-------------|-----------------|
| Numbered sink event | `NumberedSinkEventV1.json` | `numbered-sink-event/v1` |

### The observation

`observation.sample` has exactly these members, in the JSON form in which
`fsl monitor` reads a record:

| Member | Value |
|--------|-------|
| `kind` | 0 for a window close. For a write, the kind of the sink: 1 `ui_screen`, 2 `log`, 3 `export_file`, 4 `analytics_event`, 5 `llm_prompt`, 6 `tool_call`, 7 `outbound_message`, 8 `datastore` |
| `sink` | The id of the `data_sink` in the model |
| `categories` | The set of categories in the data written: 0 `health`, 1 `personal`, 2 `financial`, 3 `physical_operation` |
| `actor_role` | The role for which the system wrote |
| `purpose` | The one purpose of this write |
| `provider` | The id that the model uses as `processor` of a sink, for the party that receives the data |
| `region` | The region that receives the data |

### The event

One JSON object on one line, with the members of an FR-061 numbered event. Two
of them differ:

- `schema` is `numbered-sink-event/v1`;
- `window`, on a window close only, has `opened`, `events` and `writes`. `writes`
  has one count for each of the eight kinds, under the name of the kind: how many
  writes to a sink of that kind the source sent in the window.

## Behavior

### What a source states

- A source SHALL send one event for each write to a data sink that it observes.
- An empty `actor_role`, `purpose`, `provider` or `region` SHALL mean that the
  source does not know the value.
- A `provider` of `none` SHALL mean that the data goes to no processor. No
  processor may have that id. A source that does not know the provider SHALL NOT
  write `none`.
- An empty `categories` SHALL mean that the data holds no regulated category.
- A source that does not know the categories of a write SHALL leave `categories`
  out. The event is then refused, and the session is `incomplete`.
- A source that does not know the kind or the sink of a write SHALL leave that
  member out, with the same effect.
- `actor_role` SHALL name a role and never a person.

### What the schema refuses

- The schema SHALL refuse an event that lacks a member of the observation, has a
  further one, or has a kind or category that is not listed above. A missing value
  is therefore never read as a value.
- It SHALL refuse a write without a `sink` text, a write with a `window`, and a
  window close without `window` or with one of the eight counts missing.
- It SHALL refuse a window close with a sink, category, role, purpose, provider
  or region, and one with `events` 0 and any count above 0.

### What stays undetected

The losses that FR-061 names apply here too. The event is a statement of the
source, so nothing here notices:

- a write that the source did not number;
- a wrong category, purpose, provider, role, region or sink;
- a wrong kind, unless the rule reads the kind and the model gives the sink one
  that the rule is about ([FR-064](./FR-064-monitor-rule-from-flow-rule.md));
- an empty `categories` from a source that did not look;
- `writes` counts whose sum is not `events`, as long as the counts for the kinds
  of the rule are right.

A stream names roles and sinks, and shows who gets which category of data. It
needs the same protection as the log of
[FR-055](./FR-055-offline-access-logging-monitor.md).

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-063-AC-1 | A write and a window close with every member are accepted. The same event without any one of `schema`, `source`, `sequence`, `time` or `observation`, or without any one of the seven members of the observation, is refused, and the message names the missing member. | Test |
| FR-063-AC-2 | A window close without `window`, or whose `window` lacks `opened`, `events`, `writes` or any one of the eight counts, is refused, and the message names the missing member. A close with `events` 0 and eight counts of 0 is accepted. | Test |
| FR-063-AC-3 | Each of these is refused: a write with a `window`; a write with an empty `sink`; a close with a nonempty `sink`, `categories`, `actor_role`, `purpose`, `provider` or `region`, each alone; a close with `events` 0 and a count of 1 for any one kind. | Test |
| FR-063-AC-4 | Each of the eight kinds and four categories is accepted, and so is an empty `categories`. A kind of 9 or `llm_prompt`, a category of 4 or `health`, a repeated category and an unknown member at any level are refused. | Test |
| FR-063-AC-5 | The kinds 1 to 8 and the categories 0 to 3, in this order, are the values of the `kind` list of the architecture module and of the FR-023 list. A value added to either list, or moved in it, fails the test. | Test |
| FR-063-AC-6 | An access event is refused by this schema, and a sink event by that of `numbered-monitor-event/v1`. | Test |
| FR-063-AC-7 | The observations of every example stream that a rule is run on are read by `fsl monitor` with no refused line, and the observation in the schema has exactly the members of the record in the generated rule file. | Test |

## Dependencies

- **Upstream**: [FR-061](./FR-061-monitor-events-and-session-result.md) owns the
  numbered event, the session rules and the result; architecture
  [FR-015](ix://agent-ix/spec-objects-architecture/FR-015) owns `data_sink` and
  its kinds; [FR-023](./FR-023-regulated-data-categories-on-data-classification.md)
  owns the categories; [FR-002](./FR-002-emitted-json-schemas.md) owns the
  emitted schemas.
- **Related**: [FR-060](./FR-060-audit-event-records-sink.md) lets an audit-event
  declaration name the fields that hold these values. It has no field for the
  kind, so the source supplies the kind.
- **Downstream**: [FR-064](./FR-064-monitor-rule-from-flow-rule.md) generates the
  rules that read the observation.
