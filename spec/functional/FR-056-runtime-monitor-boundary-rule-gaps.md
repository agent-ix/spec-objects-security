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
and returns `filament-outcome/1` analysis results. It does not produce the
`native-monitor/1` source or request required by FR-644. Until an owned lowering
contract connects those interfaces, the module SHALL classify all six rules as
not monitored at runtime by PLAT-1541.

This requirement records the capability gap and its rule-level reasons. It
does not add a record type, schema, `audit_event` binding, event wire format,
monitor clause, or runtime verdict behavior. The monitor input and audit-event
binding remain blocked by PLAT-1444. A future author of the monitor input
contract SHALL use the M1 binding only after PLAT-1444 resolves its interface.

## Inputs

- The six `traceability.flow_rules` declarations in the module manifest,
  specified by [FR-025](./FR-025-control-safeguards-and-starter-flow-rules.md).
- The static flow-analysis input and output contracts in FR-096 and FR-821.
- The runtime monitor request and event contracts in FSL FR-644.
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
  | `health-across-untrusted-boundary` | connection carries `health`; connection crosses a `trust_boundary` whose `trust_level` is `untrusted` or `unknown`; no protecting control states `encrypt-in-transit` | The ticket's proposed sink-write observation has no connection, crossing boundary, trust-level, or protecting-control evidence. FR-821 returns static analysis outcomes and does not lower this rule to a runtime monitor. |
  | `personal-across-untrusted-boundary` | Same connection and control predicates as the health rule, with `personal` | Same missing connection, boundary, trust-level, and control evidence; FR-821 does not emit a monitor clause. |
  | `regulated-data-to-uncovered-processor` | A sink receives `health` or `personal`; its `processor_agreement` is `not_covered` or `unknown`; no anonymizing control protects it | The proposed observation does not bind the agreement or anonymizing-control facts; FR-821 does not emit a monitor clause. |
  | `health-in-llm-prompt-or-tool-call` | Sink kind is `llm_prompt` or `tool_call`; it receives `health`; its agreement is `not_covered` or `unknown`; no anonymizing or pseudonymizing control protects it | The proposed observation omits the agreement and protecting-control facts; FR-821 does not emit a monitor clause. |
  | `health-in-log` | Sink kind is `log`; it receives `health`; no pseudonymizing control protects it | The proposed observation omits protecting-control facts; FR-821 does not emit a monitor clause. |
  | `health-display-unvalidated` | Sink kind is `ui_screen`; it receives `health`; no `validate-before-display` control protects it | The proposed observation omits protecting-control facts; FR-821 does not emit a monitor clause. |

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
| FR-056-AC-1 | The classification names exactly the six FR-025 starter rules and matches each rule's authored predicates and rule name in the manifest. | Inspection |
| FR-056-AC-2 | The classification identifies FR-821's input as `quire.flow-report/v1`, its route as source-driven `native-analyze/1`, and its output as `filament-outcome/1`; it does not describe this route as FR-644 monitor-clause generation. | Inspection |
| FR-056-AC-3 | For each of the six rules, the classification names every missing observation fact required by its authored predicates and marks the current PLAT-1541 route not monitorable. | Analysis |
| FR-056-AC-4 | The proposed purpose-based display fixture is identified as outside the six FR-025 rules; the rule set is not represented as containing a per-role purpose rule. | Inspection |
| FR-056-AC-5 | No `SinkObservation` type, generated schema, or audit-event binding is added while PLAT-1444 is unresolved, and the M1 dependency is linked as a blocker. | Inspection |
| FR-056-AC-6 | No generated runtime verdict or accepted monitor fixture is claimed without a specified FR-644-compatible producer and an observation encoding that carries every predicate required by the selected rule. | Inspection |

## Dependencies

- **Upstream:** [FR-025](./FR-025-control-safeguards-and-starter-flow-rules.md)
  defines the six rules; FSL [FR-821](ix://agent-ix/filament-spec-language/FR-821)
  defines the current native flow-analysis route; FSL FR-644 defines runtime
  monitor input/output; PLAT-1444 owns the unresolved M1 audit-event binding.
- **Blocked capability:** PLAT-1541/FR-821 needs an explicit flow-report-to-
  monitor lowering contract before any rule can be marked runtime-monitorable.
- **Downstream:** PLAT-1562 may define the sink binding after PLAT-1444 and this
  requirement's monitor-input gap are resolved.
