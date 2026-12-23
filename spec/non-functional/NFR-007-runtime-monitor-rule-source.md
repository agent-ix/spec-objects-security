---
id: NFR-007
title: "Runtime monitor clauses have one declared rule source"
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
# NFR-007: Runtime monitor clauses have one declared rule source

## Statement

The runtime monitoring path SHALL derive each monitor clause from the
corresponding declared flow rule.

## Scope

- Applies to every runtime monitor clause for a declared flow rule: the rules
  about data sinks of
  [FR-025](../functional/FR-025-control-safeguards-and-starter-flow-rules.md), and
  a rule that a project or a fixture module declares.
- Out of scope: the access-logging rule of
  [FR-055](../functional/FR-055-offline-access-logging-monitor.md), which is no
  flow rule. [NFR-009](./NFR-009-access-monitor-rule-source.md) covers it.

## Rationale

Separate static and runtime copies can disagree about categories, sink kinds,
agreements, safeguards, or rule scope. A single declared rule source keeps the
monitor's predicate aligned with the rule the static model evaluates.

## Measurement and Evaluation

| Metric | Target | Threshold | Method |
|--------|--------|-----------|--------|
| Clauses for a declared flow rule that equal what the generator of FR-064 gives for that rule | 100% | 100% | Test |

## Verification

The test of FR-064-AC-1 generates each rule file in the repository again from its
declared rule and compares the bytes. FR-056-AC-6 changes a declared rule and
shows that the verdict changes with it.
