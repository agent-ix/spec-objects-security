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

/**
 * Half-open validity interval: start is inclusive; optional end is exclusive.
 * Timestamps require a UTC designator or offset.
 */
model ValidityInterval {
  @format("date-time") start: string;
  @format("date-time") end?: string;
  ...Record<never>;
}

/** Frontmatter keys authored on a control document. */
@extension(
  "allOf",
  #[
    #{
      properties: #{
        relationships: #{
          anyOf: #[
            #{ not: #{ contains: #{ `properties`: #{ `type`: #{ `const`: "owned_by_unit" } }, required: #["type"] } } },
            #{
              contains: #{ `properties`: #{ `type`: #{ `const`: "owned_by_unit" } }, required: #["type"] },
              maxContains: 1,
            },
          ],
        },
      },
    }
  ]
)
model ControlFrontmatter {
  /** Where the control stands. A `rejected` control treats no risk and no threat. */
  status?: unknown;
  /** When the control is in force. Outside it the control treats nothing. */
  validity_interval?: ValidityInterval;
  @minItems(1)
  @uniqueItems
  safeguards?: Safeguard[];
  option_type?: ControlOptionType;
  @minItems(1)
  @uniqueItems
  verification_evidence_refs?: SemanticId[];
  /** The longest time, in days, before the control is verified again. */
  @minValue(1)
  verification_interval_days?: int32;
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
@extension("not", #{ required: #["regulated_categories", "no_regulated_categories"] })
model DataClassificationFrontmatter {
  title: string;
  @minItems(1)
  @uniqueItems
  regulated_categories?: RegulatedDataCategory[];

  /** A person states that no regulated category applies. */
  no_regulated_categories?: true;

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
            // At most one link of each kind: none, or exactly one. The count
            // needs `maxContains`; a validator that does not know it accepts
            // two, and never refuses a record with none or one (FR-006).
            #{
              anyOf: #[
                #{ not: #{ contains: #{ `properties`: #{ `type`: #{ `const`: "reclassifies_from" } }, required: #["type"] } } },
                #{
                  contains: #{ `properties`: #{ `type`: #{ `const`: "reclassifies_from" } }, required: #["type"] },
                  maxContains: 1,
                },
              ],
            },
            #{
              anyOf: #[
                #{ not: #{ contains: #{ `properties`: #{ `type`: #{ `const`: "reclassifies_to" } }, required: #["type"] } } },
                #{
                  contains: #{ `properties`: #{ `type`: #{ `const`: "reclassifies_to" } }, required: #["type"] },
                  maxContains: 1,
                },
              ],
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
  object?: "dpia";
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
  object?: "dpia";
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

/**
 * The semantic record of a vulnerability-management plan: its identity. The six
 * authored sections are prose and are not record keys; the extraction record
 * holds their text.
 */
model VulnerabilityManagementPlan {
  id: NonBlankText;
  title: NonBlankText;
  type: "vulnerability_management_plan";
  ...Record<never>;
}

// ---------------------------------------------------------------------------
// Categorisation, zones and responsibilities (FR-074)
//
// Frontmatter records a person wrote. A fact that is not known is left out, or
// stated as `unknown` where the key is required. Nothing is defaulted.
// ---------------------------------------------------------------------------

/** A calendar day written `YYYY-MM-DD`. */
@pattern("^([0-9]{4}-(0[13578]|1[02])-(0[1-9]|[12][0-9]|3[01])|[0-9]{4}-(0[469]|11)-(0[1-9]|[12][0-9]|30)|[0-9]{4}-02-(0[1-9]|1[0-9]|2[0-8])|([0-9]{2}(0[48]|[2468][048]|[13579][26])|([02468][048]|[13579][26])00)-02-29)$")
scalar RecordDate extends string;

/** Whether an asset is in the scope of a scheme. */
enum ScopeDetermination {
  in_scope,
  out_of_scope,
  `unknown`,
}

/** The impact rating a person gave an asset. `unknown` states that none was given. */
enum ImpactRating {
  high,
  medium,
  low,
  none,
  `unknown`,
}

/** The security level a zone or conduit is meant to meet. */
enum TargetSecurityLevel {
  level_1,
  level_2,
  level_3,
  level_4,
  `unknown`,
}

/** The security role a party holds toward a system. */
enum PartyRole {
  asset_owner,
  service_provider,
  product_supplier,
  `unknown`,
}

/** Whether an asset is in the scope of a scheme, and its impact rating. */
@extension(
  "allOf",
  #[
    #{ `if`: #{ required: #["determination"], properties: #{ determination: #{ `const`: "out_of_scope" } } }, then: #{ properties: #{ impact_rating: #{ `const`: "none" } } } },
    #{ `if`: #{ required: #["determination"], properties: #{ determination: #{ `const`: "unknown" } } }, then: #{ properties: #{ impact_rating: #{ `const`: "unknown" } } } }
  ]
)
model AssetCategorisation {
  id: NonWhitespaceText;
  title: NonWhitespaceText;
  type: "asset_categorisation";
  object?: "asset_categorisation";
  asset: SemanticId;
  determination: ScopeDetermination;
  impact_rating: ImpactRating;
  scheme?: NonWhitespaceText;
  @minItems(1) criteria?: NonWhitespaceText[];
  decided_on?: RecordDate;
  decided_by?: NonWhitespaceText;
  ...Record<never>;
}

/** A group of assets that share one target security level. */
model SecurityZone {
  id: NonWhitespaceText;
  title: NonWhitespaceText;
  type: "security_zone";
  object?: "security_zone";
  target_level: TargetSecurityLevel;
  @minItems(1) @uniqueItems assets?: SemanticId[];
  @minItems(1) @uniqueItems boundaries?: SemanticId[];
  decided_on?: RecordDate;
  decided_by?: NonWhitespaceText;
  ...Record<never>;
}

/** A communication path between zones, with its own target security level. */
model SecurityConduit {
  id: NonWhitespaceText;
  title: NonWhitespaceText;
  type: "security_conduit";
  object?: "security_conduit";
  target_level: TargetSecurityLevel;
  @minItems(1) @uniqueItems zones?: SemanticId[];
  @minItems(1) @uniqueItems connections?: SemanticId[];
  decided_on?: RecordDate;
  decided_by?: NonWhitespaceText;
  ...Record<never>;
}

