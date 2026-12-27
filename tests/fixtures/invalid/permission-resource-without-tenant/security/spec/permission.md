---
id: PERM-001
title: "ReadTenantDatabase"
type: permission
object: permission
tenant: tenant-cedar
verb: read
relationships:
  - type: acts_on
    target: ASSET-LEGACY
---
<!-- permission authoring template (spec-objects-security). Fill every section with
     substantive content. Contract (manifest body_extraction asserts):
     - Frontmatter carries the action in verb and the resource in acts_on.
       A typed permission declares its tenant.
     - "## Properties" (H2): the typed declaration. Permission.json forbids
       `operations` and `relations`. -->
# [PERM-001] ReadTenantDatabase

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| permission_id | UUID | 1..1 | identity |
| resource | String | 1..1 | minLength: 1 |
| verb | String | 1..1 | minLength: 1 |
| requires_reauthentication | Boolean | 1..1 |  |
