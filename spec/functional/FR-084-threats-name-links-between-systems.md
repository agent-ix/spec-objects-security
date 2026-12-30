---
id: FR-084
title: "A threat and a threat model name links between systems of another module"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/US-001"
    type: implements
  - target: "ix://agent-ix/spec-objects-security/FR-027"
    type: depends_on
  - target: "ix://agent-ix/spec-objects-security/FR-078"
    type: depends_on
---
# FR-084: A threat and a threat model name links between systems of another module

## Description

A link between two systems can carry the same data across the same trust boundary
as a `connection` does, and be a record of a module that builds on this one. The
module SHALL let a `threat_model` scope such a record and a `threat` threaten it,
so that the other module can ask of its own types what this module asks of a
`connection`, under the same checks.

## Inputs

- The `threat` and `threat_model` entries of the module manifest, and the role
  `assessable` of [FR-078](./FR-078-control-and-risk-name-any-assessable-record.md).

## Outputs

- `threat.allowed_links.threatens` and `threat_model.allowed_links.scopes`.

## Behavior

- The manifest SHALL list `assessable` in `threat.allowed_links.threatens` and in `threat_model.allowed_links.scopes`, in addition to the targets of [FR-027](./FR-027-threat-treatment-and-completeness-rules.md) and [FR-026](./FR-026-threat-model-object.md).
- The flow rules of this module SHALL keep `connection` and `data_sink` as their subjects. Quire drops a flow rule whose subject no loaded module declares, so a rule about a type of another module belongs to that module.
- A flow rule of another module MAY report under `health-across-untrusted-boundary`, `personal-across-untrusted-boundary`, `crossing-without-threat` or `classification-categories-not-stated`, and MAY offer the remediations of this module. One severity then covers the check for every type.
- Quire SHALL report a threatened or scoped record whose type is neither listed nor carries the role as `disallowed-edge-target`.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-084-AC-1 | A `threat` that threatens, and a `threat_model` that scopes, a record of another module whose type carries `assessable` validate. | Test |
| FR-084-AC-2 | A `threat` that threatens, and a `threat_model` that scopes, a record whose type is not listed and does not carry `assessable` is refused. | Test |
| FR-084-AC-3 | A flow rule of another module about its own type loads beside this module under `personal-across-untrusted-boundary`, reports a record that carries personal data across an untrusted boundary, and is silent when an `encrypt-in-transit` control protects the record. | Test |
| FR-084-AC-4 | The module loads in strict mode with no dropped flow rule and no unknown role when no loaded type carries `assessable`. | Test |

## Dependencies

- **Upstream**: [FR-025](./FR-025-control-safeguards-and-starter-flow-rules.md), [FR-026](./FR-026-threat-model-object.md), [FR-027](./FR-027-threat-treatment-and-completeness-rules.md), [FR-078](./FR-078-control-and-risk-name-any-assessable-record.md)
- **Downstream**: a module that holds links between systems declares the rules for its types.