/** The security role and duties of one party. */
model SecurityResponsibility {
  id: NonWhitespaceText;
  title: NonWhitespaceText;
  type: "security_responsibility";
  object?: "security_responsibility";
  party: NonWhitespaceText;
  party_role: PartyRole;
  @minItems(1) duties?: NonWhitespaceText[];
  @minItems(1) @uniqueItems assets?: SemanticId[];
  decided_on?: RecordDate;
  decided_by?: NonWhitespaceText;
  ...Record<never>;
}

// ---------------------------------------------------------------------------
// Patches and vulnerability assessment (FR-075)
// ---------------------------------------------------------------------------

/** Whether a patch applies to a unit. */
enum PatchApplicability {
  applicable,
  not_applicable,
  `unknown`,
}

/** What was decided for an applicable patch. */
enum PatchAction {
  install,
  mitigate,
  undecided,
}

/** Where patches and advisories for some assets come from. */
model PatchSource {
  id: NonWhitespaceText;
  title: NonWhitespaceText;
  type: "patch_source";
  object?: "patch_source";
  provider: NonWhitespaceText;
  location?: NonWhitespaceText;
  @minItems(1) @uniqueItems assets: SemanticId[];
  ...Record<never>;
}

/** One evaluation of a patch source. */
@extension("not", #{ required: #["found", "nothing_found"] })
@extension("anyOf", #[#{ required: #["found"] }, #{ required: #["nothing_found"] }])
model PatchEvaluation {
  id: NonWhitespaceText;
  title: NonWhitespaceText;
  type: "patch_evaluation";
  object?: "patch_evaluation";
  source: SemanticId;
  evaluated_on: RecordDate;
  evaluated_by: NonWhitespaceText;
  @minItems(1) found?: NonWhitespaceText[];
  nothing_found?: true;
  inventory_as_of?: RecordDate;
  ...Record<never>;
}

/** The decision for one patch and one unit. */
@extension(
  "allOf",
  #[
    #{
      `if`: #{ required: #["applicability"], properties: #{ applicability: #{ `const`: "applicable" } } },
      then: #{ required: #["action"] },
      `else`: #{
        properties: #{
          action: false,
          plan: false,
          plan_dated_on: false,
          completed_on: false,
          completed_by: false,
        },
      },
    },
    #{
      `if`: #{ required: #["applicability"], properties: #{ applicability: #{ `const`: "not_applicable" } } },
      then: #{ properties: #{ responsible: false, due_on: false } }
    },
    #{
      `if`: #{ required: #["action"], properties: #{ action: #{ `const`: "undecided" } } },
      then: #{ properties: #{ completed_on: false } }
    },
    #{ dependentRequired: #{ completed_by: #["completed_on"], plan_dated_on: #["plan"] } }
  ]
)
model PatchDecision {
  id: NonWhitespaceText;
  title: NonWhitespaceText;
  type: "patch_decision";
  object?: "patch_decision";
  patch: NonWhitespaceText;
  unit: SemanticId;
  applicability: PatchApplicability;
  action?: PatchAction;
  evaluation?: SemanticId;
  rationale?: NonWhitespaceText;
  decided_by?: NonWhitespaceText;
  decided_on?: RecordDate;
  responsible?: NonWhitespaceText;
  due_on?: RecordDate;
  plan?: NonWhitespaceText;
  plan_dated_on?: RecordDate;
  completed_on?: RecordDate;
  completed_by?: NonWhitespaceText;
  inventory_as_of?: RecordDate;
  ...Record<never>;
}

/** One entry of the action plan of an assessment. */
model AssessmentAction {
  action: NonWhitespaceText;
  responsible?: NonWhitespaceText;
  due_on?: RecordDate;
  completed_on?: RecordDate;
  record?: SemanticId;
  ...Record<never>;
}

/** One vulnerability assessment and its action plan. */
@extension(
  "allOf",
  #[
    #{ not: #{ required: #["no_findings", "findings"] } },
    #{ not: #{ required: #["no_findings", "vulnerabilities"] } },
    #{
      anyOf: #[
        #{ required: #["findings"] },
        #{ required: #["vulnerabilities"] },
        #{ required: #["no_findings"] },
      ],
    }
  ]
)
model VulnerabilityAssessment {
  id: NonWhitespaceText;
  title: NonWhitespaceText;
  type: "vulnerability_assessment";
  object?: "vulnerability_assessment";
  assessed_on: RecordDate;
  assessed_by: NonWhitespaceText;
  method: NonWhitespaceText;
  @minItems(1) @uniqueItems assets: SemanticId[];
  @minItems(1) @uniqueItems vulnerabilities?: SemanticId[];
  @minItems(1) findings?: NonWhitespaceText[];
  no_findings?: true;
  @minItems(1) actions?: AssessmentAction[];
  inventory_as_of?: RecordDate;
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

/**
 * One Cedar policy, with explicitly authored question trace bindings. It names
 * its policy and schema files, unless `policy_state` says it is planned: then
 * the policy file does not exist yet, and the record names none and binds no
 * question to it.
 */
@extension(
  "allOf",
  #[
    #{
      `if`: #{ properties: #{ policy_state: #{ `const`: "planned" } }, required: #["policy_state"] },
      `then`: #{ properties: #{ policy_file: #{ not: #{} }, question_trace_bindings: #{ not: #{} } } },
      `else`: #{ required: #["policy_file", "schema_file"] }
    }
  ]
)
model AuthorizationPolicy {
  policy_state?: "planned";
  policy_language: "cedar";
  policy_file?: RelativePolicySourcePath;
  schema_file?: RelativeSchemaSourcePath;
  cedar_entities?: CedarEntityMapping;
  @minItems(1) question_trace_bindings?: AuthorizationPolicyTraceBinding[];
  relationships?: AuthorizationPolicyRelationship[];
  ...Record<never>;
}

