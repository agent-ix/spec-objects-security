---
id: NFR-006
title: "The access monitor rule has QSL as its sole source"
type: NFR
quality_attribute: maintainability
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-055"
    type: "constrains"
---
# NFR-006: The access monitor rule has QSL as its sole source

## Statement

The access-logging monitor SHALL have one normative rule source in QSL data;
the offline FSL monitor SHALL evaluate that source without a separately
maintained evaluator or duplicated rule implementation.

## Scope

- Applies to: the access-monitor rule and its offline execution path.
- Out of scope: the FSL engine implementation and the record shape owned by
  [FR-054](../functional/FR-054-audit-event-records-access.md).

## Rationale

A second evaluator could disagree with the rule that is reviewed and executed
by FSL. A single QSL source keeps the authored temporal semantics inspectable
and makes the offline monitor result attributable to that rule.

## Measurement and Evaluation

| Metric | Target | Threshold | Method |
|--------|--------|-----------|--------|
| Normative access-monitor rule sources outside QSL | 0 | 0 | Inspection |
| Independent evaluator implementations for the access-monitor rule | 0 | 0 | Inspection |

## Verification

Inspect the rule artifacts and implementation path to confirm QSL is the only
normative rule source and FSL's offline monitor evaluates it.

## Dependencies

- **Upstream**: [FR-055](../functional/FR-055-offline-access-logging-monitor.md)
