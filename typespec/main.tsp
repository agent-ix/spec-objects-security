import "@typespec/json-schema";
import "@agent-ix/semantic-core";

using TypeSpec.JsonSchema;
using AgentIx.Semantic.Core;

/**
 * Tier-2 security object declaration schemas (agent-ix/spec-objects-security#13).
 *
 * One model per security object type this module contributes, each validating
 * that type's Quire declaration record (fields, relations, clauses,
 * operations; quire-rs FR-070..FR-072) with type-specific required keys,
 * forbidden keys, and item rules (FR-004). Every grammar item is a `$ref` to
 * `@agent-ix/semantic-core` and is never redeclared here
 * (FR-004-CON-1); this namespace contributes archetype shapes only.
 *
 * Three security rules are encoded rather than described (FR-006): a
 * declaration of secret material carries no `default`, every graded value
 * comes from a closed vocabulary whose unassessed member is its least-granting
 * state, and no schema anywhere supplies a `default` keyword — so an omitted
 * grade reads as a refusal, never as an implicit grant.
 */
@jsonSchema("https://schemas.agent-ix.org/agent-ix/spec-objects-security/")
namespace AgentIx.SpecObjects.Security;

// ---------------------------------------------------------------------------
// Closed graded vocabularies (FR-006)
//
// Each carries an explicit unassessed member, and that member is the
// least-granting state the vocabulary can express: naming it can never widen
// an allowance, and a value outside the set fails closed.
// ---------------------------------------------------------------------------

/** How bad a vulnerability is. `unknown` states that it was not assessed. */
enum Severity {
  none,
  low,
  medium,
  high,
  critical,
  `unknown`,
}

/**
 * Whether the upstream maintainer still supports a component. `unknown`
 * states that nobody has assessed it; it is not owned by the ten graded
 * vocabularies of FR-006.
 */
enum SoupSupportStatus {
  supported,
  community_supported,
  unsupported,
  `unknown`,
}

/** A person's statement of vulnerability exploitability for a SOUP advisory. */
enum VexStatus {
  affected,
  not_affected,
  under_investigation,
  fixed,
}

/** Why a vulnerability does not affect a component. */
enum VexJustification {
  component_not_present,
  vulnerable_code_not_present,
  vulnerable_code_not_in_execute_path,
  vulnerable_code_cannot_be_controlled_by_adversary,
  inline_mitigations_already_exist,
}

/** Lifecycle states a person may record for a vulnerability. */
enum VulnerabilityStatus {
  open,
  in_remediation,
  remediated,
  closed,
}

/**
 * Where an anomaly was found. It is an observation of provenance, not a
 * grade: it carries no severity and decides no acceptability.
 */
enum AnomalyOrigin {
  `internal-test`,
  `field`,
  `complaint`,
  `soup-advisory`,
}

/** How likely a risk is to be realized. `unknown` states that it was not assessed. */
enum Likelihood {
  rare,
  unlikely,
  possible,
  likely,
  almost_certain,
  `unknown`,
}

/** What a realized risk costs. `unknown` states that it was not assessed. */
enum Impact {
  negligible,
  minor,
  moderate,
  major,
  severe,
  `unknown`,
}

/**
 * How a threat model was worked: STRIDE applied to each element, or to each
 * interaction between elements. There is no `unknown` or `none` member.
 */
enum ThreatModelMethod {
  stride_per_element,
  stride_per_interaction,
}

/** The decision a person records on a risk. There is no default. */
enum RiskDecision {
  undecided,
  accepted,
  not_accepted,
}

/** The STRIDE class of a threat. `unknown` states that it was not classified. */
enum StrideCategory {
  spoofing,
  tampering,
  repudiation,
  information_disclosure,
  denial_of_service,
  elevation_of_privilege,
  `unknown`,
}

/**
 * How well a control works. `not_assessed` is both the unassessed member and
 * the least-granting one: no schema may supply any other value implicitly.
 */
enum ControlEffectiveness {
  not_assessed,
  ineffective,
  partially_effective,
  effective,
}

/** Where an audit finding stands. `unknown` states that it was not triaged. */
enum FindingStatus {
  open,
  in_remediation,
  remediated,
  risk_accepted,
  false_positive,
  `unknown`,
}

/** How sensitive data is. `unknown` states that it was not classified. */
enum ConfidentialityLevel {
  public,
  internal,
  confidential,
  restricted,
  `unknown`,
}

/**
 * The regulated kind of data a classification covers, or `physical_operation`
 * for an asset that is physical equipment, or a control system that commands
 * it: control of the equipment, or harm through its operation, is at stake. The
 * set is closed and has no unassessed member: an absent `regulatedCategories`
 * already means no category was stated. `health` does not imply `personal`;
 * each is stated.
 */
enum RegulatedDataCategory {
  health,
  personal,
  financial,
  physical_operation,
}

/** An authored data property in a project or industry namespace. */
@pattern("^[a-z][a-z0-9_-]*(?:\\.[a-z][a-z0-9_-]*)*:[a-z][a-z0-9_-]*$")
scalar ClassificationCharacteristic extends string;

/** Safeguards a person may state for a control. */
enum Safeguard {
  `encrypt-in-transit`,
  `encrypt-at-rest`,
  anonymize,
  pseudonymize,
  `obtain-consent`,
  `restrict-region`,
  `validate-before-display`,
}

/** Risk-control option a person states for a control, in priority order. */
enum ControlOptionType {
  design,
  protective,
  information,
}

/** Frontmatter keys authored on a control document. */
model ControlFrontmatter {
  @minItems(1)
  @uniqueItems
  safeguards?: Safeguard[];
  option_type?: ControlOptionType;
  @minItems(1)
  @uniqueItems
  verification_evidence_refs?: SemanticId[];
}

/** Field bindings used to extract records-access audit events. */
model AuditEventRecordsAccess {
  @extension("x-quire-property-field-reference", true)
  @pattern("\\S")
  actor_field: NonBlankText;
  @extension("x-quire-property-field-reference", true)
  @pattern("\\S")
  item_field: NonBlankText;
  @extension("x-quire-property-field-reference", true)
  @pattern("\\S")
  action_field: NonBlankText;
}

/**
 * Field bindings that name the Properties rows recording a sink write. Each
 * value names one row of the declaration; the object declares no link between
 * a row and a `records_sink_to` target.
 */
