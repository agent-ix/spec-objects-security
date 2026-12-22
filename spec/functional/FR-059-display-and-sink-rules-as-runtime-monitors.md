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

The module SHALL mark an FR-025 flow rule runtime-checkable only when the
flow-report's per-rule `runtime_observation` projection maps every predicate,
including each complete graph path and each exception, to values available in
admitted runtime observations. It SHALL NOT treat the static corpus snapshots
in FR-096 `facts` as events from a running system.

The proposed projection is not present in the current `FlowRuleSummary` and
the completed PLAT-1541/FR-821 route produces static `filament-outcome/1`
analysis results, not monitor clauses. Therefore none of the six current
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
  `runtime_observation` projection maps every `match` and `unless_any`
  condition, the complete `path` or each path of `any_path`, its field, and its
  predicate to admitted runtime observation values.
- A projection SHALL retain a reference to the source rule, source condition
  and path. It SHALL NOT silently omit a static predicate, substitute an
  inferred event property, or treat an absent projection as a successful
  match.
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
  | `ui_screen`, `health`, role purpose `invoicing` | No matching FR-025 rule; the module has no purpose-based display rule. | If a separate declared purpose rule is added and its projection covers role and purpose, violation. | No runtime verdict; current rules do not express purpose. |
  | Same sink and category, role purpose `treatment` | No matching FR-025 rule; the module has no purpose-based display rule. | If that purpose rule is declared and projected, non-violation. | No runtime verdict; current rules do not express purpose. |
  | `llm_prompt`, `health`, provider `prov-x` with no agreement | `health-in-llm-prompt-or-tool-call`, whose predicates read `processor_agreement` and the anonymize/pseudonymize exception. | Violation only when the projection supplies `not_covered` or `unknown` and no protective control. A provider name alone is insufficient. | No runtime verdict; current report has no runtime projection. |
  | Same sink with provider `prov-y` and covered agreement | Same rule; its match requires `not_covered` or `unknown`, and `covered` is an explicit exception. | Non-violation when the projection supplies `covered`. | No runtime verdict; current report has no runtime projection. |
  | `tool_call`, `health`, provider `prov-x` with no agreement | Same `health-in-llm-prompt-or-tool-call` rule. | Same conditional violation as the `llm_prompt` case when agreement is not covered/unknown and no protective control applies. | No runtime verdict; current report has no runtime projection. |
  | Sink kind outside the PLAT-1535 vocabulary | Static `data_sink.kind` is closed by architecture FR-015. | Static data_sink validation refuses the unknown kind; no runtime verdict follows from that invalid static record. | Runtime observation admission is unspecified. |
  | `sink_write` with an empty category list | The health/personal rules' `any_of` predicate does not match an empty category collection. | If the future observation contract admits it, no violation under those category rules. | Runtime record admission and verdict are unspecified. |
- When a rule is runtime-checkable, the generated monitor clause SHALL be
  derived from the declared flow rule and its `runtime_observation` projection.
  The clause SHALL preserve the source predicate and evaluate the projected
  runtime values; a handwritten copy is not an acceptable implementation.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-059-AC-1 | The module lists exactly the six FR-025 rule names and marks each uncheckable through PLAT-1541 until its complete per-rule projection is available. | Inspection |
| FR-059-AC-2 | The `ui_screen` health-data fixture with an unneeded purpose is identified as having no current FR-025 rule and no current runtime verdict; after a purpose-based rule and projection are declared, the matching fixture is a violation. | Inspection |
| FR-059-AC-3 | The `ui_screen` health-data fixture with the allowed purpose is identified as having no current FR-025 rule and no current runtime verdict; after a purpose-based rule and projection are declared, the matching fixture is a non-violation. | Inspection |
| FR-059-AC-4 | The `llm_prompt` health-data fixture with provider `prov-x` is a future violation only if its projected sink agreement is `not_covered` or `unknown` and no anonymizing or pseudonymizing control applies; provider identity alone does not satisfy this criterion. | Analysis |
| FR-059-AC-5 | The `llm_prompt` health-data fixture with provider `prov-y` and projected `processor_agreement: covered` is a future non-violation because the rule's match is false and the covered exception applies. | Analysis |
| FR-059-AC-6 | The `tool_call` health-data fixture with provider `prov-x` follows the same future violation conditions as the `llm_prompt` case under `health-in-llm-prompt-or-tool-call`. | Analysis |
| FR-059-AC-7 | An unknown sink kind is refused by static `data_sink` validation under architecture FR-015; this criterion makes no claim that a runtime observation record currently admits or refuses that value. | Inspection |
| FR-059-AC-8 | An empty category list does not satisfy an FR-025 `health` or `personal` `any_of` predicate; the criterion does not assert runtime record admission. | Analysis |
| FR-059-AC-9 | When a complete projection and monitor lowering exist, changing only a projected runtime value from a rule-matching value to a non-matching value changes the settled outcome from violation to non-violation; refusal or pending does not satisfy either outcome. | Test |

## Dependencies

- **Upstream:** [FR-025](./FR-025-control-safeguards-and-starter-flow-rules.md)
  defines the six rules; [FR-056](./FR-056-runtime-monitor-boundary-rule-gaps.md)
  records the missing flow-report projection; [FR-060](./FR-060-audit-event-records-sink.md)
  defines the audit-event sink binding.
- **Blocked capability:** PLAT-1541/FR-821 must define and implement a
  per-rule `runtime_observation` projection and lower the declared rule plus
  that projection to an admitted runtime monitor clause. The existing
  `FlowRuleSummary` has no such member, and its `facts` are static corpus
  snapshots. The gap is recorded on PLAT-1541 in
  [comment 8b2df526](https://linear.app/agent-ix/issue/PLAT-1541/lower-boundary-crossing-rules-to-native-qsl-analysis#comment-8b2df526).
- **Downstream:** PLAT-1562 implements the binding in FR-060; runtime monitor
  implementation tickets may proceed only after the lowering and observation
  contracts are agreed.
