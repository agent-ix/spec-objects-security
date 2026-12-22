---
id: NFR-008
title: "Generated monitor clauses retain their declared rule identity"
type: NFR
quality_attribute: functional_suitability
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-056"
    type: constrains
---
# NFR-008: Generated monitor clauses retain their declared rule identity

## Statement

Every runtime monitor clause generated from a declared boundary rule SHALL
retain the source rule's stable name in its generated identity or evidence.

## Scope

- Applies after the flow-rule-to-monitor lowering and the M1 monitor input
  contract are available.
- It does not claim that the current PLAT-1541 analysis route emits monitor
  clauses.

## Rationale

Stable rule identity lets a reviewer connect a runtime verdict to the authored
rule without relying on a parallel handwritten mapping.

## Measurement and Evaluation

| Metric | Target | Threshold | Method |
|--------|--------|-----------|--------|
| Generated monitor clauses retaining their source rule name | 100% | 100% | Inspection |

## Verification

Inspect each generated clause and its verdict evidence. The stable rule name
must match the source declaration exactly.