model AuditEventRecordsSink {
  @extension("x-quire-property-field-reference", true)
  @pattern("\\S")
  sink_field: NonBlankText;

  @extension("x-quire-property-field-reference", "list")
  @pattern("\\S")
  categories_field: NonBlankText;

  @extension("x-quire-property-field-reference", true)
  @pattern("\\S")
  role_field: NonBlankText;

  @extension("x-quire-property-field-reference", true)
  @pattern("\\S")
  purpose_field: NonBlankText;

  @extension("x-quire-property-field-reference", true)
  @pattern("\\S")
  provider_field: NonBlankText;

  @extension("x-quire-property-field-reference", true)
  @pattern("\\S")
  region_field: NonBlankText;

  ...Record<never>;
}

/** Frontmatter keys authored on an audit-event declaration. */
model AuditEventFrontmatter {
  @pattern("\\S")
  retention?: NonBlankText;
  records_access?: AuditEventRecordsAccess;
  records_sink?: AuditEventRecordsSink;
}

/** Frontmatter keys authored on a data-classification document. */
model DataClassificationFrontmatter {
  title: string;
  @minItems(1)
  @uniqueItems
  regulated_categories?: RegulatedDataCategory[];
  @minItems(1)
  @uniqueItems
  characteristics?: ClassificationCharacteristic[];
}

enum ReclassificationStatus {
  proposed,
  rejected,
  approved,
}

@pattern(".*\\S.*")
scalar ReclassificationText extends string;

/** A versioned reference to the evidence considered by the decision owner. */
model ReclassificationEvidence {
  reference: ReclassificationText;
  revision: ReclassificationText;
  ...Record<never>;
}

/** A person's decision to change one classification on a field mapping. */
model ReclassificationFacts {
  status: ReclassificationStatus;
  owner?: ReclassificationText;
  rationale?: ReclassificationText;
  @minItems(1)
  @uniqueItems
  evidence?: ReclassificationEvidence[];
}

@extension(
  "allOf",
  #[
    #{
      `properties`: #{
        relationships: #{
          `type`: "array",
          allOf: #[
            #{
              contains: #{ `properties`: #{ `type`: #{ `const`: "reclassifies_from" } }, required: #["type"] },
              minContains: 0,
              maxContains: 1,
            },
            #{
              contains: #{ `properties`: #{ `type`: #{ `const`: "reclassifies_to" } }, required: #["type"] },
              minContains: 0,
              maxContains: 1,
            },
          ],
        },
      },
    },
  ]
)
model ClassReclassificationFrontmatter {
  ...ReclassificationFacts;
  ...Record<unknown>;
}

@extension(
  "allOf",
  #[
    #{
      `if`: #{ `properties`: #{ status: #{ `const`: "approved" } }, required: #["status"] },
      `then`: #{ required: #["owner", "rationale", "evidence"] },
    },
  ]
)
model ClassReclassification {
  ...ReclassificationFacts;
  ...Record<never>;
}

/** Risk keys authored in frontmatter; other project metadata remains open. */
model RiskFrontmatter {
  decision?: RiskDecision;
}

/**
 * How far a zone is trusted. `untrusted` is the unassessed member, because the
 * least-granting reading of "we never decided" is "we do not trust it".
 */
enum TrustLevel {
  untrusted,
  semi_trusted,
  trusted,
  `unknown`,
}

/** Frontmatter keys authored on a trust-boundary document. */
model TrustBoundaryFrontmatter {
  trust_level: TrustLevel;
}

/** Where secret material is in its life. `unknown` states that it was not tracked. */
enum SecretLifecycle {
  proposed,
  active,
  rotating,
  revoked,
  compromised,
  `unknown`,
}

/** Which authentication factor an MFA method is. `unknown` states that it was not classified. */
enum MfaFactorKind {
  knowledge,
  possession,
  inherence,
  `unknown`,
}

/** The role this activity plays for the processing it describes. */
enum ProcessingRole {
  controller,
  processor,
}

/** Non-empty person-authored text used for names, contacts, purposes and retention. */
@minLength(1)
scalar NonBlankText extends string;

/** Same location vocabulary as architecture's data_sink.region. */
@pattern("^([A-Z]{2}|eu|eea)$")
scalar RegionCode extends string;

/** Person-authored context for one covered processing activity (FR-028). */
@extension(
  "allOf",
  #[
    #{ `if`: #{ `properties`: #{ role: #{ `const`: "controller" } }, `required`: #["role"] },
       `then`: #{ `properties`: #{ controller: #{ `$ref`: "NonBlankText.json" } }, `required`: #["purposes", "data_subject_categories", "retention"] } },
    #{ `if`: #{ `properties`: #{ role: #{ `const`: "processor" } }, `required`: #["role"] },
       `then`: #{ `properties`: #{ controller: #{ `type`: "array", `minItems`: 1, `items`: #{ `$ref`: "NonBlankText.json" } } }, `required`: #["processor"], `not`: #{ `required`: #["joint_controllers"] } } }
  ]
)
model ProcessingActivityFrontmatter {
  role: ProcessingRole;
  controller: NonBlankText | NonBlankText[];
  @minItems(1)
  home_regions: RegionCode[];
  processor?: NonBlankText;
  @minItems(1) joint_controllers?: NonBlankText[];
  representative?: NonBlankText;
  dpo_contact?: NonBlankText;
  @minItems(1) purposes?: NonBlankText[];
  @minItems(1) data_subject_categories?: NonBlankText[];
  retention?: NonBlankText;
}

/** Processing activity declaration record; authored frontmatter is projected without defaults. */
@extension(
  "allOf",
  #[
    #{ `if`: #{ `properties`: #{ role: #{ `const`: "controller" } }, `required`: #["role"] },
       `then`: #{ `properties`: #{ controller: #{ `$ref`: "NonBlankText.json" } }, `required`: #["purposes", "data_subject_categories", "retention"] } },
    #{ `if`: #{ `properties`: #{ role: #{ `const`: "processor" } }, `required`: #["role"] },
       `then`: #{ `properties`: #{ controller: #{ `type`: "array", `minItems`: 1, `items`: #{ `$ref`: "NonBlankText.json" } } }, `required`: #["processor"], `not`: #{ `required`: #["joint_controllers"] } } }
  ]
)
model ProcessingActivity {
  role: ProcessingRole;
  controller: NonBlankText | NonBlankText[];
  @minItems(1) home_regions: RegionCode[];
  processor?: NonBlankText;
  @minItems(1) joint_controllers?: NonBlankText[];
  representative?: NonBlankText;
  dpo_contact?: NonBlankText;
  @minItems(1) purposes?: NonBlankText[];
  @minItems(1) data_subject_categories?: NonBlankText[];
  retention?: NonBlankText;
  ...Record<never>;
}