@extension(
  "allOf",
  #[
    #{
      `if`: #{ properties: #{ policy_state: #{ `const`: "planned" } }, required: #["policy_state"] },
      `then`: #{ properties: #{ policy_file: #{ not: #{} }, question_trace_bindings: #{ not: #{} } } },
      `else`: #{ required: #["policy_file", "schema_file"] }
    }
  ]
)
model AuthorizationPolicyFrontmatter {
  id: NonBlankText;
  title: NonBlankText;
  type: "authorization_policy";
  object: "authorization_policy";
  policy_state?: "planned";
  policy_language: "cedar";
  policy_file?: RelativePolicySourcePath;
  schema_file?: RelativeSchemaSourcePath;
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

/** The verdict a person gives on an audit question (FR-072). */
enum AuditVerdict {
  conforms,
  conforms_in_part,
  minor,
  major,
  cannot_judge,
}

/** One file the author of an audit finding read, and the place within it. */
model EvidenceRead {
  file: NonWhitespaceText;
  place?: NonWhitespaceText;
  ...Record<never>;
}

/** One audit observation. `operations` is forbidden by the seal. */
@extension(
  "allOf",
  #[
    #{ properties: #{ fields: #{ contains: #{ `$ref`: "StatusField.json" } } } },
    #{ properties: #{ fields: #{ items: #{ not: #{ `$ref`: "DefaultedField.json" } } } } },
    #{ dependentRequired: #{ question: #["verdict"], verdict: #["question"] } },
    #{
      `if`: #{ required: #["verdict"], properties: #{ verdict: #{ `not`: #{ `const`: "conforms" } } } },
      then: #{ required: #["missing"] }
    }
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
  question?: NonWhitespaceText;
  verdict?: AuditVerdict;

  @minItems(1)
  evidence_read: EvidenceRead[];

  @minItems(1)
  missing?: NonWhitespaceText[];
  ...Record<never>;
}

