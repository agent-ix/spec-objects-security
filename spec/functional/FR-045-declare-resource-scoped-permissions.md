---
id: FR-045
title: "Declare resource-scoped permissions"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/US-001"
    type: "satisfies"
  - target: "ix://agent-ix/spec-objects-security/FR-044"
    type: "requires"
---
# FR-045: Declare resource-scoped permissions

## Description

A typed `permission` SHALL name one `acts_on` asset relationship, a tenant and one `verb`. Each verb identifies one action. `read`, `configure` and `operate` are independent permission declarations even when they use the same asset. The module SHALL refuse a declaration that combines both resource forms.

A permission MAY continue to use the existing `resource` locator instead of the typed relationship.
A permission SHALL state its resource in one of these two forms.

## Behavior

A `role` MAY enumerate permissions through `grants` relationships.

A role SHALL carry no operations. The module SHALL expose role-to-permission and permission-to-asset path families. Subjects and grant administration are declared in the governance module. Authorization is evaluated by a consumer.

## Path policy scope

Use `security-access-declarations` version `1` for a Security access query when its policy covers every path family exposed by the loaded modules. The policy admits `agent-ix/spec-objects-security:grants_permission` and `agent-ix/spec-objects-security:acts_on` in both directions at declared confidence. It explicitly excludes the listed lineage families.

When the loaded Governance module exposes access families, select Governance's `regulated-assurance` policy version `1` for the same Security steps. It covers the composed Governance, Security and lineage family set. Quire requires the selected policy to provide a disposition for every exposed family.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-045-AC-1 | A role preserves its permission relationships, and three typed permission records retain independent `read`, `configure` and `operate` verbs and their common asset. | Test |
| FR-045-AC-2 | Quire rejects a typed permission without a tenant, without a verb, with an `acts_on` relationship that has no target, with multiple resource targets, or with both legacy and typed resource forms. | Test |
| FR-045-AC-3 | The path families identify the authored role-to-permission and permission-to-asset edges and permit both directions under the security path policy. | Test |
| FR-045-AC-4 | A permission with neither a `resource` locator nor an `acts_on` relationship fails validation. | Test |

## Dependencies

- [Tenant access resources](./FR-044-identify-tenant-access-resources.md) and [Quire path queries](ix://agent-ix/quire-rs/FR-103).