/** A non-whitespace authored DPIA section; no assessment is inferred. */
@minLength(1)
@pattern("\\S")
scalar DpiaText extends string;

/** Frontmatter identity for a person-authored data protection impact assessment. */
model DpiaFrontmatter {
  id: NonBlankText;
  title: NonBlankText;
  type: "dpia";
  risks: DpiaText;
  measures: DpiaText;
  dpo_advice: DpiaText;
  sign_off: DpiaText;
  relationships?: {
    target: SemanticId;
    type: "assesses" | "scopes";
    cardinality?: string;
    ...Record<never>;
  }[];
  ...Record<never>;
}

/** The authored content of a DPIA. */
model Dpia {
  id: NonBlankText;
  title: NonBlankText;
  type: "dpia";
  relationships?: unknown[];
  risks: DpiaText;
  measures: DpiaText;
  dpo_advice: DpiaText;
  sign_off: DpiaText;
  ...Record<never>;
}

/** Frontmatter contract for the vulnerability-management plan artifact. */
model VulnerabilityManagementPlanFrontmatter {
  id: NonBlankText;
  title: NonBlankText;
  type: "vulnerability_management_plan";
  relationships?: {
    @pattern("^ix://") target: string;
    type: "references";
    cardinality?: string;
    ...Record<never>;
  }[];
  ...Record<never>;
}

/** The extracted, authored sections of a vulnerability-management plan. */
model VulnerabilityManagementPlan {
  id: NonBlankText;
  title: NonBlankText;
  type: "vulnerability_management_plan";
  @minLength(1) scope: string;
  @minLength(1) intake_and_acknowledgement: string;
  @minLength(1) assessment: string;
  @minLength(1) coordination_and_disclosure: string;
  @minLength(1) corrective_action_and_release: string;
  @minLength(1) communication: string;
  ...Record<never>;
}

// ---------------------------------------------------------------------------
// Support records
// ---------------------------------------------------------------------------

/**
 * One clause of one clause set that a control answers. `set` is the clause set
 * key `authority/id@version`; `clause` is the clause id inside it. Both are
 * printable ASCII, so the character limits are the byte limits. No other
 * property is admitted, so a mapping can carry no text of a standard.
 */
model ControlMapping {
  @pattern("^[!-.0-?A-~]{1,64}/[!-.0-?A-~]{1,64}@[!-.0-?A-~]{1,64}$") set: string;
  @pattern("^[!-~]{1,64}$") clause: string;
  ...Record<never>;
}

/** One exchange of an authentication flow, as a human-facing summary. */
model FlowStep {
  name: Identifier;
  actor: Identifier;
  doc?: string;
  ...Record<never>;
}

/** One reviewer-stated anomaly of a component. */
model Anomaly {
  @minLength(1) statement: string;
  source_ref?: SemanticId;
  origin?: AnomalyOrigin;
  ...Record<never>;
}

/** A `minLength: 1` constraint carried by the statement field. */
model StatementMinLengthConstraint {
  kind: "MinLengthConstraint";
  value: {
    keyword: ConstraintKeyword.minLength;
    value: 1;
  };
}

/** One person-authored VEX statement about an advisory and a SOUP component. */
@extension(
  "allOf",
  #[
    #{
      `if`: #{ properties: #{ status: #{ `const`: "not_affected" } }, required: #["status"] },
      `then`: #{ required: #["justification"] }
    },
    #{
      `if`: #{ properties: #{ status: #{ `const`: "affected" } }, required: #["status"] },
      `then`: #{ required: #["action_statement"] }
    }
  ]
)
model VexStatement {
  advisory: NonBlankText;
  status: VexStatus;
  @pattern("\\S") assessed_by: string;
  @pattern("^([0-9]{4}-(0[13578]|1[02])-(0[1-9]|[12][0-9]|3[01])|[0-9]{4}-(0[469]|11)-(0[1-9]|[12][0-9]|30)|[0-9]{4}-02-(0[1-9]|1[0-9]|2[0-8])|([0-9]{2}(0[48]|[2468][048]|[13579][26])|([02468][048]|[13579][26])00)-02-29)$") assessed_at: string;
  justification?: VexJustification;
  @pattern("\\S") action_statement?: string;
  impact_statement?: string;
  evidence_refs?: SemanticId[];
  ...Record<never>;
}

// ---------------------------------------------------------------------------
// Open marker models
//
// Each is a `@contains` predicate only, and is deliberately open so it matches
// any FieldDecl with the named shape.
// ---------------------------------------------------------------------------

/** A `FieldDecl` flagged as identity. */
model IdentityField {
  identity: true;
}

/**
 * A `FieldDecl` carrying a literal default. Used only as a negative predicate:
 * a declaration of secret material never carries the material (FR-006).
 */
model DefaultedField {
  `default`: DefaultDecl;
}

/** A `TypeRef` whose target is the kernel `Timestamp` scalar. */
model OccurrenceTypeRef {
  target: {
    kind: "KernelScalar";
    value: KernelScalar.Timestamp;
  };
}

/** A `FieldDecl` whose type targets `Timestamp` — the occurrence time an audit event declaration must carry. */
model OccurrenceField {
  type: OccurrenceTypeRef;
}

/** A `FieldDecl` named `purl`. */
model PurlField {
  name: "purl";
}

/** A `FieldDecl` named `statement`, typed as String and constrained to minLength 1. */
model AnomalyStatementField {
  name: "statement";
  type: {
    target: {
      kind: "KernelScalar";
      value: KernelScalar.String;
    };
  };
  @contains(StatementMinLengthConstraint)
  constraints: ConstraintDecl[];
}

/** A `FieldDecl` named `stride_category`. */
model StrideCategoryField {
  name: "stride_category";
}

/** A `FieldDecl` named `severity`. */
model SeverityField {
  name: "severity";
}

/** A `FieldDecl` named `likelihood`. */
model LikelihoodField {
  name: "likelihood";
}

/** A `FieldDecl` named `impact`. */
model ImpactField {
  name: "impact";
}

/** A `FieldDecl` named `status`. */
model StatusField {
  name: "status";
}

/** A `FieldDecl` named `level`. */
model LevelField {
  name: "level";
}

/** A `FieldDecl` named `trust_level`. */
model TrustLevelField {
  name: "trust_level";
}

/** A `FieldDecl` named `effectiveness`. */
model EffectivenessField {
  name: "effectiveness";
}

// ---------------------------------------------------------------------------
// Catalogued identities
// ---------------------------------------------------------------------------