/** A handling class for data. `operations` and `relations` are forbidden by the seal. */
@extension(
  "allOf",
  #[
    #{ properties: #{ fields: #{ contains: #{ `$ref`: "LevelField.json" } } } },
    #{ properties: #{ fields: #{ items: #{ not: #{ `$ref`: "DefaultedField.json" } } } } },
    #{ not: #{ required: #["regulatedCategories", "noRegulatedCategories"] } }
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

  /** A person states that no regulated category applies. */
  noRegulatedCategories?: true;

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
  /** The longest time, in days, before the control is verified again. */
  @minValue(1)
  verification_interval_days?: int32;
  /** When the control is in force. Outside it the control treats nothing. */
  validity_interval?: ValidityInterval;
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
 * The supplier's signature that a check verified. `signer` is the name that the
 * key or the person who recorded the check states; the record does not prove
 * that the key belongs to that name. `signature_digest` is the SHA-256 digest of
 * the signature file. `digest_algorithm` is the digest the signature is made
 * over, and `signed_at` the time the signature itself states, if it states one.
 */
model SupplierSignature {
  @pattern("\\S") signer: string;
  @pattern("^([0-9A-F]{40}|[0-9A-F]{64}|SHA256:[A-Za-z0-9+/]{43})$") key_fingerprint: string;
  @pattern("^[a-f0-9]{64}$") signature_digest: string;
  digest_algorithm: "sha224" | "sha256" | "sha384" | "sha512";
  @pattern("^[0-9]{4}-(?:0[1-9]|1[0-2])-(?:0[1-9]|[12][0-9]|3[01])T(?:[01][0-9]|2[0-3]):[0-5][0-9]:(?:[0-5][0-9]|60)Z$")
  signed_at?: string;
  ...Record<never>;
}

/**
 * A recorded integrity check over a component revision. `change_ref` identifies
 * the change under review, `source_ref` the place where the supplier publishes
 * the expected digest or the key, and `observed_digest` the checked file. A
 * `published_sha256` entry states both digests; readers require `outcome` to be
 * `matched` exactly when they are equal. A signature entry names the signer and
 * the key, and exists only for a signature that was verified. This model records
 * evidence only and makes no trust or acceptance decision.
 */
@extension("if", #{ properties: #{ method: #{ `const`: "published_sha256" } } })
@extension("then", #{ required: #["expected_digest"], not: #{ required: #["signature"] } })
@extension("else", #{
  required: #["signature"],
  not: #{ required: #["expected_digest"] },
  properties: #{ outcome: #{ `const`: "matched" } },
  `if`: #{ properties: #{ method: #{ `const`: "ssh_signature" } } },
  `then`: #{ properties: #{ signature: #{
    properties: #{
      key_fingerprint: #{ pattern: "^SHA256:" },
      digest_algorithm: #{ `enum`: #["sha256", "sha512"] }
    },
    not: #{ required: #["signed_at"] }
  } } },
  `else`: #{ properties: #{ signature: #{ properties: #{ key_fingerprint: #{ pattern: "^[0-9A-F]+$" } } } } }
})
model IntegrityCheck {
  @pattern("\\S") change_ref: string;
  method: "published_sha256" | "openpgp_signature" | "ssh_signature";
  @pattern("\\S") source_ref: string;
  @pattern("^[a-f0-9]{64}$") expected_digest?: string;
  @pattern("^[a-f0-9]{64}$") observed_digest: string;
  outcome: "matched" | "mismatched";
  signature?: SupplierSignature;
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
  /** Historical checks of a published digest or a supplier's signature; absence and an empty list mean no check is recorded. */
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
  @pattern("^(delegated|accepted_risk|temporary_exception|not_applicable)$") decision: string;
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

/** The clause does not apply to the component, so there is no expiry. */
model ScopeExclusionNotApplicable extends ScopeExclusion {
  decision: "not_applicable";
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

model ReportingAwareDaysV1 {
  kind: "aware_days";
  @minValue(1) days: int32;
  ...Record<never>;
}

model ReportingDeterminationHoursV1 {
  kind: "determination_hours";
  @minValue(1) hours: int32;
  ...Record<never>;
}

/**
 * Hours after the determination, and not later than `awareHours` after
 * awareness. When the determination is itself later than that limit, only
 * `hours` applies.
 */
model ReportingDeterminationHoursWithinAwarenessV1 {
  kind: "determination_hours_within_awareness";
  @minValue(1) hours: int32;
  @minValue(1) awareHours: int32;
  ...Record<never>;
}

/** Which report of a stage starts a deadline when the stage was reported more than once. */
enum ReportingOccurrenceV1 {
  first,
  latest,
}

/** Hours after the instant at which the report of `stage` was sent. */
model ReportingAfterReportHoursV1 {
  kind: "after_report_hours";
  @pattern("\\S") stage: string;
  occurrence: ReportingOccurrenceV1;
  @minValue(1) hours: int32;
  ...Record<never>;
}

/** Months after the instant at which the report of `stage` was sent. */
model ReportingAfterReportMonthsV1 {
  kind: "after_report_months";
  @pattern("\\S") stage: string;
  occurrence: ReportingOccurrenceV1;
  @minValue(1) months: int32;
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
  awareDays: ReportingAwareDaysV1,
  determinationHours: ReportingDeterminationHoursV1,
  determinationHoursWithinAwareness: ReportingDeterminationHoursWithinAwarenessV1,
  afterReportHours: ReportingAfterReportHoursV1,
  afterReportMonths: ReportingAfterReportMonthsV1,
  fixDays: ReportingFixDaysV1,
  informationDays: ReportingInformationDaysV1,
  trustAwareHours: ReportingTrustAwareHoursV1,
  handledMonth: ReportingHandledMonthV1,
  onRequest: ReportingOnRequestV1,
  noDeadline: ReportingNoDeadlineV1,
  cipAttemptNextDay: ReportingCipAttemptNextDayV1,
}

/**
 * A kind of incident notice that can answer a reporting obligation, with the
 * words of the `Kind` column of an incident notice. An `internal` notice never
 * answers one.
 */
enum ReportingRecipientKindV1 {
  authority,
  regulator,
  customer,
  supplier,
  other,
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
  @minItems(1) @uniqueItems recipientKinds: ReportingRecipientKindV1[];
  @minItems(1) contents: NonBlankText[];
  @minItems(1) citations?: NonBlankText[];
  @minItems(1) conditions?: ReportingConditionV1[];
  @pattern("\\S") note?: string;
  ...Record<never>;
}

// ---------------------------------------------------------------------------
// The scope of a clause pack (FR-065): what a clause set holds of its source,
// what it leaves out, and whether that was compared with the source.
// ---------------------------------------------------------------------------

/** An id of the source, in the spelling the clause pack uses for its clauses. */
@pattern("^[!-~]{1,64}$")
scalar ClauseSourceId extends string;

/** A calendar date, `YYYY-MM-DD`. The pattern accepts a day that the month does not have. */
@pattern("^[0-9]{4}-(?:0[1-9]|1[0-2])-(?:0[1-9]|[12][0-9]|3[01])$")
scalar ClausePackDate extends string;

/**
 * Ids of the source that are no clause of the pack, with one reason for all of
 * them. `heldBy` names the clauses of the pack that hold their content. Source
 * rule: an id is a clause of the pack or is omitted once, never both.
 */
model ClausePackOmissionV1 {
  /** The short form for a reader, for example a range. `ids` has the full list. */
  what: NonWhitespaceText;
  @minItems(1) @uniqueItems ids: ClauseSourceId[];
  reason: NonWhitespaceText;
  @minItems(1) @uniqueItems heldBy?: ClauseSourceId[];
  ...Record<never>;
}

/** Nobody compared the pack with its source. */
model ClausePackNotComparedV1 {
  status: "not_compared";
  reason: NonWhitespaceText;
  ...Record<never>;
}

/** The maintainer of the pack compared its ids with the source. This is no independent verification. */
model ClausePackComparedByMaintainerV1 {
  status: "compared_by_maintainer";
  /** The edition that was read. */
  edition: NonWhitespaceText;
  /** What was compared and how, and what was not. */
  method: NonWhitespaceText;
  date: ClausePackDate;
  /** Who or what compared, for example that it was an AI agent. */
  comparedBy: NonWhitespaceText;
  /** The number of ids in the source: the clauses of the pack and the omitted ids. */
  @minValue(1) sourceIds: int32;
  ...Record<never>;
}

/**
 * Where the record of an independent comparison is. A blank text and the word
 * "none" are refused. The pattern cannot judge whether other text names a record.
 */
@pattern("^(?!\\s*[Nn][Oo][Nn][Ee]\\s*\\.?\\s*$)(?=[\\s\\S]*\\S)")
scalar ClausePackComparisonRecord extends string;

/** Someone other than the maintainer of the pack compared its ids with the source. */
model ClausePackComparedIndependentlyV1 {
  status: "compared_independently";
  edition: NonWhitespaceText;
  method: NonWhitespaceText;
  date: ClausePackDate;
  comparedBy: NonWhitespaceText;
  @minValue(1) sourceIds: int32;
  record: ClausePackComparisonRecord;
  ...Record<never>;
}

union ClausePackComparisonV1 {
  notCompared: ClausePackNotComparedV1,
  comparedByMaintainer: ClausePackComparedByMaintainerV1,
  comparedIndependently: ClausePackComparedIndependentlyV1,
}

/** The `scope` member of a clause set. */
model ClausePackScopeV1 {
  schema: "clause-pack-scope/v1";
  /** What was selected, by which rule, and the unit in which ids are counted. */
  selection: NonWhitespaceText;
  /** Empty when the pack holds every id of its source. */
  omissions: ClausePackOmissionV1[];
  comparison: ClausePackComparisonV1;
  ...Record<never>;
}

// ---------------------------------------------------------------------------
// Audit question list (FR-073): what to ask and what answers it. Every object
// is closed, so a list can carry no answer, verdict or score.
// ---------------------------------------------------------------------------

/** One question of an audit question list. */
model AuditQuestionV1 {
  /** The question in the words of the author of the list. */
  text: NonWhitespaceText;

  /**
   * The clauses the question is about. A verdict is about the question, and a
   * reader does not report a clause as met from it.
   */
  @minItems(1)
  @uniqueItems
  clauses: ControlMapping[];

  /** The evidence producer kinds that answer it, as a clause set states them (FR-058). */
  @minItems(1)
  @uniqueItems
  evidence: EvidenceKindName[];

  /** The point in time the evidence for this question is meant to represent. */
  point_in_time?: NonWhitespaceText;

  /** The population this question requires evidence to cover. */
  population?: NonWhitespaceText;

  /** Evidence sufficiency, including whether direct observation or documented attestation is allowed. */
  required_evidence?: NonWhitespaceText;
  ...Record<never>;
}

/** A producer kind: an open vocabulary with no surrounding whitespace. */
@pattern("^\\S(?:[\\s\\S]*\\S)?$")
scalar EvidenceKindName extends string;

/** The questions of a list, by question id. */
@extension("minProperties", 1)
@extension("propertyNames", #{ pattern: "^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$" })
model AuditQuestionsV1 is Record<AuditQuestionV1>;

/**
 * A list of audit questions. The keys of `questions` are the stable question
 * ids, which an audit finding names as its `question`.
 */
model AuditQuestionListV1 {
  schema: "audit-question-list/v1";
  title: NonWhitespaceText;
  /** The regulation or standard the questions are about. */
  regulation: NonWhitespaceText;

  /** A revision of list data; distinct from the schema version above. */
  list_version?: NonWhitespaceText;

  questions: AuditQuestionsV1;
  ...Record<never>;
}

// ---------------------------------------------------------------------------
// Run-time monitoring (FR-061): a numbered event over the FR-055 observation,
// and the result of one monitoring session. No text member of the result is
// free, and every object is closed, so neither can carry a person or an item.
// ---------------------------------------------------------------------------

/**
 * The name of a system that sends events. It comes from configuration, never
 * from an event. A pattern cannot refuse a person's name; whoever configures
 * the source must not use one.
 */
@maxLength(64)
@pattern("^[a-z][a-z0-9]*(?:-[a-z0-9]+)*$")
scalar MonitoringSourceName extends string;

/**
 * The authority or identity of a rule's source, as its monitor request states
 * it. `fsl` accepts more; a tool refuses a request whose name does not fit.
 */
@maxLength(128)
@pattern("^[A-Za-z0-9](?:[A-Za-z0-9._:/-]*[A-Za-z0-9])?$")
scalar MonitoringRuleName extends string;

/**
 * An RFC 3339 date and time with an offset. Compare values as instants. The
 * pattern accepts a day that the month does not have.
 */
@maxLength(35)
@pattern("^[0-9]{4}-(?:0[1-9]|1[0-2])-(?:0[1-9]|[12][0-9]|3[01])T(?:[01][0-9]|2[0-3]):[0-5][0-9]:(?:[0-5][0-9]|60)(?:[.][0-9]{1,9})?(?:Z|[+-](?:[01][0-9]|2[0-3]):[0-5][0-9])$")
scalar Rfc3339Instant extends string;

/** The number a source gives an event: from 1 in steps of 1, never restarted. */
@minValue(1)
@maxValue(9007199254740991)
scalar MonitorSequence extends safeint;

/** A number of events, windows, gaps or violations. */
@minValue(0)
@maxValue(9007199254740991)
scalar MonitorCount extends safeint;

/** An integer as `fsl monitor` reads it. 0 is access, 1 audit, 2 window close. */
model AccessObservationKind {
  integer: "0" | "1" | "2";
  ...Record<never>;
}

/** A string as `fsl monitor` reads it. */
model AccessObservationText {
  kind: "string";
  text: string;
  ...Record<never>;
}

/** The category of the item, or empty when it has none and on a window close. */
model AccessObservationClassification {
  kind: "string";
  text: RegulatedDataCategory | "";
  ...Record<never>;
}

/**
 * The `AccessObservation` record of the FR-055 rule file, in the JSON form of
 * the log. FR-055 owns the record; this model adds nothing to it.
 */
model AccessObservation {
  kind: AccessObservationKind;
  actor: AccessObservationText;
  item: AccessObservationText;
  action: AccessObservationText;
  classification: AccessObservationClassification;
  ...Record<never>;
}

/** The `observation` member of an FR-055 log line. */
model AccessObservationSample {
  sample: AccessObservation;
  ...Record<never>;
}

/**
 * What the source sent in the window that a close ends. `events` leaves out the
 * close itself, so an empty window has 0. Source rule: `accesses` is at most
 * `events`.
 */
@extension("if", #{ properties: #{ events: #{ `const`: 0 } } })
@extension("then", #{ properties: #{ accesses: #{ `const`: 0 } } })
model MonitorWindowCountsV1 {
  /** The time from which the source counted. */
  opened: Rfc3339Instant;
  events: MonitorCount;
  accesses: MonitorCount;
  ...Record<never>;
}

const emptyObservationText = #{ properties: #{ text: #{ `const`: "" } } };

/**
 * One FR-055 observation with its source, sequence number and time. A window
 * close, and only a window close, carries the source's counts, and holds no
 * actor, item, action or classification.
 */
@extension("if", #{
  required: #["observation"],
  properties: #{ observation: #{
    required: #["sample"],
    properties: #{ sample: #{
      required: #["kind"],
      properties: #{ kind: #{ required: #["integer"], properties: #{ integer: #{ `const`: "2" } } } }
    } }
  } }
})
@extension("then", #{
  required: #["window"],
  properties: #{ observation: #{ properties: #{ sample: #{ properties: #{
    actor: emptyObservationText,
    item: emptyObservationText,
    action: emptyObservationText,
    classification: emptyObservationText
  } } } } }
})
@extension("else", #{ properties: #{ window: #{ not: #{} } } })
model NumberedMonitorEventV1 {
  schema: "numbered-monitor-event/v1";
  source: MonitoringSourceName;
  sequence: MonitorSequence;
  /** When the source recorded the event, by its own clock. */
  time: Rfc3339Instant;
  observation: AccessObservationSample;
  window?: MonitorWindowCountsV1;
  ...Record<never>;
}

/**
 * An integer as `fsl monitor` reads it. 0 is a window close. The others are the
 * kinds of `data_sink`, in the order of architecture FR-015: 1 ui_screen, 2 log,
 * 3 export_file, 4 analytics_event, 5 llm_prompt, 6 tool_call,
 * 7 outbound_message, 8 datastore.
 */
model SinkObservationKind {
  integer: "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8";
  ...Record<never>;
}

/**
 * An integer as `fsl monitor` reads it. The categories of FR-023 in their order:
 * 0 health, 1 personal, 2 financial, 3 physical_operation.
 */
model SinkObservationCategory {
  integer: "0" | "1" | "2" | "3";
  ...Record<never>;
}

/** A set as `fsl monitor` reads it. Empty when the data has no regulated category. */
model SinkObservationCategories {
  @uniqueItems set: SinkObservationCategory[];
  ...Record<never>;
}

/**
 * One write to a data sink, in the JSON form in which `fsl monitor` reads the
 * `SinkObservation` record of a rule that FR-064 generates. An empty text says
 * that the source does not know the value.
 */
model SinkObservation {
  kind: SinkObservationKind;
  /** The id of the `data_sink` in the model. */
  sink: AccessObservationText;
  categories: SinkObservationCategories;
  /** The role for which the system wrote, never a person. */
  actor_role: AccessObservationText;
  purpose: AccessObservationText;
  /**
   * The id that the model uses as `processor` for the party that receives the
   * data. `none` when no processor receives it.
   */
  provider: AccessObservationText;
  /** The region that receives the data. */
  region: AccessObservationText;
  ...Record<never>;
}

/** The `observation` member of a line of a log of sink writes. */
model SinkObservationSample {
  sample: SinkObservation;
  ...Record<never>;
}

/** The number of writes to sinks of each kind, in the order of the kinds. */
model SinkWriteCountsV1 {
  ui_screen: MonitorCount;
  log: MonitorCount;
  export_file: MonitorCount;
  analytics_event: MonitorCount;
  llm_prompt: MonitorCount;
  tool_call: MonitorCount;
  outbound_message: MonitorCount;
  datastore: MonitorCount;
  ...Record<never>;
}

const noWrites = #{ `const`: 0 };

/**
 * What the source sent in the window that a close ends. `events` leaves out the
 * close itself. Source rule: the counts in `writes` add up to `events`.
 */
@extension("if", #{ properties: #{ events: #{ `const`: 0 } } })
@extension("then", #{ properties: #{ writes: #{ properties: #{
  ui_screen: noWrites,
  log: noWrites,
  export_file: noWrites,
  analytics_event: noWrites,
  llm_prompt: noWrites,
  tool_call: noWrites,
  outbound_message: noWrites,
  datastore: noWrites
} } } })
model SinkWindowCountsV1 {
  /** The time from which the source counted. */
  opened: Rfc3339Instant;
  events: MonitorCount;
  writes: SinkWriteCountsV1;
  ...Record<never>;
}

