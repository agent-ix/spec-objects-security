---
id: FR-079
title: "A control implements, and an audit finding names, policies and controls of other modules"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/US-001"
    type: implements
  - target: "ix://agent-ix/spec-objects-security/FR-072"
    type: depends_on
  - target: "ix://agent-ix/spec-objects-security/FR-078"
    type: depends_on
---
# FR-079: A control implements, and an audit finding names, policies and controls of other modules

## Description

An organization keeps policies and controls that are not only about security.
The module SHALL let a `control` carry out such a policy, and an `audit_finding`
name such a control or any other record that can be assessed. The modules that
hold those types build on this one, so this module names them by role.

## Inputs

- The `control` and `audit_finding` entries of the module manifest.

## Outputs

- The roles `implementable-policy` and `auditable-control`.
- `control.allowed_links.implements` and `audit_finding.allowed_links.references`.

## Behavior

- The manifest SHALL declare both roles and no type of this module SHALL carry either.
- The manifest SHALL list `implementable-policy` in `control.allowed_links.implements`, in addition to `policy`.
- The manifest SHALL list `assessable` and `auditable-control` in `audit_finding.allowed_links.references`, in addition to `control`, `vulnerability` and `asset`.
- A policy or a control SHALL carry its own role and not `assessable`, so that a control cannot protect, and a risk cannot be about, a policy or a control.
- Quire SHALL report a target whose type is neither listed nor carries a listed role as `disallowed-edge-target`.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-079-AC-1 | A `control` that implements, and an `audit_finding` that references, a record whose type is not listed and carries no listed role is refused. | Test |
| FR-079-AC-2 | The module loads in strict mode with no unknown role when no loaded type carries either role. | Test |
| FR-079-AC-3 | A `control` that implements a record whose type carries `implementable-policy`, and an `audit_finding` that references records whose types carry `auditable-control` and `assessable`, validate; a `control` that protects a policy or control of another module is refused. | Test |

## Dependencies

- **Upstream**: [FR-072](./FR-072-audit-finding-record.md), [FR-078](./FR-078-control-and-risk-name-any-assessable-record.md)
- **Downstream**: a module gives its policy and control types the roles, and checks that a control and a finding that name them validate.
