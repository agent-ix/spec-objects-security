---
id: FR-005
title: "Make every skeleton an executable typed fixture"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/US-001"
    type: "implements"
  - target: "ix://agent-ix/spec-objects-security/FR-003"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-security/FR-004"
    type: "depends_on"
  - target: "ix://agent-ix/quoin/FR-071"
    type: "depends_on"
  - target: "ix://agent-ix/quoin/FR-072"
    type: "depends_on"
---
# FR-005: Make every skeleton an executable typed fixture

## Description

Every skeleton under `spec_objects_security/skeletons/` SHALL author its
declarations in the quoin FR-071/FR-072 Markdown forms (typed `## Properties`
table by default, `## Invariants` clause fences, `## Operations` subsections)
and validate through Quire against this module, accompanied by negative
fixtures that fail for a named reason, so that the skeletons are the module's
executable positive fixtures and the negatives pin what the schemas and the
engine refuse.

The skeleton of a type that a clause set of this module accepts as
`repository-record:<type>` beside a customer document SHALL be a blank form
instead: every value that the author supplies, except `id` and `title`, is an empty
string, so the unedited skeleton fails validation and is no evidence. The valid
corpus holds the filled form. These types are `patch_source`, `patch_evaluation`,
`patch_decision` and `vulnerability_assessment`.

## Inputs

- The rewritten skeletons `skeletons/<type>.md`, one per object type, and the
  alternate-form skeletons `skeletons/asset.sysml.md`,
  `skeletons/secret.sysml.md`, `skeletons/threat.sysml.md`.
- The test corpus `tests/fixtures/valid/`, which carries the skeletons'
  declarations, and the invalid cases `tests/fixtures/invalid/<case>/`, each
  holding the files it changes or adds and an `expected-diagnostic.txt` naming
  the diagnostics it must produce.
- The Quire CLI that the Makefile pins (`quire validate`, `quire extract --semantic`), and the
  upstream modules the corpus loads, pinned as Behavior says.

## Outputs

- A validation result per skeleton with no error and no `semantic.record-invalid`.
- A semantic record per skeleton whose `fields`, `clauses`, and `operations`
  availability match the type's required set.

## Behavior

