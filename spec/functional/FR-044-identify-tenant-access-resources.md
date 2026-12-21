---
id: FR-044
title: "Identify tenant access resources"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/US-001"
    type: "satisfies"
  - target: "ix://agent-ix/spec-objects-security/FR-004"
    type: "extends"
---
# FR-044: Identify tenant access resources

## Description

The security module SHALL reuse `asset` as the addressable resource for typed permissions. A permission that targets an asset through `acts_on` SHALL resolve to an asset with a declared tenant.

An asset MAY declare its tenant as a nonblank string. The permission and asset tenants remain authored inputs to consumer evaluation.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-044-AC-1 | A tenant-bearing asset retains its tenant and qualified identity through semantic extraction. Existing assets without an access permission still validate without a tenant. | Test |
| FR-044-AC-2 | A typed permission rejects a dangling `acts_on` target, a target of the wrong kind, and an asset that does not declare a tenant. | Test |

## Dependencies

- [Security declaration schemas](./FR-004-role-schemas.md).
