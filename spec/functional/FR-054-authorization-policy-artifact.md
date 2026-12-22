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
- An optional authored `cedar_entities` frontmatter block. It contains
  `principal_type`, `roles`, `resources`, and `actions`: a Cedar entity type;
  a map from role ids to Cedar EntityUIDs; a map from asset ids to Cedar
  entity types; and a map from permission verbs to Cedar Action EntityUIDs.
  Map keys and values are written by a person; the module and generator do not
  guess them from record titles.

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
- The optional `cedar_entities` block SHALL be a closed object with exactly
  `principal_type`, `roles`, `resources`, and `actions`. The principal and
  resource values SHALL be Cedar entity type names. Role-map and action-map
  values SHALL be Cedar EntityUIDs. Role and asset keys identify records;
  action keys identify permission verbs. Empty maps are allowed so the
  consuming generator can report a missing mapping for the specific question
  environment.
- Cedar entity type names SHALL use the supported qualified-name form
  `Namespace::Type` or `Type`; Cedar EntityUID values SHALL use the supported
  literal form `EntityType::\"id\"` with dots permitted in the quoted id,
  such as `Example::Action::\"invoice.read\"`. Quire validates these structural forms
  only. Quoin checks that map keys resolve to the named records and refuses a
  missing or invalid mapping before generating output. Cedar remains the
  authority for policy/source compatibility when analysis runs.
- The optional `question_trace_bindings` field SHALL be a non-empty array of
  closed `AuthorizationPolicyTraceBinding` records. This authored union type
  is distinct from the role-key-only `QuestionTraceBinding` semantic-core
  output record produced by Quoin. Each source record SHALL include a non-empty,
  unique `trace_ids` array and exactly one complete environment key:
  `role_id`, `asset_id`, and `verb`; or `principal_type`, `action`, and
  `resource_type`. A record SHALL NOT mix fields from both key forms or omit a
  member of its selected key. Key fields and trace ids SHALL be non-blank.
- Quoin SHALL read both authored binding forms. It SHALL project each
  `role_id`/`asset_id`/`verb` binding into an ordinary question's semantic-core
  `QuestionTraceBinding`, and each `principal_type`/`action`/`resource_type`
  binding into `change_impact_bindings` for change-impact questions. The EA
  producer SHALL consume only that materialized question set; it SHALL NOT
  read AuthorizationPolicy declarations. Distinct source rows for both forms
  MAY coexist, but one row SHALL NOT be projected into the other form.
  Duplicate environment-tuple handling is defined by the consuming producer.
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
| FR-054-AC-6 | Quire accepts structurally valid relative paths without reading the referenced files, including when those paths do not exist; extraction returns the exact authored paths and does not include referenced file bytes. | Test |
| FR-054-AC-7 | A standard Quire `{type: governs, target: <SemanticId>}` relationship to `role`, `permission`, or `data_classification` is admitted; one to an unrelated target such as `asset` is refused. | Test |
| FR-054-AC-8 | A standard Quire `{type: references, target: <SemanticId>}` relationship to `authorization_policy` or `policy` is admitted; one to an unrelated target is refused. A relationship record using the semantic-core `RelationDecl` shape `{verb, category, target}` is refused. | Test |
| FR-054-AC-9 | A valid record with existing referenced policy and schema files plus distinct pasted Cedar source in `## Purpose` extracts only its authored metadata, link records, and two file paths; neither the pasted text nor either referenced file's bytes appear in the extracted record. | Test |
| FR-054-AC-10 | The module exports `authorization_policy` with `schemas/AuthorizationPolicy.json`, and the loaded module exposes that schema and the validated skeleton. | Test |
| FR-054-AC-11 | An `authorization_policy` record without `cedar_entities` remains valid. A present mapping with all four keys and typed values, including an EntityUID with a dotted id such as `Example::Action::\"invoice.read\"`, is retained on extraction. A missing mapping member, unexpected map member, unexpected outer `cedar_entities` member, malformed map property name, malformed entity type, or malformed EntityUID is refused with a diagnostic naming the field. A well-formed map key that does not resolve to a role, asset, or permission verb is refused by the Quoin generator before output. | Test |
| FR-054-AC-12 | One declaration can contain distinct `AuthorizationPolicyTraceBinding` rows for role/asset/verb and principal-type/action-EntityUID/resource-type keys. Quoin projects the former into ordinary `QuestionTraceBinding` records and the latter into `change_impact_bindings`; EA reads only the materialized question set. The two authored forms cannot be mixed within one row. | Test |
| FR-054-AC-13 | Binding records with neither key form, either incomplete form (including missing action or resource type in the environment form), mixed forms, an empty `question_trace_bindings` array, empty `trace_ids`, duplicate trace ids, whitespace-only role/asset/verb or trace ids, malformed principal/resource type, or malformed action EntityUID are refused with a located diagnostic identifying the binding field. | Test |

## Dependencies

- **Upstream**: [FR-003](./FR-003-semantic-manifest-contract.md) defines the
  manifest export; [FR-004](./FR-004-role-schemas.md) defines its sealed
  declaration model; [FR-005](./FR-005-executable-skeletons.md) defines
  executable skeleton behavior.
- **Downstream**: [Engineering Assurance FR-112](ix://agent-ix/engineering-assurance/FR-112)
  validates the referenced files through the bounded producer executor; its
  FR-112-AC-7 owns missing, unreadable, and non-regular input preflight before
  Cedar launches.