/** A thing worth protecting. */
@extension(
  "allOf",
  #[
    #{ properties: #{ fields: #{ items: #{ not: #{ `$ref`: "DefaultedField.json" } } } } },
    #{
      properties: #{
        operations: #{
          items: #{ properties: #{ params: #{ items: #{ not: #{ `$ref`: "DefaultedField.json" } } } } },
        },
      },
    }
  ]
)
model Asset {
  @minItems(1)
  @contains(IdentityField)
  fields: FieldDecl[];

  relations?: RelationDecl[];
  clauses?: ClauseRef[];
  operations?: OperationDecl[];
  classification?: ConfidentialityLevel;
  owner?: SemanticId;
  inventory_record?: SemanticId;
  tenant?: NonBlankText;
  ...Record<never>;
}

model AssetFrontmatter {
  tenant?: NonBlankText;
  inventory_record?: SemanticId;
  ...Record<unknown>;
}

/** A named bundle of grants. `operations` is forbidden by the seal: a role is a grant set, not behaviour. */
@extension(
  "allOf",
  #[
    #{ properties: #{ fields: #{ items: #{ not: #{ `$ref`: "DefaultedField.json" } } } } }
  ]
)
model Role {
  @minItems(1)
  @contains(IdentityField)
  fields: FieldDecl[];

  relations?: RelationDecl[];
  clauses?: ClauseRef[];
  grants?: SemanticId[];
  relationships?: unknown[];
  ...Record<never>;
}

/** One scoped action on one resource. The typed form points to an asset. */
@extension(
  "allOf",
  #[
    #{ properties: #{ fields: #{ items: #{ not: #{ `$ref`: "DefaultedField.json" } } } } },
    #{
      `if`: #{
        required: #["relationships"],
        properties: #{
          relationships: #{
            contains: #{ required: #["type"], properties: #{ `type`: #{ `const`: "acts_on" } } },
          },
        },
      },
      then: #{
        required: #["tenant", "verb"],
        not: #{ required: #["resource"] },
        properties: #{
          relationships: #{
            contains: #{
              required: #["type", "target"],
              properties: #{ `type`: #{ `const`: "acts_on" }, target: #{ `type`: "string" } },
            },
            maxContains: 1,
          },
        },
      },
    },
  ]
)
model Permission {
  @minItems(1)
  @contains(IdentityField)
  fields: FieldDecl[];

  clauses?: ClauseRef[];
  resource?: SemanticId;
  verb?: Identifier;
  tenant?: NonBlankText;
  relationships?: unknown[];
  ...Record<never>;
}

@extension("anyOf", #[
  #{ required: #["resource"] },
  #{
    required: #["relationships"],
    properties: #{ relationships: #{
      contains: #{ required: #["type"], properties: #{ `type`: #{ `const`: "acts_on" } } },
    } },
  },
])
model PermissionFrontmatter {
  verb: Identifier;
  tenant?: NonBlankText;
  resource?: SemanticId;
  relationships?: unknown[];
  ...Record<unknown>;
}

/** Explicit trace ids for one exact authorization-analysis environment. */
@extension("oneOf", #[
  #{
    required: #["role_id", "asset_id", "verb"],
    not: #{ anyOf: #[#{ required: #["principal_type"] }, #{ required: #["action"] }, #{ required: #["resource_type"] }] },
  },
  #{
    required: #["principal_type", "action", "resource_type"],
    not: #{ anyOf: #[#{ required: #["role_id"] }, #{ required: #["asset_id"] }, #{ required: #["verb"] }] },
  },
])
model AuthorizationPolicyTraceBinding {
  role_id?: NonWhitespaceText;
  asset_id?: NonWhitespaceText;
  verb?: NonWhitespaceText;
  principal_type?: CedarEntityTypeName;
  action?: CedarEntityUid;
  resource_type?: CedarEntityTypeName;
  @minItems(1) @uniqueItems trace_ids: NonWhitespaceText[];
  ...Record<never>;
}

/** Optional authored mappings from Security ids and verbs to Cedar names. */
@extension("allOf", #[
  #{ properties: #{ roles: #{ propertyNames: #{ pattern: "^[A-Za-z0-9][A-Za-z0-9._:-]*$" } } } },
  #{ properties: #{ resources: #{ propertyNames: #{ pattern: "^[A-Za-z0-9][A-Za-z0-9._:-]*$" } } } },
  #{ properties: #{ actions: #{ propertyNames: #{ pattern: "^[A-Za-z0-9][A-Za-z0-9._:-]*$" } } } },
])
model CedarEntityMapping {
  principal_type: CedarEntityTypeName;
  @extension("type", "object")
  @extension("additionalProperties", CedarEntityUid)
  roles: unknown;
  @extension("type", "object")
  @extension("additionalProperties", CedarEntityTypeName)
  resources: unknown;
  @extension("type", "object")
  @extension("additionalProperties", CedarEntityUid)
  actions: unknown;
  ...Record<never>;
}

/** A link from an authorization policy to a governed or referenced object. */
model AuthorizationPolicyRelationship {
  type: "governs" | "references";
  target: SemanticId;
  ...Record<never>;
}

/** One referenced Cedar policy, with explicitly authored question trace bindings. */
model AuthorizationPolicy {
  policy_language: "cedar";
  policy_file: RelativePolicySourcePath;
  schema_file: RelativeSchemaSourcePath;
  cedar_entities?: CedarEntityMapping;
  @minItems(1) question_trace_bindings?: AuthorizationPolicyTraceBinding[];
  relationships?: AuthorizationPolicyRelationship[];
  ...Record<never>;
}

model AuthorizationPolicyFrontmatter {
  id: NonBlankText;
  title: NonBlankText;
  type: "authorization_policy";
  object: "authorization_policy";
  policy_language: "cedar";
  policy_file: RelativePolicySourcePath;
  schema_file: RelativeSchemaSourcePath;
  cedar_entities?: CedarEntityMapping;
  @minItems(1) question_trace_bindings?: AuthorizationPolicyTraceBinding[];
  relationships?: AuthorizationPolicyRelationship[];
  ...Record<unknown>;
}

@pattern("^(?!/)(?![A-Za-z]:)(?!.*\\\\)(?!.*(?:^|/)\\.{1,2}(?:/|$))[^/]+(?:/[^/]+)*\\.cedar$")
scalar RelativePolicySourcePath extends NonBlankText;

@pattern("^(?!/)(?![A-Za-z]:)(?!.*\\\\)(?!.*(?:^|/)\\.{1,2}(?:/|$))[^/]+(?:/[^/]+)*\\.cedarschema(?:\\.json)?$")
scalar RelativeSchemaSourcePath extends NonBlankText;

