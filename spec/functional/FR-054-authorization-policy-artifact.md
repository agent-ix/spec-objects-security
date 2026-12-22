---
id: FR-054
title: "Declare one referenced Cedar authorization policy and schema"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/US-001"
    type: implements
  - target: "ix://agent-ix/spec-objects-security/FR-003"
    type: depends_on
  - target: "ix://agent-ix/spec-objects-security/FR-004"
    type: depends_on
  - target: "ix://agent-ix/spec-objects-security/FR-005"
    type: depends_on
---

# FR-054: Declare one referenced Cedar authorization policy and schema

## Description

The module SHALL define an `authorization_policy` object type whose Markdown
record names one Cedar policy file and one Cedar schema file by repository-
relative paths, so a person can trace the roles, permissions, and data
classifications the policy governs without the record holding a copy of Cedar
source.

## Inputs

- An authored Markdown record with frontmatter keys `id`, `title`, `type`,
  `object`, `policy_language`, `policy_file`, and `schema_file`.
- Authored `governs` links to role, permission, and `data_classification`
  objects, and authored `references` links to `authorization_policy` or
  `policy` objects. Each link is a Quire `{type, target}` relationship record.

## Outputs

- An exported `authorization_policy` object type with an `AuthorizationPolicy`
  schema and an executable authoring skeleton.
- A loaded module whose `authorization_policy` export references
  `schemas/AuthorizationPolicy.json` and admits the declared link targets.

## Behavior

- The declaration frontmatter SHALL contain `id`, `title`,
  `type: authorization_policy`, `object: authorization_policy`,
  `policy_language: cedar`, `policy_file`, and `schema_file`.
- The optional frontmatter `relationships` value SHALL be an array of records
  with exactly the keys `type` and `target`.
- Each `relationships[].type` SHALL be `governs` or `references`, and each
  `relationships[].target` SHALL be a semantic identifier.
- The optional `question_trace_bindings` field SHALL be a non-empty array of
  closed `QuestionTraceBinding` records. Each record SHALL include a non-empty,
  unique `trace_ids` array and exactly one complete environment key:
  `role_id`, `asset_id`, and `verb`; or `principal_type`, `action`, and
  `resource_type`. A record SHALL NOT mix fields from both key forms or omit a
  member of its selected key. Key fields and trace ids SHALL be non-blank.
- The two key forms are mutually exclusive within each binding. Duplicate
  environment-tuple handling is defined by the producer that consumes these
  records.
- `policy_file` SHALL be one non-empty string path ending in `.cedar`.
- An additional Cedar policy file SHALL be represented by a separate
  `authorization_policy` record; the producer validates one policy file and
  one schema file per invocation.
- `schema_file` SHALL be one non-empty string path ending in `.cedarschema` or
  `.cedarschema.json`.
- Each path SHALL use `/` separators.
- Each path SHALL be repository-relative.
- Each path SHALL NOT begin with `/`, a drive prefix such as `C:`, or a UNC
  prefix such as `\\server`.
- Each path SHALL NOT contain a backslash, empty segment, `.` segment, or `..`
  segment.
- The module SHALL validate paths lexically only.
- The module SHALL NOT require a referenced file to exist during
  `quire validate`.
- The Cedar producer SHALL check that each selected input exists as a regular
  readable file beneath its capability root before launching Cedar.
- The body SHALL contain a required `## Purpose` section with non-blank prose
  stating what access the policy set governs.
- The `## Purpose` section SHALL contain at least one non-whitespace character.
- The body MAY contain a `## Properties` section.
- The object type SHALL admit `governs` targets `role`, `permission`, and
  `data_classification`.
- The object type SHALL admit `references` targets `authorization_policy` and
  `policy`.
- The object type SHALL reject a `governs` target outside its target set.
- The object type SHALL reject a `references` target outside its target set.
- The module SHALL export `authorization_policy` with
  `data_schema: { schema: schemas/AuthorizationPolicy.json }`.
- The `authorization_policy` skeleton SHALL carry all seven required
  frontmatter keys and a `## Purpose` section.
- The `authorization_policy` skeleton SHALL NOT contain Cedar policy or schema
  source text.
- An extractor SHALL read the authored policy metadata from the declaration's
  frontmatter.
- An extractor SHALL NOT read Cedar policy or schema source from Markdown body
  text.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-054-AC-1 | The shipped `authorization_policy` skeleton itself passes `quire validate` and `quire extract --semantic`; its extracted record contains `policy_language: cedar`, its `.cedar` `policy_file`, and its `.cedarschema` `schema_file`. | Test |
| FR-054-AC-2 | A record with all seven required frontmatter keys, valid scalar paths, and non-blank `## Purpose` text validates and extracts; omitting each of `id`, `title`, `type`, `object`, `policy_language`, `policy_file`, `schema_file`, or `## Purpose`, or using a blank or whitespace-only Purpose body, is refused with a diagnostic naming the missing or invalid field or section. | Test |
| FR-054-AC-3 | A record with `type` or `object` other than `authorization_policy`, or `policy_language` other than `cedar`, is refused with a diagnostic naming the invalid field. | Test |
| FR-054-AC-4 | A scalar `policy_file` ending in `.cedar` and scalar `schema_file` ending in `.cedarschema` or `.cedarschema.json` validate; a list-valued `policy_file` or `schema_file`, an empty value, or a wrong suffix is refused. | Test |
| FR-054-AC-5 | Both path fields refuse POSIX absolute paths, Windows drive paths, UNC paths, backslashes, empty segments, `.` segments, and `..` segments; relative paths using `/` and no forbidden segment validate. | Test |
| FR-054-AC-6 | Quire accepts structurally valid paths without reading the referenced files; a producer request for a well-formed but absent policy or schema file refuses the missing input before Cedar launches. | Test |
| FR-054-AC-7 | A standard Quire `{type: governs, target: <SemanticId>}` relationship to `role`, `permission`, or `data_classification` is admitted; one to an unrelated target such as `asset` is refused. | Test |
| FR-054-AC-8 | A standard Quire `{type: references, target: <SemanticId>}` relationship to `authorization_policy` or `policy` is admitted; one to an unrelated target is refused. A relationship record using the semantic-core `RelationDecl` shape `{verb, category, target}` is refused. | Test |
| FR-054-AC-9 | A valid record with existing referenced policy and schema files plus distinct pasted Cedar source in `## Purpose` extracts only its authored metadata, link records, and two file paths; neither the pasted text nor either referenced file's bytes appear in the extracted record. | Test |
| FR-054-AC-10 | The module exports `authorization_policy` with `schemas/AuthorizationPolicy.json`, and the loaded module exposes that schema and the validated skeleton. | Test |
| FR-054-AC-11 | A valid policy declaration may contain either exact key form with non-empty unique trace ids; records with both forms, a partial form, neither form, empty or duplicate trace ids, or blank key values are refused with a diagnostic identifying `question_trace_bindings`. | Test |

## Dependencies

- **Upstream**: [FR-003](./FR-003-semantic-manifest-contract.md) defines the
  manifest export; [FR-004](./FR-004-role-schemas.md) defines its sealed
  declaration model; [FR-005](./FR-005-executable-skeletons.md) defines
  executable skeleton behavior.
- **Downstream**: [Engineering Assurance FR-112](ix://agent-ix/engineering-assurance/FR-112)
  validates the referenced files through the bounded producer executor.