/**
 * One write to a data sink with its source, sequence number and time. A window
 * close, and only a window close, carries the source's counts, and holds no
 * value of a write.
 */
@extension("if", #{
  required: #["observation"],
  properties: #{ observation: #{
    required: #["sample"],
    properties: #{ sample: #{
      required: #["kind"],
      properties: #{ kind: #{ required: #["integer"], properties: #{ integer: #{ `const`: "0" } } } }
    } }
  } }
})
@extension("then", #{
  required: #["window"],
  properties: #{ observation: #{ properties: #{ sample: #{ properties: #{
    sink: emptyObservationText,
    categories: #{ properties: #{ set: #{ maxItems: 0 } } },
    actor_role: emptyObservationText,
    purpose: emptyObservationText,
    provider: emptyObservationText,
    region: emptyObservationText
  } } } } }
})
@extension("else", #{ properties: #{
  window: #{ not: #{} },
  observation: #{ properties: #{ sample: #{ properties: #{
    sink: #{ properties: #{ text: #{ minLength: 1 } } }
  } } } }
} })
model NumberedSinkEventV1 {
  schema: "numbered-sink-event/v1";
  source: MonitoringSourceName;
  sequence: MonitorSequence;
  /** When the source recorded the event, by its own clock. */
  time: Rfc3339Instant;
  observation: SinkObservationSample;
  window?: SinkWindowCountsV1;
  ...Record<never>;
}

