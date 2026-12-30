---
id: FR-004
title: "Give every security object type a role-distinct declaration schema"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/US-001"
    type: "implements"
  - target: "ix://agent-ix/filament-core-data/FR-031"
    type: "depends_on"
---
# FR-004: Give every security object type a role-distinct declaration schema

## Description

The TypeSpec source SHALL declare one model per security object type whose
emitted schema validates that type's declaration record
`{ fields?, relations?, clauses?, operations?, … }` with type-specific
required keys, forbidden keys, and item rules, so that no type is a
placeholder and each security role refuses the records that violate its own
rules.

## Inputs

- semantic-core grammar models: `FieldDecl`, `RelationDecl`,
  `OperationDecl`, `ClauseRef`, `EnumValue`, `DefaultDecl`, `Identifier`,
  `SemanticId`, `KernelScalar`.
- The declaration record Quire assembles per artifact: `fields` from
  `## Properties`, `clauses` from `## Invariants`, `operations` from
  `## Operations` (quire-rs FR-070/FR-071), with any key absent when its
  section is absent.

## Outputs

- One model for every object type named by [FR-003](./FR-003-semantic-manifest-contract.md), each emitted as `schemas/<Model>.json`,
  sealed (`unevaluatedProperties: {not: {}}`).
- Support models emitted as sibling files: the open marker models
  `IdentityField`, `DefaultedField`, `OccurrenceField`, `OccurrenceTypeRef`,
  `StrideCategoryField`, `SeverityField`, `LikelihoodField`, `ImpactField`,
  `StatusField`, `LevelField`, `TrustLevelField`, `EffectivenessField`,
  `AnomalyStatementField`; the records `ControlMapping`, `FlowStep` and
  `VexStatement`; and the closed graded vocabularies
  `Severity`, `Likelihood`, `Impact`, `StrideCategory`, `ControlEffectiveness`,
  `FindingStatus`, `ConfidentialityLevel`, `TrustLevel`, `SecretLifecycle` and
  `MfaFactorKind`; the lifecycle and VEX vocabularies `VulnerabilityStatus`,
  `VexStatus` and `VexJustification`; the control and audit-event frontmatter
  schemas `ControlFrontmatter` and `AuditEventFrontmatter`; the processing-
  activity support schemas `ProcessingRole`, `ProcessingActivityFrontmatter`,
  `NonBlankText` and `RegionCode`; and the DPIA support schemas `DpiaFrontmatter`
  and `DpiaText`; and the audit-finding support schemas `EvidenceRead` and `AuditVerdict`; and the support schemas that FR-074 and FR-075 name.

## Behavior

Each model SHALL enforce its row of the following table. "Identity field"
means a `FieldDecl` with `identity: true`; "occurrence field" a `FieldDecl`
whose `type.target` is the tagged kernel scalar `{kind: "KernelScalar", value: "Timestamp"}`; "defaulted field" a `FieldDecl` carrying a
`default`; "a `<name>` field" a `FieldDecl` whose `name` is that literal.
These readings are semantic-core reader conventions (the identity flag
is set only by a bare `identity` keyword in a Constraints cell and is absent,
not `false`, otherwise; a `type.target` is a tagged object, `{kind: "KernelScalar", value: "Timestamp"}` for a kernel scalar and `{kind: "SemanticId", value: "ix://..."}` for a type), so a
semantic-core release that renders `identity: false` is a breaking change to these schemas.