@pattern(".*\\S.*")
scalar NonWhitespaceText extends string;

@pattern("^[A-Za-z_][A-Za-z0-9_]*(::[A-Za-z_][A-Za-z0-9_]*)*$")
scalar CedarEntityTypeName extends NonWhitespaceText;

@pattern("^[A-Za-z_][A-Za-z0-9_]*(::[A-Za-z_][A-Za-z0-9_]*)*::\"([^\"\\\\]|\\\\.)*\"$")
scalar CedarEntityUid extends NonWhitespaceText;

/** A named permission boundary on a grant. `operations` and `relations` are forbidden by the seal. */
@extension(
  "allOf",
  #[
    #{ properties: #{ fields: #{ items: #{ not: #{ `$ref`: "DefaultedField.json" } } } } }
  ]
)
model Scope {
  @minItems(1)
  @contains(IdentityField)
  fields: FieldDecl[];

  clauses?: ClauseRef[];
  includes?: SemanticId[];
  ...Record<never>;
}

/** An authentication factor a principal can present. Carries no defaulted field. */
@extension(
  "allOf",
  #[
    #{ properties: #{ fields: #{ items: #{ not: #{ `$ref`: "DefaultedField.json" } } } } },
    #{
      properties: #{
        operations: #{
          items: #{ properties: #{ params: #{ items: #{ not: #{ `$ref`: "DefaultedField.json" } } } } },
        },
      },
    }
  ]
)
model MfaMethod {
  @minItems(1)
  @contains(IdentityField)
  fields: FieldDecl[];

  clauses?: ClauseRef[];
  operations?: OperationDecl[];
  factor_kind?: MfaFactorKind;
  @minLength(1)
  kind?: string;
  ...Record<never>;
}

// ---------------------------------------------------------------------------
// Assessments
// ---------------------------------------------------------------------------

/** An adversary capability against this system. `operations` is forbidden by the seal. */
@extension(
  "allOf",
  #[
    #{ properties: #{ fields: #{ contains: #{ `$ref`: "StrideCategoryField.json" } } } },
    #{ properties: #{ fields: #{ items: #{ not: #{ `$ref`: "DefaultedField.json" } } } } }
  ]
)
model Threat {
  @minItems(1)
  @contains(IdentityField)
  fields: FieldDecl[];

  clauses?: ClauseRef[];
  relations?: RelationDecl[];
  stride_category?: StrideCategory;
  @minLength(1)
  vector?: string;
  exploits?: SemanticId[];
  ...Record<never>;
}

/** A weakness an implementation carries. `operations` is forbidden by the seal. */
@extension(
  "allOf",
  #[
    #{
      `if`: #{ properties: #{ disposition: #{} }, required: #["disposition"] },
      `then`: #{ required: #["disposition_by"] }
    },
    #{ properties: #{ fields: #{ contains: #{ `$ref`: "SeverityField.json" } } } },
    #{ properties: #{ fields: #{ items: #{ not: #{ `$ref`: "DefaultedField.json" } } } } }
  ]
)
model Vulnerability {
  @minItems(1)
  @contains(IdentityField)
  fields: FieldDecl[];

  clauses?: ClauseRef[];
  relations?: RelationDecl[];
  severity?: Severity;
  cve_id?: string;
  affects?: SemanticId[];
  status?: VulnerabilityStatus;
  @pattern("\\S") disposition?: string;
  @pattern("\\S") disposition_by?: string;
  @pattern("^([0-9]{4}-(0[13578]|1[02])-(0[1-9]|[12][0-9]|3[01])|[0-9]{4}-(0[469]|11)-(0[1-9]|[12][0-9]|30)|[0-9]{4}-02-(0[1-9]|1[0-9]|2[0-8])|([0-9]{2}(0[48]|[2468][048]|[13579][26])|([02468][048]|[13579][26])00)-02-29)$") discovered_at?: string;
  @pattern("^([0-9]{4}-(0[13578]|1[02])-(0[1-9]|[12][0-9]|3[01])|[0-9]{4}-(0[469]|11)-(0[1-9]|[12][0-9]|30)|[0-9]{4}-02-(0[1-9]|1[0-9]|2[0-8])|([0-9]{2}(0[48]|[2468][048]|[13579][26])|([02468][048]|[13579][26])00)-02-29)$") disclosed_at?: string;
  @pattern("^([0-9]{4}-(0[13578]|1[02])-(0[1-9]|[12][0-9]|3[01])|[0-9]{4}-(0[469]|11)-(0[1-9]|[12][0-9]|30)|[0-9]{4}-02-(0[1-9]|1[0-9]|2[0-8])|([0-9]{2}(0[48]|[2468][048]|[13579][26])|([02468][048]|[13579][26])00)-02-29)$") fixed_at?: string;
  ...Record<never>;
}

/** An addressable anomaly record; distinct from a SOUP-embedded Anomaly. */
@extension(
  "allOf",
  #[
    #{ properties: #{ fields: #{ contains: #{ `$ref`: "AnomalyStatementField.json" } } } },
    #{ properties: #{ fields: #{ items: #{ not: #{ `$ref`: "DefaultedField.json" } } } } }
  ]
)
model AnomalyRecord {
  @minItems(1)
  @contains(IdentityField)
  fields: FieldDecl[];

  clauses?: ClauseRef[];
  relations?: RelationDecl[];
  source_ref?: SemanticId;
  origin?: AnomalyOrigin;
  ...Record<never>;
}

/** A scored exposure. Both axes are stated as rows, never inferred. */
@extension(
  "allOf",
  #[
    #{ properties: #{ fields: #{ contains: #{ `$ref`: "LikelihoodField.json" } } } },
    #{ properties: #{ fields: #{ contains: #{ `$ref`: "ImpactField.json" } } } },
    #{ properties: #{ fields: #{ items: #{ not: #{ `$ref`: "DefaultedField.json" } } } } },
    #{
      `if`: #{ properties: #{ decision: #{ `enum`: #["accepted", "not_accepted"] } } },
      `then`: #{ required: #["decided_by"] }
    },
    #{
      `if`: #{ properties: #{ decision: #{ `const`: "undecided" } } },
      `then`: #{ not: #{ required: #["decided_by"] } }
    }
  ]
)
model Risk {
  @minItems(1)
  @contains(IdentityField)
  fields: FieldDecl[];

  clauses?: ClauseRef[];
  relations?: RelationDecl[];
  likelihood?: Likelihood;
  impact?: Impact;
  arises_from?: SemanticId[];
  decision: RiskDecision;
  @minLength(1) decided_by?: string;
  ...Record<never>;
}