/** An integer as `fsl monitor` reads it. 0 is a window close, 1 a reading, 2 a fault. */
model ReadingKind {
  integer: "0" | "1" | "2";
  ...Record<never>;
}

/**
 * An integer from -9007199254740991 to 9007199254740991 as decimal text, without a
 * leading zero and not as `-0`.
 */
@maxLength(17)
@pattern("^(?:0|-?(?:[1-9][0-9]{0,14}|[1-8][0-9]{15}|900[0-6][0-9]{12}|90070[0-9]{11}|90071[0-8][0-9]{10}|900719[0-8][0-9]{9}|9007199[01][0-9]{8}|90071992[0-4][0-9]{7}|900719925[0-3][0-9]{6}|9007199254[0-6][0-9]{5}|90071992547[0-3][0-9]{4}|9007199254740[0-8][0-9]{2}|90071992547409[0-8][0-9]|900719925474099[01]))$")
scalar ReadingIntegerText extends string;

/** An integer as `fsl monitor` reads it. */
model ReadingInteger {
  integer: ReadingIntegerText;
  ...Record<never>;
}

/** True or false as `fsl monitor` reads it. */
model ReadingBoolean {
  boolean: boolean;
  ...Record<never>;
}

/** A value of a reading. It is never a text, so it can hold no person. */
union ReadingValue {
  integer: ReadingInteger,
  boolean: ReadingBoolean,
}

/**
 * The values that a source took at one moment, by name, in the JSON form in which
 * `fsl monitor` reads a record. The rule names the values.
 */
@extension("propertyNames", #{ pattern: "^[a-z][a-z0-9_]{0,63}$" })
model ReadingObservation {
  kind: ReadingKind;
  ...Record<ReadingValue>;
}

/** The `observation` member of a line of a log of readings. */
model ReadingObservationSample {
  sample: ReadingObservation;
  ...Record<never>;
}

/**
 * What the source sent in the window that a close ends. `events` leaves out the close
 * itself. Source rule: `readings` equals `events`, because a fault is in no window.
 */
@extension("if", #{ properties: #{ events: #{ `const`: 0 } } })
@extension("then", #{ properties: #{ readings: #{ `const`: 0 } } })
model ReadingWindowCountsV1 {
  /** The time from which the source counted. */
  opened: Rfc3339Instant;
  events: MonitorCount;
  readings: MonitorCount;
  ...Record<never>;
}

/** What the source states about its readings beside their values. */
model ReadingFaultV1 {
  cause: MonitoringFaultV1;
  ...Record<never>;
}

const readingCloseRule = #{
  `if`: #{
    required: #["observation"],
    properties: #{ observation: #{
      required: #["sample"],
      properties: #{ sample: #{
        required: #["kind"],
        properties: #{ kind: #{ required: #["integer"], properties: #{ integer: #{ `const`: "0" } } } }
      } }
    } }
  },
  `then`: #{
    required: #["window"],
    properties: #{ observation: #{ properties: #{ sample: #{
      minProperties: 2,
      additionalProperties: #{ properties: #{ integer: #{ `const`: "0" }, boolean: #{ `const`: false } } }
    } } } }
  },
  `else`: #{ properties: #{ window: #{ not: #{} } } }
};
const readingRule = #{
  `if`: #{
    required: #["observation"],
    properties: #{ observation: #{
      required: #["sample"],
      properties: #{ sample: #{
        required: #["kind"],
        properties: #{ kind: #{ required: #["integer"], properties: #{ integer: #{ `const`: "1" } } } }
      } }
    } }
  },
  `then`: #{ properties: #{ observation: #{ properties: #{ sample: #{ minProperties: 2 } } } } }
};
const readingFaultRule = #{
  `if`: #{
    required: #["observation"],
    properties: #{ observation: #{
      required: #["sample"],
      properties: #{ sample: #{
        required: #["kind"],
        properties: #{ kind: #{ required: #["integer"], properties: #{ integer: #{ `const`: "2" } } } }
      } }
    } }
  },
  `then`: #{
    required: #["fault"],
    properties: #{ observation: #{ properties: #{ sample: #{ maxProperties: 1 } } } }
  },
  `else`: #{ properties: #{ fault: #{ not: #{} } } }
};