- Each skeleton whose type requires `fields` (`asset`, `role`, `permission`, `scope`, `mfa_method`, `threat`, `vulnerability`, `risk`, `audit_finding`, `data_classification`, `attack_surface`, `trust_boundary`, `secret`, `encryption_key`, `jwt_claim`, `csrf_token`, `control`, `audit_event`, `soup_record`, `anomaly`, `threat_model`) SHALL author `## Properties` as one table with the header exactly `Field | Type | Multiplicity | Constraints`.
- Each skeleton whose type requires `clauses` (`trust_boundary`, `policy`, `control`, `password_policy`, `cors_policy`, `session_config`) SHALL author `## Invariants` with one `### <clauseId>` per clause, each owning exactly one ```` ```ocl ```` fence.
- The `auth_flow` skeleton SHALL author `## Operations` with one `### <name>` per exchange, an optional `| Param | Type | Multiplicity | Constraints |` table, a `Returns: <Type>[<multiplicity>]` line where the exchange returns a value, and optional `Pre:`/`Post:` lines that, when present, name clause ids declared in the same artifact.
- No skeleton SHALL carry a section its type does not require and its manifest entry does not assert.
- The `asset`, `secret`, and `threat` alternate skeletons SHALL author the same declarations as one ```` ```sysml ```` fence of `attribute <name> : <Type>[<mult>] { <constraints> }` lines, under that skeleton's frontmatter `id` and `title`; the module therefore ships two files under one id by intent, and the identity of their extracted `FieldDecl[]` is the obligation FR-005-AC-2 tests.
- Each skeleton's frontmatter SHALL carry `object: <type name>` beside `type: <type name>`, because Quire runs the semantic layer (extraction and record validation) on the `object:` archetype of a document; a skeleton without it validates its headings only.
- The `authorization_policy` skeleton SHALL carry `id`, `title`, `type: authorization_policy`, `object: authorization_policy`, `policy_language: cedar`, one `policy_file` path, and one `schema_file` path in frontmatter.
- The `authorization_policy` skeleton SHALL have a non-blank `## Purpose` section.
- The `authorization_policy` skeleton SHALL NOT contain a Cedar policy or schema source.
- The manifest SHALL gain a `required: false` `section_body` locator for every `## Properties`, `## Invariants`, and `## Operations` section a skeleton introduces, so the section is asserted by the manifest and remains optional for existing artifacts.
- Every `Constraints` cell SHALL use only the constraint keywords the typed-table reader of Quire accepts (`identity`, `min`, `max`, `exclusiveMin`, `exclusiveMax`, `minLength`, `maxLength`, `nonEmpty`, `unique`, and single-valued `enumValues`). `pattern` is a member of semantic-core's closed `ConstraintKeyword` set that the reader rejects (`agent-ix/quire-rs#397`), and a multi-valued `enumValues` is either split by the constraint separator into bogus keywords or silently truncated to its first member (`agent-ix/quire-rs#401`). Both are engine defects reported upstream and neither is worked around by inventing a cell form.
- Because a closed vocabulary cannot be written into a `Constraints` cell today, each graded value SHALL be authored as a named field row (`severity`, `likelihood`, `impact`, `status`, `level`, `trust_level`, `stride_category`, `effectiveness`) whose closed set is carried by the emitted enum schema of [FR-006](./FR-006-security-safe-declarations.md); the item rules of FR-004 enforce the row's presence, and the enum enforces the value the day the extractor populates the typed key.
- Every skeleton `title` SHALL be an `Identifier` (`^[A-Za-z_][A-Za-z0-9_]*$`), distinct across all skeletons and outside the `KernelScalar` names, so a `Type` cell can name it.
- Every `Type` cell that names another skeleton SHALL use that skeleton's `title`, so that under a bundle index built from the skeletons every non-kernel token resolves to `ix://agent-ix/spec-objects-security/type/<Title>` with no `semantic.unresolved-type` finding.
- Every skeleton SHALL keep every H2 heading whose manifest locator is `required: true` for its type, and every frontmatter key those locators assert.
- No skeleton SHALL carry material that is or resembles a live credential.
- Every secret, key, token, and claim skeleton SHALL reference its material by locator only.
- Each invalid case SHALL fail `quire validate --okf --strict` over the valid corpus with a finding, on one of the case's files, that carries each line of its `expected-diagnostic.txt`, covering at least: an asset without an identity row (`semantic.record-invalid`), an audit event without a `Timestamp` row (`semantic.record-invalid`), an audit event with an identity row (`semantic.record-invalid`), a threat without a `stride_category` row (`semantic.record-invalid`), a control without an `effectiveness` row (`semantic.record-invalid`), a policy whose `## Invariants` declares no clause (`semantic.record-invalid`), a secret attempting to embed material through a `default:` constraint cell (`semantic.unknown-constraint-keyword`), a `## Properties` section carrying both a table and a fence (`semantic.properties-both-forms`), an operation whose `Post:` names an undeclared clause (`semantic.dangling-clause-ref`), and a `Type` token that is not an `Identifier` (`semantic.invalid-type-token`); the last three re-check the engine's published diagnostics under this module's schemas rather than re-specify them.
- Each rule under `traceability.flow_rules` and `traceability.required_relations` that can deny something SHALL have an invalid case whose `expected-diagnostic.txt` holds the rule's check in brackets. A flow rule can deny nothing when one of its `unless_any` conditions asks only for the `id` of the subject. Such a fact rule only puts authored facts into the flow report, and its case SHALL be the facts that the report of the valid corpus holds with the rule and not without it.
- The test of these cases SHALL read the list of rules from the manifest, so that it fails for a new rule without a case.
- The module SHALL test with the Quire CLI that the Makefile pins, and SHALL pin each upstream module the corpus loads to an exact version in `tools/package.json` or, where a test needs a change that no release of that module holds, to a full commit id in the Makefile; `make modules` installs them into one directory. These are test-only tools and are never packed. The Quire CLI pin is a commit until the next release of this module, and then goes back to the npm version. (Amended 2026-12-20: the `quire` Python wheel left with the module's Python tooling.)
- If the Quire CLI or the upstream modules are absent, then every Quire test SHALL fail — not skip — with a message naming `make modules`, so that no matrix row can pass or be reported green without the engine under test. This is the disposition of `agent-ix/spec-objects-security#10`, which asked for exactly this and named the wrong blame in its skip message.
- Where a skeleton carries `ocl` clause fences, which `quire validate --strict` reports as unchecked, the test corpus SHALL carry the same clauses as `filament` fences and otherwise the skeleton's identity and sections unchanged.
- The gate that runs this suite SHALL be this repository's `.github/workflows/ci.yml`, dispatched manually, which runs `make install`, `make modules`, `make lint` (`schemas-check`, `cargo fmt --check`, `clippy -D warnings`) and `make test` (`cargo test`). (Amended 2026-12-20: the shared `semantic-module-ci` Python workflow is no longer used.)
- When FR-057 is implemented, the `audit_event` skeleton SHALL show the optional `records_access` binding and the related `records_access_to` relation.
- When FR-055 is implemented, the module package SHALL include the FSL access-monitor rule at `spec_objects_security/monitors/access_logging.fsl`.

## Constraints

| ID | Constraint | Type | Validation |
|----|------------|------|------------|
| FR-005-CON-1 | The module SHALL keep the skeletons and negatives in this repository only, editing no corpus repository and no vendored quoin/quire fixture. | Boundary | Inspection |
| FR-005-CON-2 | A skeleton SHALL carry one Properties form; the alternate form is a separate file, never a second block in the same artifact. | Integrity | Test |
| FR-005-CON-3 | No skeleton or fixture SHALL contain a credential-shaped literal; a secret is named by its locator only. | Security | Inspection |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-005-AC-1 | Every shipped skeleton, including `scope_exclusion` and each alternate, but not a blank form, passes `quire validate` against this module with no error finding. | Test |
| FR-005-AC-2 | For `asset`, `secret`, and `threat`, the table and `sysml` skeletons extract to identical normalized `fields` with `fieldsForm` `table` and `fence` respectively. | Test |
| FR-005-AC-3 | In a bundle holding the skeletons' declarations (the test corpus), every declaration extracts with no diagnostic, so no `semantic.unresolved-type` finding, and every non-kernel `type.target.value` (kind `SemanticId`) starts with that bundle's `ix://<org>/<repo>/type/`. | Test |
| FR-005-AC-4 | Each skeleton's `availability` states match its type: `fields` `available` for the twenty-one field-bearing types, `clauses` `available` for the six clause-bearing types, `operations` `available` for `auth_flow`; `not_applicable` for every other kind. | Test |
| FR-005-AC-5 | Every invalid case fails strict validation with findings carrying each line of its `expected-diagnostic.txt`, and at least the ten cases listed in Behavior are present. | Test |
| FR-005-AC-6 | Every skeleton's H2 set equals a subset of the headings the manifest asserts for its type and includes every `required: true` heading (Amended 2026-12-20: the pytest scan left with the Python tooling; Quire validation of the skeletons does not observe it.) | Inspection |
| FR-005-AC-7 | The skeleton for each of the thirty-nine object types has no placeholder token and every asserted section body is non-empty (Amended 2026-12-20: the pytest scan left with the Python tooling; Quire validation of the skeletons does not observe it.) | Inspection |
| FR-005-AC-8 | Every skeleton `title` matches the `Identifier` pattern, is unique across the skeletons, and is not a `KernelScalar` name; every skeleton frontmatter carries `object` equal to `type` (Amended 2026-12-20: the pytest scan left with the Python tooling; Quire validation of the skeletons does not observe it.) | Inspection |
| FR-005-AC-9 | No skeleton or negative fixture matches a credential-shaped literal (a private-key PEM header, a JWT triple, an `AKIA` or `ghp_`/`sk-` prefixed token, or a `password`/`secret`/`token` assignment to a literal) (Amended 2026-12-20: the pytest scan left with the Python tooling; Quire validation of the skeletons does not observe it.) | Inspection |
| FR-005-AC-10 | The shipped `authorization_policy` skeleton passes `quire validate` and `quire extract --semantic`; the extracted record contains its authored `policy_language`, `policy_file`, and `schema_file` values and no Cedar source text. | Test |
| FR-005-AC-11 | The `audit_event` skeleton declares the optional access binding and target relation required by FR-057. | Inspection |
| FR-005-AC-12 | The module package includes the FSL access-monitor rule required by FR-055 at `spec_objects_security/monitors/access_logging.fsl`. | Inspection |
| FR-005-AC-13 | For each flow rule and required relation of the manifest that can deny something, the check in brackets is a line of the `expected-diagnostic.txt` of an invalid case. No two of them share a check. | Test |
| FR-005-AC-14 | The fact rules of the manifest are those that have expected facts. The flow report of the valid corpus holds each expected field value and edge, and a report made without the rule holds none of them. No fact rule denies a document. | Test |
| FR-005-AC-15 | The blank forms are the skeletons of exactly the types that a clause set lists beside `customer-artifact`. Each fails validation unedited and with any one required value left blank; the filled form in the valid corpus passes. | Test |

## Dependencies

- **Upstream**: [FR-003](./FR-003-semantic-manifest-contract.md), [FR-004](./FR-004-role-schemas.md), [FR-006](./FR-006-security-safe-declarations.md); quoin FR-071/FR-072 (`ix://agent-ix/quoin/FR-071`, `ix://agent-ix/quoin/FR-072`); quire-rs FR-070/FR-071/FR-072
- **Upstream (unpinned neighbour contract)**: the `semantic.record-invalid` diagnostic this requirement's Outputs and FR-005-AC-1 depend on exists in quire-rs source but in no quire-rs acceptance criterion; `agent-ix/quire-rs#391` is where that record-validation contract, and the code naming it, are being settled.
- **Downstream**: `agent-ix/quire-contract-ir#52` and `agent-ix/filament-core-data#36` consume the skeletons read-only
