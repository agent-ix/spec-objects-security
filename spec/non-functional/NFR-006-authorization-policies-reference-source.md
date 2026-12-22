---
id: NFR-006
title: "Authorization policy declarations reference source without copying it"
type: NFR
quality_attribute: security
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-054"
    type: constrains
---

# NFR-006: Authorization policy declarations reference source without copying it

## Statement

The module SHALL retain only authored metadata and repository-relative paths
for Cedar policies and schemas; it SHALL NOT copy, extract, generate, or emit
the contents of a referenced `.cedar`, `.cedarschema`, or
`.cedarschema.json` file.

## Scope

- Applies to: the `AuthorizationPolicy` schema, skeleton, module manifest,
  extraction behavior, and packaged module contents.
- Out of scope: the source repository's separately maintained Cedar policy and
  schema files.

## Rationale

Keeping source in its owning repository preserves its authorship and avoids a
second, potentially stale copy in the module.

## Measurement and Evaluation

| Metric | Target | Threshold | Method |
|--------|--------|-----------|--------|
| Non-test packaged Cedar policy or schema source files | 0 | 0 | Inspection |
| Policy or schema source text copied into an extracted authorization policy record | 0 | 0 | Test |

## Verification

Inspection of the packaged module and tests over extracted synthetic policy
declarations verify that source content remains in its referenced repository
files.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| NFR-006-AC-1 | A packaged module inspection finds no `.cedar`, `.cedarschema`, or `.cedarschema.json` source files outside test fixtures. | Inspection |
| NFR-006-AC-2 | Extracting a valid declaration with both referenced files and distinct Cedar source text pasted into its `## Purpose` section produces only authored metadata, links, and paths; neither the pasted text nor either referenced file's bytes appears in the extracted record. | Test |

## Dependencies

- **Upstream**: [FR-054](../functional/FR-054-authorization-policy-artifact.md)
