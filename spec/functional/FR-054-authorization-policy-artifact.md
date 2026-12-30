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
  `object`, `policy_language`, `policy_file`, and `schema_file`, or with
  `policy_state: planned` in place of the policy file.
- Authored `governs` links to role, permission, and `data_classification`
  objects, and authored `references` links to `authorization_policy` or
  `policy` objects. Each link is a Quire `{type, target}` relationship record.
- An optional authored `cedar_entities` frontmatter block. It contains
  `principal_type`, `roles`, `resources`, and `actions`: a Cedar entity type;
  a map from role ids to Cedar EntityUIDs; a map from asset ids to Cedar
  entity types; and a map from permission verbs to Cedar Action EntityUIDs.
  Map keys and values are written by a person; the module does not derive them
  from record titles.

## Outputs

- An exported `authorization_policy` object type with an `AuthorizationPolicy`
  schema and an executable authoring template.
- A loaded module whose `authorization_policy` export references
  `schemas/AuthorizationPolicy.json` and admits the declared link targets.

## Behavior

- The declaration frontmatter SHALL contain `id`, `title`,
  `type: authorization_policy`, `object: authorization_policy`,
  `policy_language: cedar`, and, unless the policy is planned, `policy_file`
  and `schema_file`.
- A declaration MAY state `policy_state: planned`, its only value, when the
  access rule is decided and its Cedar policy file is not written. A planned
  declaration SHALL NOT hold `policy_file` or `question_trace_bindings`, so a
  reader of the policy file or of its bindings finds no proof that the rule is
  enforced. It MAY hold `schema_file` and `cedar_entities`. When the policy file
  exists, the author removes `policy_state` and names both files.
- `type` SHALL select the object type whose frontmatter schema, required
  sections, and extraction record apply. This module adds no rule for `object`
  on a record whose `type` is another known type; which semantic record Quire
  resolves from that `object` is outside this requirement.
- The optional frontmatter `relationships` value SHALL be an array of records
  with exactly the keys `type` and `target`.
- Each `relationships[].type` SHALL be `governs` or `references`, and each
  `relationships[].target` SHALL be a semantic identifier.
- The optional `cedar_entities` block SHALL be a closed object with exactly
  `principal_type`, `roles`, `resources`, and `actions`. The principal and
  resource values SHALL be Cedar entity type names. Role-map and action-map
  values SHALL be Cedar EntityUIDs. Role and asset keys identify records;
  action keys identify permission verbs. Empty maps are allowed.
- A Cedar entity type name SHALL have the qualified-name form
  `Namespace::Type` or `Type`. A Cedar EntityUID SHALL have the form
  `Type::"id"`, where `Type` is such a qualified name and `id` is the content
  of a Cedar string literal: it holds no raw `"`, and a backslash starts an
  escape. `Example::Action::"invoice:read"` is one such value.
- The module SHALL check only this structure of a type name or EntityUID.
  Cedar decides the rest, such as which escapes are valid and whether the
  schema declares the type or action.
- The module SHALL NOT check that a map key names an existing role, asset, or
  permission verb.
- The optional `question_trace_bindings` field SHALL be a non-empty array of
  closed `AuthorizationPolicyTraceBinding` records. This authored union type
  is distinct from the semantic-core `QuestionTraceBinding` model, which has
  only the role key form. Each record SHALL include a non-empty,
  unique `trace_ids` array and exactly one complete environment key:
  `role_id`, `asset_id`, and `verb`; or `principal_type`, `action`, and
  `resource_type`. A record SHALL NOT mix fields from both key forms or omit a
  member of its selected key. Key fields and trace ids SHALL be non-blank.
