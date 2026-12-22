---
id: NFR-008
title: "Runtime monitoring has no handwritten duplicate rule"
type: NFR
quality_attribute: functional_suitability
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-056"
    type: constrains
  - target: "ix://agent-ix/spec-objects-security/FR-059"
    type: constrains
  - target: "ix://agent-ix/spec-objects-security/FR-064"
    type: constrains
---
# NFR-008: Runtime monitoring has no handwritten duplicate rule

## Statement

The runtime monitoring path SHALL NOT maintain a handwritten duplicate of a
declared flow rule.

## Scope

- Applies to the module package, its Rust crates and its tests, in FSL and in any
  other language. An evaluator of such a rule outside `fsl` is a duplicate too.
- The mapping of FR-064 names conditions and where their values come from. It is
  no copy of a rule.

## Rationale

An independent handwritten copy can diverge from the rule that static analysis
evaluates, so the runtime path has to consume the declared rule.

## Measurement and Evaluation

| Metric | Target | Threshold | Method |
|--------|--------|-----------|--------|
| Rule files about data sinks in the repository that the generator of FR-064 does not give | 0 | 0 | Test |
| Evaluators of a declared flow rule in this repository | 0 | 0 | Inspection |

## Verification

The test of FR-064-AC-1 finds every FSL file in the repository that reads the sink
observation and compares it with the output of the generator. Inspect the crates
and tests for code that decides whether such a rule holds.
