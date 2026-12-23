---
id: FR-062
title: "A Rust crate exports the run-time monitoring contracts"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-061"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-security/FR-055"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-security/FR-063"
    type: "depends_on"
---
# FR-062: A Rust crate exports the run-time monitoring contracts

## Description

A Rust program that writes or reads the contracts of
[FR-061](./FR-061-monitor-events-and-session-result.md) and
[FR-063](./FR-063-numbered-sink-event.md) needs their schemas, and
its tests need examples with known answers. The crate
`agent-ix-monitoring-contracts` in `crates/monitoring-contracts/` gives it both
from a release of this module, so that it keeps no copy.

## Inputs

- The schemas under `spec_objects_security/schemas/`.
- The rule and the monitor request of
  [FR-055](./FR-055-offline-access-logging-monitor.md).
- The rules and requests that the generator of
  [FR-064](./FR-064-monitor-rule-from-flow-rule.md) gives for the fixture model.
- The example streams and results under `tests/fixtures/monitoring/`.

## Outputs

Always:

| Item | Content |
|------|---------|
| `EVENT_SCHEMA_ID`, `SINK_EVENT_SCHEMA_ID`, `RESULT_SCHEMA_ID` | The `$id` of the schema of the numbered event, of the numbered sink event and of the session result |
| `SCHEMAS` | The `$id` and text of these three schemas and of every schema of this module that they refer to, directly or not |
| `EXTERNAL_SCHEMA_IDS` | The `$id` of each schema that `SCHEMAS` refer to and that the crate does not hold |

With the feature `examples`:

| Item | Content |
|------|---------|
| `RULE`, `REQUEST` | The text of the access-logging rule and of its monitor request |
| `EXAMPLES` | For each example of access events: its name, source, stream, the period asked for if any, the verdict on each window that is run, and the session to expect |
| `SINK_EXAMPLES` | For each example of sink events: the same, and the text of the generated rule and of its monitor request |
| `ENDED` | The time at which every example session ends |
| `FSL_VERSION` | The release of `fsl` that gave the verdicts |
| `RESULTS_VALID`, `RESULTS_REFUSED` | The name and text of each example result that the schema accepts or refuses |

## Behavior

- Each text SHALL be the file of this repository, included when the crate is
  compiled. The repository SHALL NOT hold a second copy of a text or of a recorded
  verdict.
- The crate SHALL have no dependency and no build script.
- The feature `examples` SHALL be off by default.
- The crate SHALL NOT evaluate a monitor rule, as
  [NFR-009](../non-functional/NFR-009-access-monitor-rule-source.md) and
  [NFR-008](../non-functional/NFR-008-generated-monitor-clause-provenance.md)
  require. A verdict in it is what `fsl monitor` gave.
- An example SHALL have one verdict for each window that FR-061 lets the rule run
  on, in the order of the windows, and no other.
- The examples SHALL show each condition of the rules that they are run with. When a condition is taken away, or accepts
  more or less than it should, the verdict on at least one example changes. A change of the rule that changes no verdict on
  any input is not such a condition.
- A change of a schema, an example or an exported type SHALL raise the version of
  the crate in the same change. A user pins that version and a release tag.
- The crate SHALL NOT be published to a registry, and is no part of the npm
  package.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-062-AC-1 | Each key of `SCHEMAS` is the `$id` of its text, each text equals the shipped schema file, and the three ids are those of the two events and the result. | Test |
| FR-062-AC-2 | `SCHEMAS` are the schemas of this module that the three contracts reach through `$ref`, all of them and no other. The other schemas they reach are those in `EXTERNAL_SCHEMA_IDS`, and semantic-core has each of them. | Test |
| FR-062-AC-3 | Every example stream and every example result in the repository is exported once under its file name, with the text of the file. An example with a period asked for uses one of those streams. No two examples of both lists have the same name. `RULE` and `REQUEST` equal the shipped files, and the rule and request of each sink example equal files that FR-064-AC-1 compares with the generator. | Test |
| FR-062-AC-4 | For each example of both lists, `fsl monitor` gives the recorded verdicts, on the same windows and in the same order. | Test |
| FR-062-AC-5 | The crate has no dependency, no build script and no code that evaluates a rule, and `examples` is no default feature. A change of what it exports comes with a new version. | Inspection |
| FR-062-AC-6 | In one example each, the audit differs from the sound one in the actor, in the item, in the action, and in nothing else, and the access is not audited. The unaudited accesses of one more example differ from the watched one only in the category, and have every category of FR-023 except `health`, and none. | Test |
| FR-062-AC-7 | For each condition of the access rule, and of the two generated rules that the sink examples use, `fsl monitor` gives another verdict on a named example when the condition is removed or widened. | Test |

## Dependencies

- **Upstream**: [FR-061](./FR-061-monitor-events-and-session-result.md) for the
  contracts and the session rules, [FR-063](./FR-063-numbered-sink-event.md) for
  the sink event, [FR-055](./FR-055-offline-access-logging-monitor.md) for the
  access rule and its request, and
  [FR-064](./FR-064-monitor-rule-from-flow-rule.md) for the generated ones.
