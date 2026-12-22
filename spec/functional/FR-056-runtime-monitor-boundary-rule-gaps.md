---
id: FR-056
title: "Classify boundary rules before runtime monitor lowering"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-025"
    type: depends_on
  - target: "ix://agent-ix/filament-spec-language/FR-821"
    type: depends_on
---
# FR-056: Classify boundary rules before runtime monitor lowering

## Description

The module SHALL identify which of the six boundary rules declared by
[FR-025](./FR-025-control-safeguards-and-starter-flow-rules.md) can be lowered
to runtime monitor clauses by the current PLAT-1541 interface. The current
PLAT-1541 interface is [FR-821](ix://agent-ix/filament-spec-language/FR-821):
it analyzes `quire.flow-report/v1` rules and facts through `native-analyze/1`
and returns `filament-outcome/1` analysis results. It does not define or
produce a runtime monitor clause or request. FR-644's `native-monitor/1` is a
separate interface, not a flow-rule lowering route. Until an owner defines and
implements a flow-rule-to-monitor contract, the module SHALL classify all six
rules as not monitored at runtime by PLAT-1541.

This requirement records the capability gap and its rule-level reasons. It
does not add a record type, schema, `audit_event` binding, event wire format,
monitor clause, or runtime verdict behavior. The monitor input and audit-event
binding remain blocked by PLAT-1444. A future author of the monitor input
contract SHALL use the M1 binding only after PLAT-1444 resolves its interface.

## Inputs

- The six `traceability.flow_rules` declarations in the module manifest,
  specified by [FR-025](./FR-025-control-safeguards-and-starter-flow-rules.md).
- The static flow-analysis input and output contracts in FR-096 and FR-821.
- The current runtime monitor request and event contracts in FSL FR-644, as
  evidence of a separate interface rather than a PLAT-1541 output.
- The M1 audit-event binding and monitor evidence contract after PLAT-1444.

## Outputs

- A rule-by-rule capability classification stating the current lowering route,
  required predicates, missing runtime inputs, and the owning prerequisite for
  each gap.
- A recorded dependency on a flow-rule-to-monitor lowering contract and on the
  M1 audit-event binding contract.

## Behavior

- The module SHALL classify each FR-025 starter rule using its exact manifest
  name and predicate set:

  | Rule | Static predicates | Current runtime-monitor gap |
  |------|------------------|------------------------------|
  | `health-across-untrusted-boundary` | The subject connection has an outgoing `carries` edge to a `data_classification` whose `regulated_categories` includes `health`, and an outgoing `crosses` edge to a `trust_boundary` whose `trust_level` is `untrusted` or `unknown`. An incoming `protects` edge from a control whose `safeguards` includes `encrypt-in-transit` is an exception. | The proposed sink-write observation has no connection, crossing-boundary, trust-level, or protecting-control facts. FR-821 returns static analysis outcomes and does not lower the rule to a runtime monitor. |
  | `personal-across-untrusted-boundary` | Same `carries`, `crosses`, trust-level and exception paths as the health rule, with `regulated_categories` including `personal`. | Same missing connection, boundary, trust-level, and control facts; FR-821 does not emit a monitor clause. |
  | `regulated-data-to-uncovered-processor` | The subject `data_sink` reaches a classification with `regulated_categories` including `health` or `personal` by either incoming `delivers_to` to a `connection` followed by outgoing `carries` to `data_classification`, or direct outgoing `carries` to `data_classification`. Its own `processor_agreement` is `not_covered` or `unknown`. An incoming `protects` edge from a control with `anonymize` is an exception; `processor_agreement: covered` is also an exception, though it cannot satisfy the match. | The proposed observation does not bind the `delivers_to`/`carries` paths, agreement value, or anonymizing-control fact. FR-821 does not emit a monitor clause. |
  | `health-in-llm-prompt-or-tool-call` | The sink's own `kind` is `llm_prompt` or `tool_call`; by either the two-edge `delivers_to`/`carries` path or direct `carries` path it reaches a classification whose categories include `health`; its own agreement is `not_covered` or `unknown`. An incoming protecting control with `anonymize` or `pseudonymize` is an exception; `processor_agreement: covered` is also an exception and cannot satisfy the match. | The proposed observation does not bind the data paths, agreement value, or protecting-control facts. FR-821 does not emit a monitor clause. |
  | `health-in-log` | The sink's own `kind` is `log`; by either the two-edge `delivers_to`/`carries` path or direct `carries` path it reaches a classification whose categories include `health`. An incoming protecting control with `pseudonymize` is an exception. | The proposed observation does not bind the data paths or protecting-control fact. FR-821 does not emit a monitor clause. |
  | `health-display-unvalidated` | The sink's own `kind` is `ui_screen`; by either the two-edge `delivers_to`/`carries` path or direct `carries` path it reaches a classification whose categories include `health`. An incoming protecting control with `validate-before-display` is an exception. | The proposed observation does not bind the data paths or protecting-control fact. FR-821 does not emit a monitor clause. |

- The module SHALL NOT claim that FR-821 emits monitor clauses merely because
  it generates native temporal analysis claims. FR-821's output is an
  `analyze` result; FR-644's `native-monitor/1` route is a separate interface.
- The module SHALL distinguish the proposed purpose-based display example from
  the six FR-025 rules. FR-025 declares `health-display-unvalidated`, not a
  rule that evaluates a role's purpose; FR-025 records the missing
  role-to-purpose-to-category mapping as a gap.
- Until the PLAT-1541 lowering gap is resolved, the rule capability
  classification SHALL mark all six rules as not monitorable through that
  lowering. A future lowering may change a rule's status only when its
  generated monitor clause preserves that rule's full predicate set and its
  runtime input supplies each referenced fact.
- The module SHALL NOT define or publish `SinkObservation`, `records_sink`, or
  a new audit-event schema while PLAT-1444's M1 binding is unresolved. No
  runtime fixture may be stated as accepted or as producing a monitor verdict
  until both the M1 binding and an admitted monitor request are specified.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-056-AC-1 | The classification names exactly the six FR-025 starter rules and records each authored graph path, field predicate, `any_of` value, and `unless_any` exception from the manifest. | Inspection |
| FR-056-AC-2 | The classification identifies FR-821's input as `quire.flow-report/v1`, its route as source-driven `native-analyze/1`, and its output as `filament-outcome/1`; it states FR-821 has no monitor-clause output contract and FR-644 is a separate interface. | Inspection |
| FR-056-AC-3 | For each of the six rules, the classification names every missing observation fact required by its authored predicates and marks the current PLAT-1541 route not monitorable. | Analysis |
| FR-056-AC-4 | The proposed purpose-based display fixture is identified as outside the six FR-025 rules; the rule set is not represented as containing a per-role purpose rule. | Inspection |
| FR-056-AC-5 | No `SinkObservation` type, generated schema, or audit-event binding is added while PLAT-1444 is unresolved, and the M1 dependency is linked as a blocker. | Inspection |
| FR-056-AC-6 | When the producer and observation contract are selected, each rule's matching closed-scope input yields a settled violation from the generated clause. With the same facts and observations, changing only its manifest predicate to a non-matching value yields a settled non-violation: `health-across-untrusted-boundary` changes categories `[health]` to `[personal]` with a health-only classification; `personal-across-untrusted-boundary` changes `[personal]` to `[health]` with a personal-only classification; `regulated-data-to-uncovered-processor` changes `[health, personal]` to `[financial]` with a health-only classification; `health-in-llm-prompt-or-tool-call` changes kinds `[llm_prompt, tool_call]` to `[ui_screen]` with an `llm_prompt` sink; `health-in-log` and `health-display-unvalidated` change categories `[health]` to `[personal]` with a health-only classification. Refusal or pending does not satisfy either outcome. | Test |
| FR-056-AC-7 | With the same rule and input from FR-056-AC-6, restoring the original manifest predicate yields a settled violation again. The test exercises the declared rule through the implemented lowering rather than a handwritten rule copy. | Test |

## Dependencies

- **Upstream:** [FR-025](./FR-025-control-safeguards-and-starter-flow-rules.md)
  defines the six rules; FSL [FR-821](ix://agent-ix/filament-spec-language/FR-821)
  defines the current native flow-analysis route; FSL FR-644 defines runtime
  monitor input/output; PLAT-1444 owns the unresolved M1 audit-event binding.
- **Blocked capability:** PLAT-1541/FR-821 owns the current flow-analysis
  lowering. The monitor-output gap is recorded on PLAT-1541 in comment
  [8b2df526](https://linear.app/agent-ix/issue/PLAT-1541/lower-boundary-crossing-rules-to-native-qsl-analysis#comment-8b2df526).
  PLAT-1560 remains blocked on this capability until its owning lane links a
  follow-up contract or implementation that lowers a declared flow rule to an
  admitted runtime monitor. No successor ticket is inferred or fabricated.
  The positive and mutation checks in FR-056-AC-6 and AC-7 remain unimplemented
  until M1 selects a producer and observation encoding that carries every
  predicate for the selected rule.
- **Downstream:** PLAT-1562 may define the sink binding after PLAT-1444 and this
  requirement's monitor-input gap are resolved.
