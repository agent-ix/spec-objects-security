---
id: FR-056
title: "Classify boundary rules before runtime monitor lowering"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-025"
    type: depends_on
  - target: "ix://agent-ix/filament-spec-language/FR-821"
    type: depends_on
  - target: "ix://agent-ix/quire-rs/FR-096"
    type: depends_on
  - target: "ix://agent-ix/spec-objects-security/FR-063"
    type: depends_on
---
# FR-056: Classify boundary rules before runtime monitor lowering

## Description

The module SHALL state which of the six boundary rules declared by
[FR-025](./FR-025-control-safeguards-and-starter-flow-rules.md) can be monitored
on a running system, and why the others cannot. Four can: the rules about data
sinks. Two cannot: the rules about a connection that crosses a trust boundary.

The route is [FR-064](./FR-064-monitor-rule-from-flow-rule.md), which generates a
monitor rule from a declared rule, over the observation of
[FR-063](./FR-063-numbered-sink-event.md). The analysis of FSL
[FR-821](ix://agent-ix/filament-spec-language/FR-821) is not that route: it reads
`quire.flow-report/v1` through `native-analyze/1` and returns `filament-outcome/1`
analysis results. It produces no monitor clause and no monitor request.

## Inputs

- The six `traceability.flow_rules` declarations in the module manifest,
  specified by [FR-025](./FR-025-control-safeguards-and-starter-flow-rules.md).
- The flow report of [FR-096](ix://agent-ix/quire-rs/FR-096), which holds the
  rules and the facts of the model.
- The monitor request of FSL FR-644.
- The observations that a running system can supply: access in
  [FR-055](./FR-055-offline-access-logging-monitor.md) and
  [FR-057](./FR-057-audit-event-records-access.md), and sink writes in
  [FR-063](./FR-063-numbered-sink-event.md).

## Outputs

- For each rule: its predicates, whether it can be monitored at run time, and
  where each predicate gets its value or which fact is missing.

## Behavior

- The module SHALL classify each FR-025 starter rule using its exact manifest
  name and predicate set:

  | Rule | Static predicates | Can be monitored at run time |
  |------|------------------|------------------------------|
  | `health-across-untrusted-boundary` | The subject connection has an outgoing `carries` edge to a `data_classification` whose `regulated_categories` includes `health`, and an outgoing `crosses` edge to a `trust_boundary` whose `trust_level` is `untrusted` or `unknown`. An incoming `protects` edge from a control whose `safeguards` includes `encrypt-in-transit` is an exception. | No. The subject is a connection. Neither the access observation of FR-055 nor the sink observation of FR-063 says which connection the data used, which boundary it crossed or how far that boundary was trusted. No `audit_event` binding records a transfer over a connection. |
  | `personal-across-untrusted-boundary` | Same `carries`, `crosses`, trust-level and exception paths as the health rule, with `regulated_categories` including `personal`. | No, for the same missing facts: the connection used, the boundary crossed and its trust level. |
  | `regulated-data-to-uncovered-processor` | The subject `data_sink` reaches a classification with `regulated_categories` including `health` or `personal` by either incoming `delivers_to` to a `connection` followed by outgoing `carries` to `data_classification`, or direct outgoing `carries` to `data_classification`. Its own `processor_agreement` is `not_covered` or `unknown`. An incoming `protects` edge from a control with `anonymize` is an exception; `processor_agreement: covered` is also an exception, though it cannot satisfy the match. | Yes, by FR-064. The event supplies the categories, the sink and the provider; the model supplies the agreement for that sink and provider, and the controls that protect the sink. |
  | `health-in-llm-prompt-or-tool-call` | The sink's own `kind` is `llm_prompt` or `tool_call`; by either the two-edge `delivers_to`/`carries` path or direct `carries` path it reaches a classification whose categories include `health`; its own agreement is `not_covered` or `unknown`. An incoming protecting control with `anonymize` or `pseudonymize` is an exception; `processor_agreement: covered` is also an exception and cannot satisfy the match. | Yes, by FR-064. The event supplies the kind, the categories, the sink and the provider; the model supplies the kind of the sink, the agreement for that sink and provider, and the controls that protect the sink. |
  | `health-in-log` | The sink's own `kind` is `log`; by either the two-edge `delivers_to`/`carries` path or direct `carries` path it reaches a classification whose categories include `health`. An incoming protecting control with `pseudonymize` is an exception. | Yes, by FR-064. The event supplies the kind, the categories and the sink; the model supplies the kind of the sink and the controls that protect it. |
  | `health-display-unvalidated` | The sink's own `kind` is `ui_screen`; by either the two-edge `delivers_to`/`carries` path or direct `carries` path it reaches a classification whose categories include `health`. An incoming protecting control with `validate-before-display` is an exception. | Yes, by FR-064. The event supplies the kind, the categories and the sink; the model supplies the kind of the sink and the controls that protect it. |

- The module SHALL NOT claim that FR-821 emits monitor clauses merely because
  it generates native temporal analysis claims. FR-821's output is an
  `analyze` result; FR-644's `native-monitor/1` route is a separate interface.
- A rule SHALL count as monitored at run time only when both of these hold:
  - each predicate, with its full path, is mapped either to a field of an admitted
    observation, or to a fact of the model that is looked up by fields of the
    observation. FR-064 holds the only such mapping;
  - the generated clause is admitted by `fsl` and means the same as the declared
    rule, with all its paths and exceptions.
- The mapping SHALL keep the predicate and the path of each condition. A fact of
  the model SHALL NOT be presented as something that was observed: the mapping
  says for each value which of the two it is.
- The mapping SHALL NOT be added to `quire.flow-report/v1`, whose strict shape
  FR-821 reads. It belongs to the observation, which this module owns.
- The module SHALL distinguish the purpose-based display example from
  the six FR-025 rules. FR-025 declares `health-display-unvalidated`, not a
  rule that evaluates a role's purpose; FR-025 records the missing
  role-to-purpose-to-category mapping as a gap. A project can declare a rule about
  the purpose of a sink itself.
- The module SHALL define no observation for the two rules that cannot be
  monitored, until a source can say which connection the data used.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-056-AC-1 | The classification names exactly the six FR-025 starter rules and records each authored graph path, field predicate, `any_of` value, and `unless_any` exception from the manifest. | Inspection |
| FR-056-AC-2 | The classification identifies FR-821's input as `quire.flow-report/v1`, its route as source-driven `native-analyze/1`, and its output as `filament-outcome/1`; it states FR-821 has no monitor-clause output contract and FR-644 is a separate interface. | Inspection |
| FR-056-AC-3 | The generator of FR-064 gives a rule for each of the four rules about sinks, and refuses each of the two rules about a trust boundary, naming its subject. | Test |
| FR-056-AC-4 | The purpose-based display fixture is identified as outside the six FR-025 rules; the rule set is not represented as containing a per-role purpose rule. | Inspection |
| FR-056-AC-5 | The two observations that a rule is run on are those of FR-055 and FR-063, and no schema of this module states an observation of a connection or a trust boundary. | Inspection |
| FR-056-AC-6 | For each of the four rules about sinks, a matching write with a window close yields a settled violation, as FR-059 defines it, from the generated clause. With the same model and observations, changing only its manifest predicate to a non-matching value yields a settled non-violation: `regulated-data-to-uncovered-processor` changes `[health, personal]` to `[financial]` with a health-only write; `health-in-llm-prompt-or-tool-call` changes kinds `[llm_prompt, tool_call]` to `[ui_screen]` with a write to an `llm_prompt` sink; `health-in-log` and `health-display-unvalidated` change categories `[health]` to `[personal]` with a health-only write. Refusal or pending does not satisfy either outcome. | Test |
| FR-056-AC-7 | With the same rule and input from FR-056-AC-6, restoring the original manifest predicate yields a settled violation again. The test exercises the declared rule through the generator rather than a handwritten rule copy. | Test |

## Dependencies

- **Upstream:** [FR-025](./FR-025-control-safeguards-and-starter-flow-rules.md)
  defines the six rules; [FR-055](./FR-055-offline-access-logging-monitor.md)
  and [FR-057](./FR-057-audit-event-records-access.md) define the access
  binding and offline monitor contract;
  [FR-063](./FR-063-numbered-sink-event.md) defines the sink observation; FSL
  FR-644 defines the monitor interface; quire-rs
  [FR-096](ix://agent-ix/quire-rs/FR-096) defines the flow report, and FSL
  [FR-821](ix://agent-ix/filament-spec-language/FR-821) analyzes it statically.
- **Downstream:** [FR-064](./FR-064-monitor-rule-from-flow-rule.md) generates the
  rules; [FR-059](./FR-059-display-and-sink-rules-as-runtime-monitors.md) says
  what a run of them has to show.