/**
 * One reading of a source with its source, sequence number and time. A window close,
 * and only a window close, carries the source's counts, with 0 and false as its
 * values. A fault, and only a fault, carries a cause, and has no value.
 */
@extension("allOf", #[readingCloseRule, readingRule, readingFaultRule])
model NumberedReadingEventV1 {
  schema: "numbered-reading-event/v1";
  source: MonitoringSourceName;
  sequence: MonitorSequence;
  /** When the source recorded the event, by its own clock. */
  time: Rfc3339Instant;
  observation: ReadingObservationSample;
  window?: ReadingWindowCountsV1;
  fault?: ReadingFaultV1;
  ...Record<never>;
}

/** What a monitoring session shows about its rule and period. */
enum MonitoringOutcomeV1 {
  pass,
  nothing_observed,
  violation,
  incomplete,
}

/** Why an outcome is not `pass`. FR-061 gives the meaning of each. */
enum MonitoringReasonV1 {
  rule_violated,
  no_subject_event,
  sequence_gap,
  sequence_conflict,
  event_refused,
  window_mismatch,
  stream_cut,
  no_window,
  verdict_undecided,
  monitor_failed,
  rule_changed,
}

/** Reader rule: `start` is not after `end`. */
model MonitoringPeriodV1 {
  start: Rfc3339Instant;
  end: Rfc3339Instant;
  ...Record<never>;
}

/** What the window closes state, and what was received in their ranges. */
model MonitoringCountsV1 {
  expected: MonitorCount;
  seen: MonitorCount;
  ...Record<never>;
}

/** Missing sequence numbers, both ends included. Reader rule: `last` >= `first`. */
model MonitoringGapV1 {
  first: MonitorSequence;
  last: MonitorSequence;
  ...Record<never>;
}

/** The number of gaps, and the first 100 of them. */
@extension("if", #{ properties: #{ count: #{ `const`: 0 } } })
@extension("then", #{ properties: #{ ranges: #{ maxItems: 0 } } })
@extension("else", #{ properties: #{ ranges: #{ minItems: 1 } } })
model MonitoringGapsV1 {
  count: MonitorCount;
  @maxItems(100) ranges: MonitoringGapV1[];
  ...Record<never>;
}

/** Where a rule does not hold, by the source's sequence numbers. */
model MonitoringViolationV1 {
  /** The number of the close of the window. */
  window_sequence: MonitorSequence;
  /** The number of the event the monitor names. */
  event_sequence: MonitorSequence;
  ...Record<never>;
}

/** The number of windows with a violation, and the first violation of each. */
@extension("if", #{ properties: #{ count: #{ `const`: 0 } } })
@extension("then", #{ properties: #{ positions: #{ maxItems: 0 } } })
@extension("else", #{ properties: #{ positions: #{ minItems: 1 } } })
model MonitoringViolationsV1 {
  count: MonitorCount;
  @maxItems(100) positions: MonitoringViolationV1[];
  ...Record<never>;
}

/** `sha256:` and 64 lower-case hexadecimal digits. */
@maxLength(71)
@pattern("^sha256:[0-9a-f]{64}$")
scalar Sha256Digest extends string;

/** The rule a session ran, named as its monitor request names it. */
model MonitoringRuleV1 {
  authority: MonitoringRuleName;
  identity: MonitoringRuleName;
  @maxLength(64) clause: Identifier;
  /** Over the bytes of the rule file. */
  digest: Sha256Digest;
  /** Over the bytes of the monitor request. */
  request_digest: Sha256Digest;
  ...Record<never>;
}

/** The release that the `fsl` executable prints, such as `0.3.1`. */
@maxLength(17)
@pattern("^(?:0|[1-9][0-9]{0,4})[.](?:0|[1-9][0-9]{0,4})[.](?:0|[1-9][0-9]{0,4})$")
scalar FslVersion extends string;

const zeroCounts = #{ properties: #{ expected: #{ `const`: 0 }, seen: #{ `const`: 0 } } };
const someCounts = #{ properties: #{ expected: #{ minimum: 1 }, seen: #{ minimum: 1 } } };
const noCount = #{ properties: #{ count: #{ `const`: 0 } } };
const someCount = #{ properties: #{ count: #{ minimum: 1 } } };

const passRule = #{
  `if`: #{ properties: #{ outcome: #{ `const`: "pass" } } },
  `then`: #{ properties: #{
    reasons: #{ maxItems: 0 },
    windows: #{ minimum: 1 },
    events: someCounts,
    subjects: someCounts,
    gaps: noCount
  } }
};
const nothingObservedRule = #{
  `if`: #{ properties: #{ outcome: #{ `const`: "nothing_observed" } } },
  `then`: #{ properties: #{
    reasons: #{ minItems: 1, items: #{ `const`: "no_subject_event" } },
    windows: #{ minimum: 1 },
    subjects: zeroCounts,
    gaps: noCount
  } }
};
const violationRule = #{
  `if`: #{ properties: #{ outcome: #{ `const`: "violation" } } },
  `then`: #{ properties: #{
    reasons: #{ contains: #{ `const`: "rule_violated" }, items: #{ not: #{ `const`: "no_subject_event" } } },
    windows: #{ minimum: 1 },
    violations: someCount
  } },
  `else`: #{ properties: #{ violations: noCount } }
};
const incompleteRule = #{
  `if`: #{ properties: #{ outcome: #{ `const`: "incomplete" } } },
  `then`: #{ properties: #{
    reasons: #{ minItems: 1, items: #{ not: #{ `enum`: #["rule_violated", "no_subject_event"] } } }
  } }
};
const gapRule = #{
  `if`: #{ properties: #{ gaps: #{ properties: #{ count: #{ `const`: 0 } } } } },
  `then`: #{ properties: #{ reasons: #{ not: #{ contains: #{ `const`: "sequence_gap" } } } } },
  `else`: #{ properties: #{ reasons: #{ contains: #{ `const`: "sequence_gap" } } } }
};
const windowRule = #{
  `if`: #{ properties: #{ windows: #{ `const`: 0 } } },
  `then`: #{ properties: #{
    reasons: #{ contains: #{ `const`: "no_window" } },
    events: zeroCounts,
    subjects: zeroCounts
  } },
  `else`: #{ properties: #{ reasons: #{ not: #{ contains: #{ `const`: "no_window" } } } } }
};