/**
 * A scoped threat analysis a person wrote. `scopes` and `considers` are edges
 * authored in the document's relationships, not members here. There is no
 * default for `method` or `reviewed_by`.
 */
@extension(
  "allOf",
  #[
    #{ properties: #{ fields: #{ items: #{ not: #{ `$ref`: "DefaultedField.json" } } } } }
  ]
)
model ThreatModel {
  @minItems(1)
  @contains(IdentityField)
  fields: FieldDecl[];

  clauses?: ClauseRef[];
  relations?: RelationDecl[];
  method: ThreatModelMethod;
  @minLength(1) reviewed_by: string;
  ...Record<never>;
}

/** One audit observation. `operations` is forbidden by the seal. */
@extension(
  "allOf",
  #[
    #{ properties: #{ fields: #{ contains: #{ `$ref`: "StatusField.json" } } } },
    #{ properties: #{ fields: #{ items: #{ not: #{ `$ref`: "DefaultedField.json" } } } } }
  ]
)
model AuditFinding {
  @minItems(1)
  @contains(IdentityField)
  fields: FieldDecl[];

  clauses?: ClauseRef[];
  relations?: RelationDecl[];
  status?: FindingStatus;
  traces_to?: SemanticId[];
  ...Record<never>;
}

/** A handling class for data. `operations` and `relations` are forbidden by the seal. */
@extension(
  "allOf",
  #[
    #{ properties: #{ fields: #{ contains: #{ `$ref`: "LevelField.json" } } } },
    #{ properties: #{ fields: #{ items: #{ not: #{ `$ref`: "DefaultedField.json" } } } } }
  ]
)
model DataClassification {
  @minItems(1)
  @contains(IdentityField)
  fields: FieldDecl[];

  clauses?: ClauseRef[];
  level?: ConfidentialityLevel;

  @minItems(1)
  @uniqueItems
  regulatedCategories?: RegulatedDataCategory[];

  @minItems(1)
  @uniqueItems
  characteristics?: ClassificationCharacteristic[];

  values?: EnumValue[];
  ...Record<never>;
}

/** The reachable surface an attacker can address. `operations` is forbidden by the seal. */
@extension(
  "allOf",
  #[
    #{ properties: #{ fields: #{ items: #{ not: #{ `$ref`: "DefaultedField.json" } } } } }
  ]
)
model AttackSurface {
  @minItems(1)
  @contains(IdentityField)
  fields: FieldDecl[];

  clauses?: ClauseRef[];
  relations?: RelationDecl[];
  exposes?: SemanticId[];
  ...Record<never>;
}

/**
 * A zone edge. `clauses` is required: a boundary that admits every crossing is
 * not a boundary. `operations` is forbidden by the seal.
 */
@extension(
  "allOf",
  #[
    #{ properties: #{ fields: #{ contains: #{ `$ref`: "TrustLevelField.json" } } } },
    #{ properties: #{ fields: #{ items: #{ not: #{ `$ref`: "DefaultedField.json" } } } } }
  ]
)
model TrustBoundary {
  @minItems(1)
  @contains(IdentityField)
  fields: FieldDecl[];

  @minItems(1)
  clauses: ClauseRef[];

  relations?: RelationDecl[];
  trust_level?: TrustLevel;
  ...Record<never>;
}

// ---------------------------------------------------------------------------
// Sensitive material references
//
// Each admits 0 defaulted fields: the declaration names where the material
// lives and never carries it (FR-006). `relations` is forbidden by the seal.
// ---------------------------------------------------------------------------

/** A confidential value kept out of code. */
@extension(
  "allOf",
  #[
    #{ properties: #{ fields: #{ items: #{ not: #{ `$ref`: "DefaultedField.json" } } } } },
    #{
      properties: #{
        operations: #{
          items: #{ properties: #{ params: #{ items: #{ not: #{ `$ref`: "DefaultedField.json" } } } } },
        },
      },
    }
  ]
)
model Secret {
  @minItems(1)
  @contains(IdentityField)
  fields: FieldDecl[];

  clauses?: ClauseRef[];
  operations?: OperationDecl[];
  lifecycle?: SecretLifecycle;
  material_ref?: SemanticId;
  custodian?: SemanticId;
  classification?: ConfidentialityLevel;
  ...Record<never>;
}

/** A cryptographic key. */
@extension(
  "allOf",
  #[
    #{ properties: #{ fields: #{ items: #{ not: #{ `$ref`: "DefaultedField.json" } } } } },
    #{
      properties: #{
        operations: #{
          items: #{ properties: #{ params: #{ items: #{ not: #{ `$ref`: "DefaultedField.json" } } } } },
        },
      },
    }
  ]
)
model EncryptionKey {
  @minItems(1)
  @contains(IdentityField)
  fields: FieldDecl[];

  clauses?: ClauseRef[];
  operations?: OperationDecl[];
  lifecycle?: SecretLifecycle;
  material_ref?: SemanticId;
  custodian?: SemanticId;
  algorithm?: Identifier;
  @pattern("^P((\\d+Y(\\d+M)?(\\d+D)?|\\d+M(\\d+D)?|\\d+D|\\d+W)(T(\\d+H(\\d+M)?(\\d+S)?|\\d+M(\\d+S)?|\\d+S))?|T(\\d+H(\\d+M)?(\\d+S)?|\\d+M(\\d+S)?|\\d+S))$")
  rotation?: string;
  ...Record<never>;
}

/** One assertion carried in a token. `operations` is forbidden by the seal. */
@extension(
  "allOf",
  #[
    #{ properties: #{ fields: #{ items: #{ not: #{ `$ref`: "DefaultedField.json" } } } } }
  ]
)
model JwtClaim {
  @minItems(1)
  @contains(IdentityField)
  fields: FieldDecl[];

  clauses?: ClauseRef[];
  classification?: ConfidentialityLevel;
  issuer?: SemanticId;
  ...Record<never>;
}

/** A single-use anti-forgery token. `operations` is forbidden by the seal. */
@extension(
  "allOf",
  #[
    #{ properties: #{ fields: #{ items: #{ not: #{ `$ref`: "DefaultedField.json" } } } } }
  ]
)
model CsrfToken {
  @minItems(1)
  @contains(IdentityField)
  fields: FieldDecl[];

  clauses?: ClauseRef[];
  binds?: SemanticId;
  @pattern("^P((\\d+Y(\\d+M)?(\\d+D)?|\\d+M(\\d+D)?|\\d+D|\\d+W)(T(\\d+H(\\d+M)?(\\d+S)?|\\d+M(\\d+S)?|\\d+S))?|T(\\d+H(\\d+M)?(\\d+S)?|\\d+M(\\d+S)?|\\d+S))$")
  rotation_window?: string;
  ...Record<never>;
}

