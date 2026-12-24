---
id: FR-077
title: "A control names at most one owning unit"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/US-001"
    type: implements
  - target: "ix://agent-ix/spec-objects-security/FR-007"
    type: depends_on
---
# FR-077: A control names at most one owning unit

## Description

The module SHALL let a `control` name the one team or organizational unit that
owns it, with the `owned_by_unit` verb of the Governance module. The Governance
module builds on this one, so this module names its types by a role: it
declares `owning-unit`, and the types that can own a declaration carry it.

## Inputs

- The `control` entry of the module manifest.

## Outputs

- The `owning-unit` role, the `owned_by_unit` verb and `control.allowed_links.owned_by_unit`.
- `ControlFrontmatter.json`.

## Behavior

- The manifest SHALL declare the role `owning-unit` and no type of this module SHALL carry it.
- The manifest SHALL declare `owned_by_unit` as the Governance module declares it, in the category `structural`.
- The manifest SHALL list `owning-unit` alone in `control.allowed_links.owned_by_unit`.
- The manifest SHALL name no type of a module it does not depend on, so the module loads in strict mode without the Governance module.
- A `control` MAY name no owner. It SHALL NOT name two.
- Quire SHALL report an owner whose type does not carry `owning-unit` as `disallowed-edge-target`.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-077-AC-1 | A `control` with an `owned_by_unit` link to a record whose type does not carry `owning-unit` is refused. | Test |
| FR-077-AC-2 | A `control` with two `owned_by_unit` links is refused. | Test |
| FR-077-AC-3 | A `control` without an owner stays valid, and the module loads in strict mode with no unknown role, type or verb when the Governance module is not loaded. | Test |

## Dependencies

- **Upstream**: [FR-007](./FR-007-control-mitigates-safety-objects.md)
- **Downstream**: the Governance module gives `organizational_unit` and `team` the role, and checks that a control they own validates.
