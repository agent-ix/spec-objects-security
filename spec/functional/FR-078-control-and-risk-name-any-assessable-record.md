---
id: FR-078
title: "A control protects, and a risk names, any record that can be assessed"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/US-001"
    type: implements
  - target: "ix://agent-ix/spec-objects-security/FR-025"
    type: depends_on
---
# FR-078: A control protects, and a risk names, any record that can be assessed

## Description

The module SHALL let a `control` protect, and a `risk` reference, a record of
another module, such as a system of an inventory or a link between two systems.
Those modules build on this one, so this module names their types by a role: it
declares `assessable`, and the types that a control or a risk can be about carry
it.

## Inputs

- The `control` and `risk` entries of the module manifest.

## Outputs

- The `assessable` role, `control.allowed_links.protects` and `risk.allowed_links.references`.

## Behavior

- The manifest SHALL declare the role `assessable` and no type of this module SHALL carry it.
- The manifest SHALL list `assessable` in `control.allowed_links.protects`, in addition to the targets of [FR-025](./FR-025-control-safeguards-and-starter-flow-rules.md).
- The manifest SHALL list `assessable` in `risk.allowed_links.references`, in addition to `asset`.
- A link to a record with the role SHALL settle no flow rule of this module. Those rules read `connection` and `data_sink` records. A module that builds on this one can ask the same of its own types ([FR-084](./FR-084-threats-name-links-between-systems.md)).
- Quire SHALL report a protected or referenced record whose type is neither listed nor carries the role as `disallowed-edge-target`.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-078-AC-1 | A `control` that protects, and a `risk` that references, a record whose type is not listed and does not carry `assessable` is refused. | Test |
| FR-078-AC-2 | The module loads in strict mode with no unknown role when no loaded type carries `assessable`. | Test |
| FR-078-AC-3 | A `control` that protects, and a `risk` that references, a record of another module whose type carries `assessable` validate. | Test |

## Dependencies

- **Upstream**: [FR-025](./FR-025-control-safeguards-and-starter-flow-rules.md)
- **Downstream**: a module gives its types the role, and checks that a control that protects them and a risk that references them validate.