// ---------------------------------------------------------------------------
// Governing rules
//
// Each requires at least one clause: a rule that constrains nothing is prose.
// ---------------------------------------------------------------------------

/** A declarative rule governing access or behaviour. `operations` is forbidden by the seal. */
@extension(
  "allOf",
  #[
    #{ properties: #{ fields: #{ items: #{ not: #{ `$ref`: "DefaultedField.json" } } } } }
  ]
)
model Policy {
  @minItems(1)
  clauses: ClauseRef[];

  fields?: FieldDecl[];
  relations?: RelationDecl[];
  governs?: SemanticId[];
  ...Record<never>;
}

/**
 * A mechanism that reduces an exposure. Effectiveness is always stated as a
 * row and never inferred. `relations` is forbidden by the seal.
 */
@extension(
  "allOf",
  #[
    #{ properties: #{ fields: #{ items: #{ not: #{ `$ref`: "DefaultedField.json" } } } } },
    #{
      properties: #{
        operations: #{
          items: #{ properties: #{ params: #{ items: #{ not: #{ `$ref`: "DefaultedField.json" } } } } },
        },
      },
    }
  ]
)
model Control {
  @minItems(1)
  clauses: ClauseRef[];

  @minItems(1)
  @contains(EffectivenessField)
  fields: FieldDecl[];

  operations?: OperationDecl[];
  effectiveness?: ControlEffectiveness;
  @minItems(1)
  @uniqueItems
  safeguards?: Safeguard[];
  option_type?: ControlOptionType;
  @minItems(1)
  @uniqueItems
  verification_evidence_refs?: SemanticId[];
  mitigates?: SemanticId[];
  mappings?: ControlMapping[];
  ...Record<never>;
}

/** The rules a password must satisfy. `operations` and `relations` are forbidden by the seal. */
@extension(
  "allOf",
  #[
    #{ properties: #{ fields: #{ items: #{ not: #{ `$ref`: "DefaultedField.json" } } } } }
  ]
)
model PasswordPolicy {
  @minItems(1)
  clauses: ClauseRef[];

  fields?: FieldDecl[];
  ...Record<never>;
}

/** The cross-origin rules a surface enforces. `operations` and `relations` are forbidden by the seal. */
@extension(
  "allOf",
  #[
    #{ properties: #{ fields: #{ items: #{ not: #{ `$ref`: "DefaultedField.json" } } } } }
  ]
)
model CorsPolicy {
  @minItems(1)
  clauses: ClauseRef[];

  fields?: FieldDecl[];
  allowed_origins?: string[];
  ...Record<never>;
}

/** The rules a session obeys. `operations` and `relations` are forbidden by the seal. */
@extension(
  "allOf",
  #[
    #{ properties: #{ fields: #{ items: #{ not: #{ `$ref`: "DefaultedField.json" } } } } }
  ]
)
model SessionConfig {
  @minItems(1)
  clauses: ClauseRef[];

  fields?: FieldDecl[];
  binds_flow?: SemanticId;
  ...Record<never>;
}

// ---------------------------------------------------------------------------
// Behaviour and occurrence declarations
// ---------------------------------------------------------------------------

/**
 * An authentication or authorization exchange. A flow is its exchanges, so
 * `operations` is required. `relations` is forbidden by the seal, and no field
 * carries a default: a flow never embeds a credential.
 */
@extension(
  "allOf",
  #[
    #{ properties: #{ fields: #{ items: #{ not: #{ `$ref`: "DefaultedField.json" } } } } },
    #{
      properties: #{
        operations: #{
          items: #{ properties: #{ params: #{ items: #{ not: #{ `$ref`: "DefaultedField.json" } } } } },
        },
      },
    }
  ]
)
model AuthFlow {
  @minItems(1)
  operations: OperationDecl[];

  fields?: FieldDecl[];
  clauses?: ClauseRef[];
  steps?: FlowStep[];
  ...Record<never>;
}

/**
 * An auditable event declaration.
 *
 * The declared shape carries no identity field: occurrence identity belongs to
 * the runtime record, not the declaration. It must carry at least one
 * occurrence field (a `Timestamp`), and no field carries a default — an audit
 * declaration that pins a literal payload value is carrying the record rather
 * than declaring it. `operations` and `relations` are forbidden by the seal.
 */
@extension(
  "allOf",
  #[
    #{ properties: #{ fields: #{ items: #{ not: #{ `$ref`: "IdentityField.json" } } } } },
    #{ properties: #{ fields: #{ items: #{ not: #{ `$ref`: "DefaultedField.json" } } } } }
  ]
)
model AuditEvent {
  @minItems(1)
  @contains(OccurrenceField)
  fields: FieldDecl[];

  clauses?: ClauseRef[];
  source?: SemanticId;
  @pattern("\\S")
  retention?: NonBlankText;
  records_access?: AuditEventRecordsAccess;
  records_sink?: AuditEventRecordsSink;
  relationships?: unknown[];
  ...Record<never>;
}

/**
 * A recorded integrity check over a component revision. `change_ref` identifies
 * the change under review and `source_ref` identifies the published source of
 * the expected digest. The record states both digests and the check result;
 * readers require `outcome` to be `matched` exactly when the two digest values
 * are equal. This model records evidence only and makes no trust or acceptance
 * decision.
 */
model IntegrityCheck {
  @pattern("\\S") change_ref: string;
  method: "published_sha256";
  @pattern("\\S") source_ref: string;
  @pattern("^[a-f0-9]{64}$") expected_digest: string;
  @pattern("^[a-f0-9]{64}$") observed_digest: string;
  outcome: "matched" | "mismatched";
  ...Record<never>;
}

/**
 * A reviewed third-party component (SOUP), identified by its purl, which the
 * declaration states as a `purl` field row. Every value
 * is an SBOM-stated fact, a reviewer statement or a pointer to a person-owned
 * disposition; nothing is computed. `license` and `license_fact_ref` are
 * mutually exclusive, and `end_of_support` is a calendar date or `unknown`. The
 * seal refuses `digest`, finding text, advisory keys and an embedded decision.
 * `operations`, `relations` and `clauses` are forbidden by the seal.
 */