| Object type | Model | Required keys | Optional keys | Item rules |
|---|---|---|---|---|
| asset | `Asset` | `fields` | `relations`, `clauses`, `operations`, `classification: ConfidentialityLevel`, `owner: SemanticId`, `tenant: NonBlankText` from [FR-044](./FR-044-identify-tenant-access-resources.md) | `fields` has ≥ 1 item and ≥ 1 identity field |
| role | `Role` | `fields` | `relations`, `clauses`, `grants: SemanticId[]`, `relationships` from [FR-045](./FR-045-declare-resource-scoped-permissions.md) | `fields` has ≥ 1 item and ≥ 1 identity field; `operations` forbidden — a role is a grant set, not behaviour |
| permission | `Permission` | `fields` | `clauses`, `resource: SemanticId`, `verb: Identifier`, `tenant`, `relationships` | `fields` has ≥ 1 item and ≥ 1 identity field; `operations` and `relations` forbidden. [FR-045](./FR-045-declare-resource-scoped-permissions.md) defines the typed resource relationship form. |
| scope | `Scope` | `fields` | `clauses`, `includes: SemanticId[]` | `fields` has ≥ 1 item and ≥ 1 identity field; `operations` and `relations` forbidden |
| mfa_method | `MfaMethod` | `fields` | `clauses`, `operations`, `factor_kind: MfaFactorKind`, `kind: string` (`minLength: 1`) | `fields` has ≥ 1 item, ≥ 1 identity field, and 0 defaulted fields |
| threat | `Threat` | `fields` | `clauses`, `relations`, `stride_category: StrideCategory`, `vector: string` (`minLength: 1`), `exploits: SemanticId[]` | `fields` has ≥ 1 item, ≥ 1 identity field, and ≥ 1 `stride_category` field; `operations` forbidden |
| vulnerability | `Vulnerability` | `fields` | `clauses`, `relations`, `severity: Severity`, `cve_id: string`, `affects: SemanticId[]`, `status: VulnerabilityStatus`, `disposition: NonBlankText`, `disposition_by: NonBlankText`, `discovered_at: date`, `disclosed_at: date`, `fixed_at: date` | `fields` has ≥ 1 item, ≥ 1 identity field, and ≥ 1 `severity` field; `operations` forbidden |
| risk | `Risk` | `fields` | `clauses`, `relations`, `likelihood: Likelihood`, `impact: Impact`, `arises_from: SemanticId[]` | `fields` has ≥ 1 item, ≥ 1 identity field, ≥ 1 `likelihood` field and ≥ 1 `impact` field; `operations` forbidden |
| audit_finding | `AuditFinding` | `fields`, `evidence_read` | `clauses`, `relations`, `status: FindingStatus`, `traces_to: SemanticId[]`, `question`, `verdict: AuditVerdict`, `missing` from [FR-072](./FR-072-audit-finding-record.md) | `fields` has ≥ 1 item, ≥ 1 identity field, and ≥ 1 `status` field; `operations` forbidden |
| anomaly | `AnomalyRecord` | `fields` | `clauses`, `relations`, `source_ref: SemanticId`, `origin: AnomalyOrigin` | `fields` has ≥ 1 item, ≥ 1 identity field, and ≥ 1 `statement` field; `operations` forbidden |
| soup_record | `SoupRecord` | `fields` | `purl: string`, `name: string`, `version: string`, `supplier: string`, `license: string`, `license_fact_ref: SemanticId`, `finding_refs: SemanticId[]`, `inventory_ref: SemanticId`, `serves: SemanticId[]`, `known_anomalies: Anomaly[]`, `support_status: SoupSupportStatus`, `end_of_support: string`, `disposition_clause: string`, `vex_statements: VexStatement[]`, `integrity_checks: IntegrityCheck[]` | `fields` has ≥ 1 item, ≥ 1 identity field, ≥ 1 `purl` field, and 0 defaulted fields; `operations`, `relations` and `clauses` forbidden; no key beyond those listed (the field set of [FR-009](./FR-009-soup-record-identity-and-promotion.md), [FR-010](./FR-010-soup-record-fields.md), [FR-022](./FR-022-vex-statements-on-soup-records.md) and [FR-053](./FR-053-soup-integrity-check-history.md)) |
| data_classification | `DataClassification` | `fields` | `clauses`, `level: ConfidentialityLevel`, `values: EnumValue[]`, `regulatedCategories: RegulatedDataCategory[]`, `characteristics: ClassificationCharacteristic[]` | `fields` has ≥ 1 item, ≥ 1 identity field, and ≥ 1 `level` field. `operations` and `relations` are forbidden. Each authored category or characteristic list is nonempty and contains unique entries. See [FR-023](./FR-023-regulated-data-categories-on-data-classification.md) and [FR-046](./FR-046-field-classification-characteristics.md). |
| class_reclassification | `ClassReclassification` | `status: ReclassificationStatus` | `owner: ReclassificationText`, `rationale: ReclassificationText`, `evidence: ReclassificationEvidence[]` | Evidence is nonempty with unique entries when present. The `approved` status requires the owner name, rationale, and evidence. [FR-047](./FR-047-evidenced-reclassification.md) defines the class relationships and versioned evidence. |
| attack_surface | `AttackSurface` | `fields` | `clauses`, `relations`, `exposes: SemanticId[]` | `fields` has ≥ 1 item and ≥ 1 identity field; `operations` forbidden |
| trust_boundary | `TrustBoundary` | `fields`, `clauses` | `relations`, `trust_level: TrustLevel` | `fields` has ≥ 1 item, ≥ 1 identity field and ≥ 1 `trust_level` field; `clauses` has ≥ 1 item — a boundary that admits every crossing is not a boundary; `operations` forbidden |
| threat_model | `ThreatModel` | `fields`, `method: ThreatModelMethod`, `reviewed_by: string` | `clauses`, `relations` | `fields` has ≥ 1 item and ≥ 1 identity field. `reviewed_by` is nonempty. [FR-026](./FR-026-threat-model-object.md) defines the method and authoring contract. |
| secret | `Secret` | `fields` | `clauses`, `operations`, `lifecycle: SecretLifecycle`, `material_ref: SemanticId`, `custodian: SemanticId`, `classification: ConfidentialityLevel` | `fields` has ≥ 1 item, ≥ 1 identity field, and 0 defaulted fields; `relations` forbidden |
| encryption_key | `EncryptionKey` | `fields` | `clauses`, `operations`, `lifecycle: SecretLifecycle`, `material_ref: SemanticId`, `custodian: SemanticId`, `algorithm: Identifier`, `rotation: string` (ISO 8601 duration) | `fields` has ≥ 1 item, ≥ 1 identity field, and 0 defaulted fields; `relations` forbidden |
| jwt_claim | `JwtClaim` | `fields` | `clauses`, `classification: ConfidentialityLevel`, `issuer: SemanticId` | `fields` has ≥ 1 item, ≥ 1 identity field, and 0 defaulted fields; `operations` and `relations` forbidden |
| csrf_token | `CsrfToken` | `fields` | `clauses`, `binds: SemanticId`, `rotation_window: string` (ISO 8601 duration) | `fields` has ≥ 1 item, ≥ 1 identity field, and 0 defaulted fields; `operations` and `relations` forbidden |
| policy | `Policy` | `clauses` | `fields`, `relations`, `governs: SemanticId[]` | `clauses` has ≥ 1 item — a policy that constrains nothing is prose; `operations` forbidden |
| authorization_policy | `AuthorizationPolicy` | `policy_language: "cedar"`, `policy_file: string`, `schema_file: string`, unless `policy_state: "planned"` ([FR-054](./FR-054-authorization-policy-artifact.md)), optional `cedar_entities` map and `question_trace_bindings` | `relationships` records with type `governs` or `references`, and `target: SemanticId` | `relationships` uses Quire's `{type,target}` record shape, not semantic-core `RelationDecl`; target allowlists, path rules, entity maps and trace-binding forms are defined by [FR-054](./FR-054-authorization-policy-artifact.md) |
| scope_exclusion | `ScopeExclusion` | `set`, `clause`, `responsible: SemanticId`, `rationale`, `decision`, `decision_owner: SemanticId`, `approval_ref` | `expires_at: string` (`format: date-time`) | `fields`, `clauses`, `operations` and `relations` forbidden by the seal; see [FR-016](./FR-016-scope-exclusion-object.md), which also lists the `decision` values and which of them takes `expires_at` |
| control | `Control` | `clauses`, `fields` | `operations`, `effectiveness: ControlEffectiveness`, `mitigates: SemanticId[]`, `mappings: ControlMapping[]` | `clauses` has ≥ 1 item; `fields` has ≥ 1 item and ≥ 1 `effectiveness` field, so effectiveness is always stated and never inferred; `relations` forbidden |
| password_policy | `PasswordPolicy` | `clauses` | `fields` | `clauses` has ≥ 1 item; `operations` and `relations` forbidden |
| cors_policy | `CorsPolicy` | `clauses` | `fields`, `allowed_origins: string[]` | `clauses` has ≥ 1 item; `operations` and `relations` forbidden |
| session_config | `SessionConfig` | `clauses` | `fields`, `binds_flow: SemanticId` | `clauses` has ≥ 1 item; `operations` and `relations` forbidden |
| auth_flow | `AuthFlow` | `operations` | `fields`, `clauses`, `steps: FlowStep[]` | `operations` has ≥ 1 item — a flow is its exchanges; `fields` has 0 defaulted fields; `relations` forbidden |
| audit_event | `AuditEvent` | `fields` | `clauses`, `source: SemanticId` | `fields` has ≥ 1 item, 0 identity fields, ≥ 1 occurrence field, and 0 defaulted fields; `operations` and `relations` forbidden |
| processing_activity | `ProcessingActivity` | `role`, `controller`, `home_regions` | `joint_controllers`, `representative`, `dpo_contact`, `purposes`, `data_subject_categories`, `retention` | `role` is `controller` or `processor`; role-specific constraints are defined by FR-028; `home_regions` has ≥ 1 item |
| dpia | `Dpia` | `id`, `title`, `type: dpia`, `risks`, `measures`, `dpo_advice`, `sign_off` | `relationships` | Each authored string has `minLength: 1` and requires a non-whitespace character; links are constrained by FR-048 |
| asset_categorisation, security_zone, security_conduit, security_responsibility | the model of each | `id`, `title`, `type` and the keys of [FR-074](./FR-074-zones-categorisation-and-responsibilities.md) | as FR-074 lists | `fields`, `clauses`, `operations` and `relations` forbidden by the seal |
| patch_source, patch_evaluation, patch_decision, vulnerability_assessment | the model of each | `id`, `title`, `type` and the keys of [FR-075](./FR-075-patch-evaluation-and-vulnerability-assessment.md) | as FR-075 lists | `fields`, `clauses`, `operations` and `relations` forbidden by the seal |