/**
 * What one run of a monitor over one source's events covered, and its outcome.
 * It names no concept of a particular rule: a subject event is an event of the
 * kind the rule is about. It holds counts and positions, never the content of
 * an event.
 *
 * Reader rules, which JSON Schema cannot state: on `pass` and
 * `nothing_observed`, `expected` equals `seen` in both counts and
 * `covered_until` is not before `period.end`; `covered_until` is never before
 * `period.start`; each list holds the smaller of its `count` and 100 entries.
 */
@extension("allOf", #[passRule, nothingObservedRule, violationRule, incompleteRule, gapRule, windowRule])
model MonitoringSessionResultV1 {
  schema: "monitoring-session-result/v1";
  source: MonitoringSourceName;
  period: MonitoringPeriodV1;
  /** Complete from `period.start` to here; equal to it when nothing is covered. */
  covered_until: Rfc3339Instant;
  /** The number of window closes received. */
  windows: MonitorCount;
  events: MonitoringCountsV1;
  subjects: MonitoringCountsV1;
  gaps: MonitoringGapsV1;
  violations: MonitoringViolationsV1;
  rule: MonitoringRuleV1;
  fsl_version: FslVersion;
  outcome: MonitoringOutcomeV1;
  @uniqueItems reasons: MonitoringReasonV1[];
  ...Record<never>;
}

/** The contract of the events that a session read. */
enum MonitoringRecordV1 {
  accesses: "numbered-monitor-event/v1",
  sink_writes: "numbered-sink-event/v1",
  readings: "numbered-reading-event/v1",
}

/** Why a source of readings could not state them all. FR-067 gives the meaning of each. */
enum MonitoringFaultV1 {
  cancelled,
  killed,
  late,
  limit,
  monitor_stopped,
  no_end,
  out_of_order,
  refused,
  repeated,
  unclear,
}

/**
 * From the first number of a session to its last window close.
 * Reader rule: `last_sequence` is not below `first_sequence`.
 */
model MonitoringSpanV1 {
  first_sequence: MonitorSequence;
  /** The number of the last window close received. */
  last_sequence: MonitorSequence;
  /** `opened` of the first window close received. */
  opened: Rfc3339Instant;
  /** `time` of the last window close received. */
  closed: Rfc3339Instant;
  ...Record<never>;
}

/**
 * The subject events that the rule had to check.
 * Reader rule: `first` is not after `last`.
 */
@extension("if", #{ properties: #{ count: #{ `const`: 0 } } })
@extension("then", #{ properties: #{ first: #{ not: #{} }, last: #{ not: #{} } } })
@extension("else", #{ required: #["first", "last"] })
model MonitoringWatchedV1 {
  count: MonitorCount;
  /** Those without a category, so that nobody can tell whether the rule is about them. */
  unclassified: MonitorCount;
  /** The earliest `time` of a watched event. */
  first?: Rfc3339Instant;
  /** The latest `time` of a watched event. */
  last?: Rfc3339Instant;
  ...Record<never>;
}

/** The lines that a session took. FR-061 says how to make the digest. */
model MonitoringLinesV1 {
  count: MonitorCount;
  digest: Sha256Digest;
  ...Record<never>;
}

const noFault = #{ properties: #{ faults: #{ maxItems: 0 } } };
const faultFreeOutcomeRule = #{
  `if`: #{ properties: #{ outcome: #{ `enum`: #["pass", "nothing_observed"] } } },
  `then`: noFault
};
const recordRule = #{
  `if`: #{ properties: #{ record: #{ `const`: "numbered-reading-event/v1" } } },
  `then`: #{ properties: #{ watched: #{ properties: #{ unclassified: #{ `const`: 0 } } } } },
  `else`: noFault
};
const spanRule = #{
  `if`: #{ properties: #{ windows: #{ `const`: 0 } } },
  `then`: #{ properties: #{ span: #{ not: #{} } } },
  `else`: #{ required: #["span"] }
};
const endedRule = #{
  `if`: #{ properties: #{ ended: #{ `const`: false } } },
  `then`: #{ properties: #{ outcome: #{ `const`: "violation" } } }
};

/**
 * What one run of a monitor over one source's events covered, and its outcome.
 * It names no concept of a particular rule: a subject event is an event of the
 * kind the rule is about. It holds counts, positions and times, never the content
 * of an event.
 *
 * Reader rules, which JSON Schema cannot state: those of version 1; `faults` and
 * `replaces_rule` are in alphabetical order; neither number of `watched` is above
 * `subjects.seen`; `lines.count` is not below `windows` and `events.seen` together;
 * on `pass` and `nothing_observed` the numbers of `span` are as many as `windows` and
 * `events.seen` together, and its times reach over `period`; each position of a
 * violation lies in `span`.
 */
@extension("allOf", #[
  passRule, nothingObservedRule, violationRule, incompleteRule, gapRule, windowRule,
  faultFreeOutcomeRule, recordRule, spanRule, endedRule
])
model MonitoringSessionResultV2 {
  schema: "monitoring-session-result/v2";
  /** The one criterion that the session was recorded for. */
  criterion: MonitoringRuleName;
  record: MonitoringRecordV1;
  source: MonitoringSourceName;
  period: MonitoringPeriodV1;
  /** Complete from `period.start` to here; equal to it when nothing is covered. */
  covered_until: Rfc3339Instant;
  /** There exactly when a window close was received. */
  span?: MonitoringSpanV1;
  /** The number of window closes received. */
  windows: MonitorCount;
  events: MonitoringCountsV1;
  subjects: MonitoringCountsV1;
  watched: MonitoringWatchedV1;
  gaps: MonitoringGapsV1;
  violations: MonitoringViolationsV1;
  @uniqueItems faults: MonitoringFaultV1[];
  lines: MonitoringLinesV1;
  rule: MonitoringRuleV1;
  /** The digests of earlier rule files and requests that this rule replaces. */
  @uniqueItems replaces_rule: Sha256Digest[];
  fsl_version: FslVersion;
  /** False in the record of a session that has not ended. */
  ended: boolean;
  outcome: MonitoringOutcomeV1;
  @uniqueItems reasons: MonitoringReasonV1[];
  ...Record<never>;
}