@extension(
  "allOf",
  #[
    #{ properties: #{ fields: #{ contains: #{ `$ref`: "PurlField.json" } } } },
    #{ properties: #{ fields: #{ items: #{ not: #{ `$ref`: "DefaultedField.json" } } } } },
    #{ not: #{ required: #["license", "license_fact_ref"] } }
  ]
)
model SoupRecord {
  @minItems(1)
  @contains(IdentityField)
  fields: FieldDecl[];

  @minLength(1) purl?: string;
  name?: string;
  version?: string;
  supplier?: string;
  license?: string;
  license_fact_ref?: SemanticId;
  finding_refs?: SemanticId[];
  inventory_ref?: SemanticId;
  serves?: SemanticId[];
  known_anomalies?: Anomaly[];
  support_status?: SoupSupportStatus;
  @pattern("^(unknown|[0-9]{4}-(0[13578]|1[02])-(0[1-9]|[12][0-9]|3[01])|[0-9]{4}-(0[469]|11)-(0[1-9]|[12][0-9]|30)|[0-9]{4}-02-(0[1-9]|1[0-9]|2[0-8])|([0-9]{2}(0[48]|[2468][048]|[13579][26])|([02468][048]|[13579][26])00)-02-29)$") end_of_support?: string;
  @pattern("\\S") disposition_clause?: string;
  vex_statements?: VexStatement[];
  /** Historical published digest checks; absence and an empty list mean no check is recorded. */
  integrity_checks?: IntegrityCheck[];
  ...Record<never>;
}

/**
 * A declaration that one clause is outside the component and records the
 * proposed disposition metadata. The disposition and approval reference are
 * not approval; a separate Quoin attestation supplies human authorization.
 */
// Seal the root so Quire can admit shared artifact metadata in its private
// validation view without changing the published declaration schema.
@extension("additionalProperties", false)
@extension("if", #{ properties: #{ decision: #{ `const`: "temporary_exception" } } })
@extension("then", #{ required: #["expires_at"] })
@extension("else", #{ not: #{ required: #["expires_at"] } })
model ScopeExclusion {
  @pattern("^[!-.0-?A-~]{1,64}/[!-.0-?A-~]{1,64}@[!-.0-?A-~]{1,64}$") set: string;
  @pattern("^[!-~]{1,64}$") clause: string;
  responsible: SemanticId;
  @pattern("\\S") rationale: string;
  @pattern("^(delegated|accepted_risk|temporary_exception)$") decision: string;
  decision_owner: SemanticId;
  @pattern("\\S") approval_ref: string;
  @pattern("^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T([01][0-9]|2[0-3]):[0-5][0-9]:([0-5][0-9]|60)(\\.[0-9]+)?(Z|[+-]([01][0-9]|2[0-3]):[0-5][0-9])$")
  @format("date-time") expires_at?: string;
}

/** A delegated disposition does not carry an expiry. */
model ScopeExclusionDelegated extends ScopeExclusion {
  decision: "delegated";
  expires_at?: never;
  ...Record<never>;
}

/** An accepted risk disposition without an expiry. */
model ScopeExclusionAcceptedRisk extends ScopeExclusion {
  decision: "accepted_risk";
  expires_at?: never;
  ...Record<never>;
}

/** A temporary exception that is bounded by an explicit RFC 3339 expiry. */
model ScopeExclusionTemporaryException extends ScopeExclusion {
  decision: "temporary_exception";
  @pattern("^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T([01][0-9]|2[0-3]):[0-5][0-9]:([0-5][0-9]|60)(\\.[0-9]+)?(Z|[+-]([01][0-9]|2[0-3]):[0-5][0-9])$")
  @format("date-time") expires_at: string;
  ...Record<never>;
}

/**
 * Conditions that narrow when a source-clause reporting obligation applies.
 * These are predicates on person-authored incident facts, not applicability
 * decisions made by this module.
 */
enum ReportingConditionV1 {
  information_not_already_provided,
  fix_or_mitigation_available,
  incident_not_ongoing_at_regular_final_due,
  incident_ongoing_at_regular_final_due,
  new_or_changed_attribute_determined,
}

/** One tagged deadline form in the versioned source-pack reporting contract. */
model ReportingAwareHoursV1 {
  kind: "aware_hours";
  @minValue(1) hours: int32;
  ...Record<never>;
}

model ReportingDeterminationHoursV1 {
  kind: "determination_hours";
  @minValue(1) hours: int32;
  ...Record<never>;
}

model ReportingFixDaysV1 {
  kind: "fix_days";
  @minValue(1) days: int32;
  ...Record<never>;
}

model ReportingInformationDaysV1 {
  kind: "information_days";
  @minValue(1) days: int32;
  ...Record<never>;
}

model ReportingTrustAwareHoursV1 {
  kind: "trust_aware_hours";
  @minValue(1) ordinaryHours: int32;
  @minValue(1) trustHours: int32;
  ...Record<never>;
}

model ReportingAfterNotificationMonthV1 {
  kind: "after_notification_month";
  ...Record<never>;
}

model ReportingHandledMonthV1 {
  kind: "handled_month";
  ...Record<never>;
}

model ReportingOnRequestV1 {
  kind: "on_request";
  ...Record<never>;
}

model ReportingNoDeadlineV1 {
  kind: "no_deadline";
  ...Record<never>;
}

model ReportingCipAttemptNextDayV1 {
  kind: "cip_attempt_next_day";
  ...Record<never>;
}

union ReportingDeadlineV1 {
  awareHours: ReportingAwareHoursV1,
  determinationHours: ReportingDeterminationHoursV1,
  fixDays: ReportingFixDaysV1,
  informationDays: ReportingInformationDaysV1,
  trustAwareHours: ReportingTrustAwareHoursV1,
  afterNotificationMonth: ReportingAfterNotificationMonthV1,
  handledMonth: ReportingHandledMonthV1,
  onRequest: ReportingOnRequestV1,
  noDeadline: ReportingNoDeadlineV1,
  cipAttemptNextDay: ReportingCipAttemptNextDayV1,
}

/**
 * A source-clause reporting rule. The containing pack supplies its exact
 * authority/id/version and the containing clause supplies the stable clause
 * key; this record carries only the regime-specific stage and rule facts.
 */
model ReportingObligationV1 {
  @pattern("\\S") regime: string;
  @pattern("\\S") stage: string;
  deadline: ReportingDeadlineV1;
  @pattern("\\S") recipient: string;
  @minItems(1) contents: NonBlankText[];
  @minItems(1) citations?: NonBlankText[];
  @minItems(1) conditions?: ReportingConditionV1[];
  @pattern("\\S") note?: string;
  ...Record<never>;
}