- The keys `mappings` and `effectiveness` of `control` are populated by the `record-sections` mapping (`agent-ix/quire-rs` FR-081) from the `## Mappings` and `## Effectiveness` sections, as [FR-014](./FR-014-control-mappings-are-clause-references.md) defines; the extractor still does not populate the other keys listed below.
- `ControlMapping` SHALL be `{ set: string, clause: string }` as [FR-014](./FR-014-control-mappings-are-clause-references.md) defines it.
- `FlowStep` SHALL be `{ name: Identifier, actor: Identifier, doc?: string }`.
- Each graded vocabulary SHALL be a closed enum whose members are exactly those listed in [FR-006](./FR-006-security-safe-declarations.md), including its explicit unassessed member.
- Every `fields`, `params`, `clauses`, `operations`, and `relations` item SHALL be validated by `$ref` to the semantic-core model, never by a copied definition.
- Every row above SHALL additionally carry the "0 defaulted fields" rule of [FR-006](./FR-006-security-safe-declarations.md), whether or not its Item rules column repeats it.
- That rule SHALL extend to `operations[].params[]` wherever the type admits `operations`, because a parameter is a `FieldDecl` too.
- The TypeSpec source SHALL express every positive item rule through the official emitter's `@contains` decorator over an open marker model: `@contains(IdentityField)` for "≥ 1 identity field", `@contains(OccurrenceField)` for "≥ 1 occurrence field".
- The TypeSpec source SHALL express every negative item rule ("0 identity fields", "0 defaulted fields") as `items: { not: { $ref: <marker> } }` rather than as a counting predicate, for the reason [FR-006](./FR-006-security-safe-declarations.md) gives: a counting predicate inverts under a validator that does not implement `minContains`/`maxContains`, and `items`/`not` cannot.
- Because JSON Schema admits one `contains` per array, the TypeSpec source SHALL carry every predicate beyond the first on that array as an `@extension("allOf", …)` clause referencing the marker file (`DefaultedField.json`, `OccurrenceField.json`, `IdentityField.json`, `SeverityField.json`, and the rest); the generator normalizes those relative `$ref`s per FR-002.
- Every cross-reference a declaration makes (`type.target`, `RelationDecl.target`, `owner`, `responsible`, `resource`, `grants`, `includes`, `exploits`, `affects`, `references`, `arises_from`, `traces_to`, `exposes`, `material_ref`, `custodian`, `issuer`, `binds`, `binds_flow`, `governs`, `mitigates`, `source`, `source_ref`) SHALL be a `SemanticId` or `KernelScalar` per semantic-core, so a bare token is rejected by the schema; resolution against the bundle, and the placeholder `ix://<org>/<repo>/unresolved/<Token>` with its `semantic.unresolved-type` finding, exist today for `type.target` only (quire-rs FR-070). No published mapping covers the other keys: `agent-ix/quoin#335` is the ticket that would own one, and its body scopes itself to the ten `spec-objects-business` keys and names none of these, so this module records the gap rather than assuming that ticket will close it.
- The `MfaMethod`, `Threat`, `EncryptionKey` and `CsrfToken` schemas SHALL each declare one optional string key for what its template authors in frontmatter, because the engine projects every authored frontmatter key into the record that the closed schema validates: `kind` (the MFA method label, for example `totp`), `vector` (the attack-vector text), `rotation` and `rotation_window`. No other model gains a key from this rule.
- For the declaration-specific behavior of control verification evidence references and audit-event retention, see [FR-039](./FR-039-control-verification-and-audit-retention.md).
- The `MfaMethod` and `Threat` schemas SHALL require `kind` and `vector` to be non-empty strings when present.
- Lifecycle fields, validation rules, and `VulnerabilityStatus` are defined authoritatively by [FR-032](./FR-032-vulnerability-lifecycle.md); the `Vulnerability` row above lists their schema projection.
- The `EncryptionKey` and `CsrfToken` schemas SHALL require `rotation` and `rotation_window` to be ISO 8601 durations (for example `P90D`, `PT30M`) when present, refusing any other text.
- Each schema SHALL describe the declared shape only, never a runtime occurrence (a session, an emitted audit record, a scanner hit), which is why `AuditEvent` carries no identity field: occurrence identity belongs to the runtime record, not the declaration.
- Where a key is declared but the current extractor does not populate it (`relations`, `classification`, `owner`, `grants`, `includes`, `resource`, `verb`, `factor_kind`, `stride_category`, `severity`, `cve_id`, `likelihood`, `impact`, `status`, `disposition`, `disposition_by`, `discovered_at`, `disclosed_at`, `fixed_at`, `vex_statements`, `level`, `values`, `crosses`, `exposes`, `lifecycle`, `material_ref`, `custodian`, `algorithm`, `issuer`, `binds`, `binds_flow`, `governs`, `mitigates`, `steps`, `source`, `affects`, `arises_from`, `traces_to`, `exploits`, `allowed_origins`) the key SHALL be optional, so a record produced by today's extractor validates and a future extractor can fill it without a schema change.
- Eight of the optional graded keys SHALL additionally be expressed as an item rule over `fields`, which the extractor does populate — `stride_category`, `severity`, `likelihood`, `impact`, `status`, `level`, `trust_level` and `effectiveness`, one open marker model each — so a threat states its STRIDE class as a row and a control its effectiveness as a row, and the obligation is enforced today rather than deferred.
- The `AnomalyRecord` schema and template contract are defined authoritatively by [FR-032](./FR-032-vulnerability-lifecycle.md); the `anomaly` row above lists its schema projection.
- The remaining graded keys (`lifecycle`, `classification`, `factor_kind`) SHALL carry no item rule: they record how something is held rather than how bad it is, and no refusal in this module turns on them. They are declared, typed, and optional; nothing else is claimed for them.
- The test suite validates authored documents through Quire only. A criterion, or the part of one, over a shape no authored document can carry (a defaulted `FieldDecl` or `params` item, which the Markdown reader refuses before the schema sees it) is verified by inspection of the emitted schema, so that no row claims extraction evidence it does not have. Keys Quire projects from frontmatter (`status`, `level`, `lifecycle`, `factor_kind`, `relations`, `vex_statements` and the rest) are checked as authored documents in the test corpus. (Amended 2026-12-20: the hand-built JSON record tests left with the module's Python tooling.)
- No model SHALL admit a key on a type whose row does not list it; the seal is the mechanism.
- A record carrying a key its type's row does not list SHALL fail validation.

## Constraints

| ID | Constraint | Type | Validation |
|----|------------|------|------------|
| FR-004-CON-1 | No model SHALL redeclare a semantic-core model or scalar; the module namespace contributes archetype shapes only (semantic-core NFR-014 kernel discipline). | Architecture | Test |
| FR-004-CON-2 | The empty record `{}` SHALL fail every object type named by FR-003, because every admitted record shape has a non-empty required set. | Integrity | Inspection |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-004-AC-1 | Each shipped object-type schema named by FR-003 differs from every other in at least one required key, admitted key, or item rule listed in the table. None consists solely of `type: object`. | Inspection |
| FR-004-AC-2 | An asset record with one identity field validates against `Asset.json`; the same record with the identity flag removed fails; a record with no `fields` fails. | Test |
| FR-004-AC-3 | A role record validates; a record carrying `operations` fails. A permission and a scope record each fail when they carry `relations`. | Test |
| FR-004-AC-4 | A threat record with a `stride_category` field validates; the same record without that field fails; a `stride_category` outside `StrideCategory` fails. | Test |
| FR-004-AC-5 | A vulnerability record with a `severity` field validates and one without it fails; a risk record needs both a `likelihood` and an `impact` field, and fails when either is absent; an audit-finding record without a `status` field fails. | Test |
| FR-004-AC-6 | A control record with one clause and an `effectiveness` field validates; the same record without `clauses` fails, and without the `effectiveness` field fails. | Test |
| FR-004-AC-7 | A policy, password-policy, cors-policy and session-config record each validate with one clause and each fail with an empty `clauses` array or with `operations` present. | Test |
| FR-004-AC-8 | An auth-flow record with one operation validates; an empty `operations` array fails; a record carrying `relations` fails. | Test |
| FR-004-AC-9 | An audit-event record with a `Timestamp` field and no identity field validates against `AuditEvent.json`; a record whose only fields are non-`Timestamp` fails; a record with an identity field fails; a record with `operations` fails. | Test |
| FR-004-AC-10 | A trust-boundary record with one clause and a `trust_level` field validates; the same record without `clauses` fails; a `trust_level` outside `TrustLevel` fails. | Test |
| FR-004-AC-11 | The empty record `{}` fails against every schema for an object type named by FR-003. | Inspection |
| FR-004-AC-12 | A `type.target` of `ix://agent-ix/spec-objects-security/unresolved/Mystery` is accepted by the schema (it is a `SemanticId`) and reported by the extractor as `semantic.unresolved-type`; a `SemanticId`-tagged `Mystery` (no `ix://` prefix) is rejected by the schema. | Test |
| FR-004-AC-13 | No module schema redeclares a semantic-core model; every grammar item is a `$ref` to semantic-core. | Test |
| FR-004-AC-14 | A data-classification record with a `level` field validates; one without it fails; a record carrying `relations` fails. | Test |
| FR-004-AC-15 | The `kind` (`MfaMethod`), `vector` (`Threat`), `rotation` (`EncryptionKey`) and `rotation_window` (`CsrfToken`) keys are each optional; a record without them validates, `kind` and `vector` accept non-empty strings and refuse an empty string or a non-string, and `rotation` and `rotation_window` accept the whole-unit ISO 8601 duration profile: `P` followed by ordered, unique integer year, month and day components, or a week-only `PnW` that never mixes with another date component, optionally followed by `T` and ordered, unique integer hour, minute and second components, with no fractions (`P90D`, `P2W`, `P1Y2M3DT4H5M6S`, `PT15M` pass), and refuse a bare `P` or `PT`, a trailing `T`, a repeated or out-of-order component, a week mixed with another date component (`P1Y2W`, `P2W3D`, `P1Y1M1W1D`), a fraction (`P0.5D`, `PT0.5S`) and non-duration text. | Test |
| FR-004-AC-16 | The `Vulnerability` schema projection includes the optional lifecycle properties and types defined by [FR-032](./FR-032-vulnerability-lifecycle.md). | Test |
| FR-004-AC-17 | The `AnomalyRecord` schema projection and template expose the declaration shape defined by [FR-032](./FR-032-vulnerability-lifecycle.md). | Test |
| FR-004-AC-18 | The `AuthorizationPolicy` data schema requires `policy_language` equal to `cedar` and, unless `policy_state` is `planned`, one string `policy_file` and one string `schema_file`; it admits the closed optional `cedar_entities` and `question_trace_bindings` fields, refuses additional undeclared keys, and accepts exact authored path values without reading their files. | Test |

## Dependencies

- **Upstream**: semantic-core FR-031 (`ix://agent-ix/filament-core-data/FR-031`)
- **Build**: [FR-002](./FR-002-emitted-json-schemas.md) emits these models
- **Downstream**: [FR-005](./FR-005-executable-skeletons.md), [FR-006](./FR-006-security-safe-declarations.md); `agent-ix/quire-contract-ir#52` and `agent-ix/filament-core-data#36` read these schemas as fixtures