- Rows of both key forms MAY coexist in one declaration.
- [Quoin FR-275](ix://agent-ix/quoin/FR-275) defines how the authored
  mappings and bindings are read, including unresolved map keys and duplicate
  binding keys.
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
- The `authorization_policy` template SHALL carry the seven frontmatter keys of
  a policy that is not planned and a `## Purpose` section.
- The `authorization_policy` template SHALL NOT contain Cedar policy or schema
  source text.
- An extractor SHALL read the authored policy metadata from the declaration's
  frontmatter.
- An extractor SHALL NOT read Cedar policy or schema source from Markdown body
  text.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-054-AC-1 | The shipped `authorization_policy` template itself passes `quire validate` and `quire extract --semantic`; its extracted record contains `policy_language: cedar`, its `.cedar` `policy_file`, and its `.cedarschema` `schema_file`. | Test |
| FR-054-AC-2 | A record that is not planned, with all seven required frontmatter keys, valid scalar paths, and non-blank `## Purpose` text validates and extracts; omitting each of `id`, `title`, `type`, `object`, `policy_language`, `policy_file`, `schema_file`, or `## Purpose`, or using a blank or whitespace-only Purpose body, is refused with a diagnostic naming the missing or invalid field or section. | Test |
| FR-054-AC-3 | With `type: authorization_policy`, an `object` other than `authorization_policy` or a `policy_language` other than `cedar` is refused with a diagnostic naming that field. A record with an unknown `type` is refused with a diagnostic naming the type. A record with another known `type`, such as `type: role` with `object: authorization_policy`, is checked as that type, and its extraction record has that type and no authorization-policy field. | Test |
| FR-054-AC-4 | A scalar `policy_file` ending in `.cedar` and scalar `schema_file` ending in `.cedarschema` or `.cedarschema.json` validate; a list-valued `policy_file` or `schema_file`, an empty value, or a wrong suffix is refused. | Test |
| FR-054-AC-5 | Both path fields refuse POSIX absolute paths, Windows drive paths, UNC paths, backslashes, empty segments, `.` segments, and `..` segments; relative paths using `/` and no forbidden segment validate. | Test |
| FR-054-AC-6 | Quire accepts structurally valid relative paths without reading the referenced files, including when those paths do not exist; extraction returns the exact authored paths and does not include referenced file bytes. | Test |
| FR-054-AC-7 | A standard Quire `{type: governs, target: <SemanticId>}` relationship to `role`, `permission`, or `data_classification` is admitted; one to an unrelated target such as `asset` is refused. | Test |
| FR-054-AC-8 | A standard Quire `{type: references, target: <SemanticId>}` relationship to `authorization_policy` or `policy` is admitted; one to an unrelated target is refused. A relationship record using the semantic-core `RelationDecl` shape `{verb, category, target}` is refused. | Test |
| FR-054-AC-9 | A valid record with existing referenced policy and schema files plus distinct pasted Cedar source in `## Purpose` extracts only its authored metadata, link records, and two file paths; neither the pasted text nor either referenced file's bytes appear in the extracted record. | Test |
| FR-054-AC-10 | The module exports `authorization_policy` with `schemas/AuthorizationPolicy.json`, and the loaded module exposes that schema and the validated template. | Test |
| FR-054-AC-11 | An `authorization_policy` record without `cedar_entities` remains valid. A present mapping with all four keys and typed values, including EntityUIDs whose ids hold a dot, a colon, a space, a non-ASCII letter, or an escaped quote, is retained on extraction. A missing mapping member, unexpected map member, unexpected outer `cedar_entities` member, malformed map property name, malformed entity type, or malformed EntityUID (no quotes, an unclosed quote, text after the closing quote, or an empty type) is refused with a diagnostic naming the field. | Test |
| FR-054-AC-12 | One declaration can contain distinct `AuthorizationPolicyTraceBinding` rows for role/asset/verb and principal-type/action-EntityUID/resource-type keys, and extraction retains each row with only the fields of its own key form. A row that mixes the two forms is refused. | Test |
| FR-054-AC-13 | Binding records with neither key form, either incomplete form (including missing action or resource type in the environment form), mixed forms, an empty `question_trace_bindings` array, empty `trace_ids`, duplicate trace ids, whitespace-only role/asset/verb or trace ids, malformed principal/resource type, or malformed action EntityUID are refused with a located diagnostic identifying the binding field. | Test |
| FR-054-AC-14 | An authorization-policy relationship record with a `type` other than `governs` or `references` fails its schema. | Test |
| FR-054-AC-15 | A declaration with `policy_state: planned` and neither file validates and extracts, with `schema_file` and `cedar_entities` or without them; without `policy_state` it is refused, naming both files. | Test |
| FR-054-AC-16 | A planned declaration that holds `policy_file` or `question_trace_bindings`, or a `policy_state` other than `planned`, is refused naming the field. | Test |

## Dependencies

- **Upstream**: [FR-003](./FR-003-semantic-manifest-contract.md) defines the
  manifest export; [FR-004](./FR-004-role-schemas.md) defines its sealed
  declaration model; [FR-005](./FR-005-executable-skeletons.md) defines
  executable template behavior.
- **Downstream**: [Engineering Assurance FR-112](ix://agent-ix/engineering-assurance/FR-112)
  validates the referenced files through the bounded producer executor; its
  FR-112-AC-7 owns missing, unreadable, and non-regular input preflight before
  Cedar launches. [Quoin FR-275](ix://agent-ix/quoin/FR-275) reads the
  `cedar_entities` mapping and the question trace bindings.
