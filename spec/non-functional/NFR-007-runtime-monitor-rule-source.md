---
id: NFR-007
title: "Runtime monitor clauses have one declared rule source"
type: NFR
quality_attribute: functional_suitability
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-056"
    type: constrains
---
# NFR-007: Runtime monitor clauses have one declared rule source

## Statement

The runtime monitoring path SHALL derive each monitor clause from the
corresponding declared flow rule and SHALL NOT maintain a second handwritten
copy of that rule for runtime use.

## Scope

- Applies to runtime monitor clauses for the six boundary rules declared by
  [FR-025](../functional/FR-025-control-safeguards-and-starter-flow-rules.md).
- This constraint applies after a flow-rule-to-monitor lowering and the M1
  audit-event input contract are available; it does not claim that the current
  PLAT-1541 analysis lowering already emits monitor clauses.

## Rationale

Separate static and runtime copies can disagree about categories, sink kinds,
agreements, safeguards, or rule scope. A single declared rule source keeps the
monitor's predicate aligned with the rule the static model evaluates.

## Measurement and Evaluation

| Metric | Target | Threshold | Method |
|--------|--------|-----------|--------|
| Handwritten runtime copies of the six declared rules | 0 | 0 | Inspection |
| Generated monitor clauses traceable to a declared rule name and revision | 100% | 100% | Inspection |

## Verification

Inspect the future lowering output and runtime monitor package. Each generated
clause must identify its source rule, and no independent handwritten runtime
rule may encode the same behavior. Until the lowering exists, verify that no
runtime-monitor capability is claimed for the current PLAT-1541 analysis path.
