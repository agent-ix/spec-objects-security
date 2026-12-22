---
id: FR-059
title: "Classify display and sink rules for runtime monitoring"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-025"
    type: depends_on
  - target: "ix://agent-ix/spec-objects-security/FR-056"
    type: depends_on
  - target: "ix://agent-ix/spec-objects-security/FR-060"
    type: depends_on
  - target: "ix://agent-ix/filament-spec-language/FR-821"
    type: depends_on
  - target: "ix://agent-ix/quire-rs/FR-096"
    type: depends_on
---
# FR-059: Classify display and sink rules for runtime monitoring

## Description

The module SHALL mark an FR-025 flow rule runtime-checkable only when a
complete per-rule projection maps every predicate, including each complete
graph path and exception, to admitted runtime observations, AND the lowered
monitor clause is admitted and semantically equivalent to that source rule.
The proposed projection name `runtime_observation` is not a current FR-096
member. It SHALL NOT treat static corpus snapshots in FR-096 `facts` as events
from a running system.

The proposed projection is not present in the current `FlowRuleSummary` and
the completed PLAT-1541/FR-821 route produces static `filament-outcome/1`
analysis results, not monitor clauses. FR-821 consumes strict
`quire.flow-report/v1`; the projection SHALL NOT be added to that v1 shape and
requires a new versioned contract with coordinated producer and consumer
compatibility. Therefore none of the six current
FR-025 rules is runtime-checkable through that route. When a rule has no
complete projection, the module SHALL mark it unsupported for runtime
monitoring.

The M1 access monitor contract in [FR-055](./FR-055-offline-access-logging-monitor.md)
uses an `AccessObservation` record. This requirement does not add a
`SinkObservation` type or decide whether the M1 record is extended or a
different existing record is reused. That decision requires the projection
contract and TypeSpec module plan before implementation.

## Inputs

