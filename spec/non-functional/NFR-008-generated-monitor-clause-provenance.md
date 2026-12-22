---
id: NFR-008
title: "Runtime monitoring has no handwritten duplicate rule"
type: NFR
quality_attribute: functional_suitability
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-056"
    type: constrains
  - target: "ix://agent-ix/spec-objects-security/FR-058"
    type: constrains
  - target: "ix://agent-ix/spec-objects-security/FR-059"
    type: constrains
---
# NFR-008: Runtime monitoring has no handwritten duplicate rule

## Statement

The runtime monitoring path SHALL NOT maintain a handwritten duplicate of a
boundary rule declared in the module manifest.

## Scope

- Applies after the flow-rule-to-monitor lowering and the M1 monitor input
  contract are available.
- It does not claim that the current PLAT-1541 analysis route emits monitor
  clauses.

## Rationale

An independent handwritten copy can diverge from the rule that static analysis
evaluates, so a future runtime path must consume the declared rule.

## Measurement and Evaluation

| Metric | Target | Threshold | Method |
|--------|--------|-----------|--------|
| Handwritten runtime copies of the six declared rules | 0 | 0 | Inspection |

## Verification

Inspect the future runtime monitor package and confirm that it contains no
handwritten copy of any of the six manifest rules.
