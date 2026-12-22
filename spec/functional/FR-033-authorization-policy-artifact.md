---
id: FR-033
title: "Declare an authorization policy by repository-relative Cedar file references"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-003"
    type: depends_on
  - target: "ix://agent-ix/spec-objects-security/FR-004"
    type: depends_on
---

# FR-033: Declare an authorization policy by repository-relative Cedar file references

## Description

The module SHALL define an `authorization_policy` artifact that identifies a
Cedar policy and its schema by repository-relative file references, and SHALL
expose the policy's declared relationships to roles, permissions, and data
classifications.

## Inputs

- An authored `authorization_policy` declaration.
- A repository-relative path to a Cedar policy file and, when supplied, a path
  to its Cedar schema file.
- Authored links from the policy to existing role, permission, and
  `data_classification` records.

## Outputs

- An exported `authorization_policy` object type with an `AuthorizationPolicy`
  schema and authoring skeleton.
- A loaded module whose `authorization_policy` entry points to that schema and
  whose allowed links admit the declared role, permission, and
  `data_classification` targets.

## Behavior

- The `AuthorizationPolicy` schema SHALL require `policy_language` with the
  sole allowed value `cedar` and `policy_file` as a non-empty repository-relative
  path ending in `.cedar`.
- The schema SHALL admit optional `schema_file` only as a non-empty
  repository-relative path ending in `.cedarschema` or `.cedarschema.json`.
- A repository-relative path SHALL use `/` separators.
- A repository-relative path SHALL NOT begin with `/` or contain an empty
  segment or a `..` segment.
- The skeleton SHALL contain a required `## Purpose` section.
- The skeleton MAY contain a `## Properties` section.
- The skeleton SHALL refer to a policy file.
- The skeleton SHALL NOT embed Cedar policy or schema source text.
- The module SHALL admit `governs` links from `authorization_policy` to `role`,
  `permission`, and `data_classification`.
- The module SHALL reject a `governs` target outside that set.
- The module SHALL export `authorization_policy` with
  `data_schema: { schema: schemas/AuthorizationPolicy.json }`.
- Validation SHALL report the field name for a missing required value, a
  `policy_language` value other than `cedar`, or a malformed policy or schema
  path.
- Pasted Cedar policy text in Markdown SHALL NOT be extracted as an
  `authorization_policy` or as a `policy_file` value.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-033-AC-1 | A declaration with `policy_language: cedar`, a repository-relative `.cedar` path, and the required `## Purpose` section validates and extracts as an `authorization_policy`. | Test |
| FR-033-AC-2 | Omitting `policy_language`, `policy_file`, or `## Purpose`, or setting `policy_language` to any value other than `cedar`, is refused with a diagnostic naming the missing or invalid field. | Test |
| FR-033-AC-3 | Paths using an absolute prefix, an empty segment, a `..` segment, or a suffix other than `.cedar` for `policy_file` are refused; the same path rules and the `.cedarschema` or `.cedarschema.json` suffix rule apply when `schema_file` is present. | Test |
| FR-033-AC-4 | A declaration with a valid optional `schema_file` validates; omission leaves `schema_file` absent from the extracted record. | Test |
| FR-033-AC-5 | The manifest admits `governs` links to role, permission, and `data_classification` records, and refuses an unrelated target. | Test |
| FR-033-AC-6 | A declaration containing Cedar source in Markdown but no `policy_file` reference does not extract an authorization policy or policy source. | Test |
| FR-033-AC-7 | The module exports `authorization_policy` against `schemas/AuthorizationPolicy.json`, and the schema and skeleton are available from the loaded module. | Test |

## Dependencies

- **Upstream**: [FR-003](./FR-003-semantic-manifest-contract.md) defines object
  exports; [FR-004](./FR-004-role-schemas.md) defines role-distinct object
  schemas.
- **Downstream**: Engineering Assurance FR-112 consumes the referenced files
  through the bounded producer-execution contract.