- The six flow rules from [FR-025](./FR-025-control-safeguards-and-starter-flow-rules.md).
- The sink-property binding from [FR-060](./FR-060-audit-event-records-sink.md).
- The per-rule projection proposal in [FR-056](./FR-056-runtime-monitor-boundary-rule-gaps.md).
- The current flow-report contract in quire-rs
  [FR-096](ix://agent-ix/quire-rs/FR-096), the current flow-analysis contract
  in FSL [FR-821](ix://agent-ix/filament-spec-language/FR-821), and the
  separate FSL FR-644 runtime monitor contract.

## Outputs

- A per-rule runtime-checkability classification and its missing projection
  inputs.
- A future monitor-lowering acceptance oracle. No current runtime verdict or
  admitted M2 observation record is claimed.

## Behavior

- The module SHALL classify a rule as runtime-checkable only when its
  proposed projection maps every `match` and `unless_any` condition, the
  complete `path` or each path of `any_path`, its field, and its predicate to
  admitted runtime observation values AND an admitted lowered clause is
  semantically equivalent to that source rule, including paths, exceptions
  and closed-scope behavior.
- A projection SHALL retain a reference to the source rule, source condition
  and path. It SHALL NOT silently omit a static predicate, substitute an
  inferred event property, or treat an absent projection as a successful
  match.
- No projection for a rule means that rule is unsupported for runtime
  monitoring. If a declared projection names an observation field that is
  absent, missing, or unavailable/undecodable for a trace item, that item
  cannot supply a predicate value and the run SHALL be non-conclusive
  (`pending` or `incomplete`, or refusal if the observation is rejected); a
  consumer SHALL NOT treat that result as a settled non-violation. This does
  not apply to an admitted domain value such as
  `processor_agreement: unknown`, which is an explicit FR-025 predicate value.
  A present projected value that fails a
  predicate is distinct and may contribute to a settled non-violation in a
  complete closed scope.
- Until the projection contract and lowering exist, all six FR-025 rules SHALL
  remain uncheckable through PLAT-1541:

  | Rule | Runtime status and predicate detail |
  |------|------------------------------------|
  | `health-across-untrusted-boundary` | Not checkable. Needs event-backed `carries`/`regulated_categories`, `crosses`/`trust_level`, and `protects`/`safeguards` facts. |
  | `personal-across-untrusted-boundary` | Not checkable. Needs the same paths and fields as the health-boundary rule, with `personal` as the category. |
  | `regulated-data-to-uncovered-processor` | Not checkable. Needs the two alternative data paths (`delivers_to` then `carries`, or direct `carries`), `processor_agreement`, and the anonymizing-control exception. |
  | `health-in-llm-prompt-or-tool-call` | Not checkable. Needs sink `kind`, both alternative data paths, `processor_agreement`, and the anonymizing or pseudonymizing-control exceptions. |
  | `health-in-log` | Not checkable. Needs sink `kind`, both alternative data paths, and the pseudonymizing-control exception. |
  | `health-display-unvalidated` | Not checkable. Needs sink `kind`, both alternative data paths, and the `validate-before-display` exception. |

- The ticket's purpose-based display example is not one of the six FR-025
  rules. The current declared display rule is `health-display-unvalidated`,
  which tests the sink kind and a protecting control; it does not test a
  role's purpose. The module SHALL NOT claim a purpose-based display verdict
  until a declared rule expresses that predicate and has a complete projection.
- The LLM and tool-call rule reads `data_sink.processor_agreement`; a runtime
  `provider` value alone SHALL NOT be treated as proof of agreement status.
  The future projection must map the declared agreement predicate or leave the
  rule uncheckable.
- The `data_sink` kind vocabulary is closed by architecture FR-015. Static
  model validation refuses an unknown kind; this requirement makes no claim
  about runtime event admission for an unknown kind until an observation
  record contract exists.
- An empty category list does not satisfy the `health` or `personal`
  `any_of` predicates in FR-025. If an admitted future observation represents
  that fact, the corresponding rule does not deny on category membership;
  whether such an observation is admitted is owned by the future observation
  contract.
- The seven PLAT-1560 draft fixtures have these conditional outcomes:

  | Draft case | Declared rule/source | Expected result after the named rule and projection exist | Current result |
  |------------|----------------------|-----------------------------------------------------------|----------------|
  | `ui_screen`, `health`, role `billing`, purpose `invoicing` | No matching FR-025 rule; the module has no purpose-based display rule. | After a purpose rule is declared, fully projected, and lowered with semantic parity: the test names that declaration's rule ID and asserts that exact source ID; for this admitted closed-scope input, settled violation. | No runtime verdict; current rules do not express purpose. |
  | Same sink and category, role `billing`, purpose `treatment` | No matching FR-025 rule; the module has no purpose-based display rule. | The same declared purpose-rule ID is asserted; for this admitted closed-scope input, settled non-violation. | No runtime verdict; current rules do not express purpose. |
  | `llm_prompt`, `health`, provider `prov-x` with no agreement | `health-in-llm-prompt-or-tool-call`, whose predicates read `processor_agreement` and the anonymize/pseudonymize exception. | With admitted closed scope, projected agreement `not_covered` or `unknown`, and no protective control: settled violation. Provider name alone is insufficient. | No runtime verdict; current report has no runtime projection. |
  | Same sink with provider `prov-y` and covered agreement | Same rule; its match requires `not_covered` or `unknown`, and `covered` is an explicit exception. | With admitted closed scope and projected agreement `covered`: settled non-violation. | No runtime verdict; current report has no runtime projection. |
  | `tool_call`, `health`, provider `prov-x` with no agreement | Same `health-in-llm-prompt-or-tool-call` rule. | With admitted closed scope, projected agreement `not_covered` or `unknown`, and no protective control: settled violation. | No runtime verdict; current report has no runtime projection. |
  | Sink kind outside the PLAT-1535 vocabulary | Static `data_sink.kind` is closed by architecture FR-015. | A future runtime observation with an unknown kind SHALL be refused and produce no verdict; it cannot be treated as a non-violation. | Runtime observation admission and refusal behavior are not implemented. |
  | `sink_write` with an empty category list | The health/personal rules' `any_of` predicate does not match an empty category collection. | If admitted in a complete closed scope, settled non-violation under those category rules. | Runtime record admission and verdict are not implemented. |
- When a rule is runtime-checkable, the generated monitor clause SHALL be
  derived from the declared flow rule and its `runtime_observation` projection.
  The clause SHALL preserve the source predicate and evaluate the projected
  runtime values; a handwritten copy is not an acceptable implementation.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-059-AC-1 | The module lists exactly the six FR-025 rule names and marks each uncheckable through PLAT-1541 until its complete per-rule projection and an admitted semantically equivalent lowered clause are available. | Inspection |
| FR-059-AC-2 | Future test: with an admitted closed-scope `ui_screen`/`health`/`billing`/`invoicing` input and a separately declared, fully projected purpose rule lowered with semantic parity, the monitor reports settled violation and the emitted clause identifies the exact purpose-rule ID declared by that fixture. Current FR-025 has no such rule and no current verdict. | Test |
| FR-059-AC-3 | Future test: with an admitted closed-scope `ui_screen`/`health`/`billing`/`treatment` input under the same declared, fully projected purpose rule and lowering, the monitor reports settled non-violation and identifies that exact purpose-rule ID. Current FR-025 has no such rule and no current verdict. | Test |
| FR-059-AC-4 | Future test for `health-in-llm-prompt-or-tool-call`: an admitted closed-scope `llm_prompt`/`health` input projected to `processor_agreement: not_covered` (or `unknown`) with no protective control yields settled violation; provider identity alone is not evidence. | Test |
| FR-059-AC-5 | Future test for `health-in-llm-prompt-or-tool-call`: an admitted closed-scope `llm_prompt`/`health` input projected to `processor_agreement: covered` yields settled non-violation. | Test |
| FR-059-AC-6 | Future test for `health-in-llm-prompt-or-tool-call`: an admitted closed-scope `tool_call`/`health` input projected to `processor_agreement: not_covered` (or `unknown`) with no protective control yields settled violation. | Test |
| FR-059-AC-7 | Architecture FR-015 refuses an unknown static `data_sink.kind`; a future runtime observation with an unknown kind is refused and yields no runtime verdict, never a settled non-violation. | Test |
| FR-059-AC-8 | A future runtime test admits an empty category list in a complete closed scope and obtains settled non-violation for category-membership rules; this list does not match their `health`/`personal` `any_of` predicates. | Test |
| FR-059-AC-9 | When a complete projection and semantically equivalent monitor lowering exist, changing only a present projected runtime value from matching to non-matching changes settled violation to settled non-violation in a complete closed scope. Refusal, pending, incomplete, absent projection, or absent/missing/unavailable projected fields satisfy neither result; the admitted predicate value `processor_agreement: unknown` remains a domain value. | Test |
| FR-059-AC-10 | Future test for `health-in-llm-prompt-or-tool-call`: in otherwise identical admitted closed-scope `llm_prompt`/`health` input without a protective control, omitting the projected `processor_agreement` field yields refusal or a non-conclusive (`pending`/`incomplete`) result, while explicitly projecting `processor_agreement: unknown` yields settled violation. The missing-fact result is not a non-violation. | Test |

## Dependencies

- **Upstream:** [FR-025](./FR-025-control-safeguards-and-starter-flow-rules.md)
  defines the six rules; [FR-056](./FR-056-runtime-monitor-boundary-rule-gaps.md)
  records the missing flow-report projection; [FR-060](./FR-060-audit-event-records-sink.md)
  defines the audit-event sink binding.
- **Blocked capability:** PLAT-1541/FR-821 must define and implement a
  versioned per-rule projection (proposed member name
  `runtime_observation`; current `FlowRuleSummary` has no such member), and
  lower the declared rule plus that projection to an admitted, semantically
  equivalent runtime monitor clause. FR-821 consumes strict
  `quire.flow-report/v1`, so the projection must use a new versioned report
  contract and the report producer and FR-821 consumer must coordinate
  compatibility before introducing that member.
  Current `facts` are static corpus snapshots. The gap and ownership handoff
  are recorded on PLAT-1541 in
  [comment 8b2df526](https://linear.app/agent-ix/issue/PLAT-1541/lower-boundary-crossing-rules-to-native-qsl-analysis#comment-8b2df526).
- **Downstream:** PLAT-1562 implements the binding in FR-060; runtime monitor
  implementation tickets may proceed only after the lowering and observation
  contracts are agreed.
