---
id: ROLE-001
title: "TenantAdministrator"
type: role
object: role
relationships:
  - type: grants
    target: PERM-001
---
<!-- role authoring template (spec-objects-security). Fill every section with
     substantive content. Contract (manifest body_extraction asserts):
     - Frontmatter MUST carry id, title, type: role, object: role.
     - Frontmatter grants relationships identify each permission.
     - "## Permissions" (H2, required): describe the permissions.
     - "## Properties" (H2): the typed declaration. A role is a grant set,
       so Role.json forbids `operations`. -->
# [ROLE-001] TenantAdministrator

## Permissions

- Read the tenant database for reconciliation.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| role_id | UUID | 1..1 | identity |
| name | String | 1..1 | minLength: 1, maxLength: 64 |
| granted_permission | ReadTenantDatabase | 0..1 |  |
| assignable_by_self_service | Boolean | 1..1 |  |
