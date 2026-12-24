---
id: FR-006
title: "Refuse embedded material, and state every security grade explicitly"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/US-001"
    type: "implements"
  - target: "ix://agent-ix/spec-objects-security/FR-004"
    type: "depends_on"
---
# FR-006: Refuse embedded material, and state every security grade explicitly

## Description

The shipped schemas SHALL encode three security rules the module is otherwise
only prose about: a declaration of secret material SHALL reference the
material and never carry it, every graded security value SHALL come from a
closed vocabulary carrying an explicit unassessed member, and no schema SHALL
supply a default that grants permission, trust, or control effectiveness, so
that an omitted grade reads as a refusal rather than as an implicit grant.

## Inputs

- The models of [FR-004](./FR-004-role-schemas.md).
- semantic-core `DefaultDecl` and `FieldDecl.default`, the representation of a
  literal value attached to a declared field.

## Outputs

- Ten closed enum schemas under `spec_objects_security/schemas/`.
- A `DefaultedField.json` marker schema, used as the negative `contains`
  predicate of the sensitive types.

## Behavior

- The module SHALL emit these closed vocabularies, each with exactly the members listed and no others:

| Vocabulary | Members | Unassessed member |
|---|---|---|
| `Severity` | `none`, `low`, `medium`, `high`, `critical`, `unknown` | `unknown` |
| `Likelihood` | `rare`, `unlikely`, `possible`, `likely`, `almost_certain`, `unknown` | `unknown` |
| `Impact` | `negligible`, `minor`, `moderate`, `major`, `severe`, `unknown` | `unknown` |
| `StrideCategory` | `spoofing`, `tampering`, `repudiation`, `information_disclosure`, `denial_of_service`, `elevation_of_privilege`, `unknown` | `unknown` |
| `ControlEffectiveness` | `not_assessed`, `ineffective`, `partially_effective`, `effective` | `not_assessed` |
| `FindingStatus` | `open`, `in_remediation`, `remediated`, `risk_accepted`, `false_positive`, `unknown` | `unknown` |
| `ConfidentialityLevel` | `public`, `internal`, `confidential`, `restricted`, `unknown` | `unknown` |
| `TrustLevel` | `untrusted`, `semi_trusted`, `trusted`, `unknown` | `unknown` |
| `SecretLifecycle` | `proposed`, `active`, `rotating`, `revoked`, `compromised`, `unknown` | `unknown` |
| `MfaFactorKind` | `knowledge`, `possession`, `inherence`, `unknown` | `unknown` |

- A value outside a vocabulary's member list SHALL fail validation, so an unrecognised security state fails closed rather than being stored as data.
- No vocabulary SHALL admit an open string.
- `ControlEffectiveness` and `TrustLevel` SHALL make their unassessed member the least-granting state they can express — `not_assessed`, `untrusted` — so naming the unassessed state on an ordered vocabulary can never widen an allowance.
- The other eight vocabularies are unordered and SHALL carry `unknown` as the member that says nobody assessed it.
- This module SHALL leave to the consumer's profile how `unknown` folds into a decision; the ticket admits both readings (fail closed, or remain explicitly unknown), and what this module guarantees is that `unknown` is stated rather than inferred and that no schema supplies it.
- No key of any type SHALL carry secret material.
- No schema and no check of this module finds a credential in the free-text carriers the grammar admits (`FieldDecl.doc`, `FlowStep.doc`, and the clause bodies), because no JSON Schema can forbid a string from containing one. The author of a document keeps credentials out of them. FR-005-AC-9 of [FR-005](./FR-005-executable-skeletons.md) covers only the shipped skeletons and fixtures, by inspection.
- No emitted schema of this module SHALL carry a JSON Schema `default` keyword anywhere, so no consumer can read a permission, a trust level, or a control effectiveness that the author did not write.
- Every one of the thirty-nine object types SHALL admit 0 defaulted fields: a `FieldDecl` carrying `default` is refused, so a declaration cannot carry the material or the grade it is about.
- The rule SHALL cover the types that grant, not only the types that hold material. Restricting it to `secret`, `encryption_key`, `jwt_claim` and `csrf_token` leaves it off exactly the rows the merge gate names: a `control` whose `effectiveness` defaults to `effective`, a `trust_boundary` whose `trust_level` defaults to `trusted`, and a `role`, `permission` or `scope` whose grant row carries a default.
- Each type that admits `operations` SHALL apply the same refusal to `operations[].params[]`, whose items are `FieldDecl`s too. Without it the guard reaches the declaration's own fields and misses the parameter list, which is exactly where an authentication exchange names its code, verifier and token.
- The TypeSpec source SHALL encode every negative item rule as `items: { not: … }`.
- No schema of this module SHALL carry `minContains`, and no negative item rule SHALL count with `maxContains`. A validator that does not implement those keywords, which is precisely the generated-fixture and frontend population this rule exists for, reads the remaining `contains` as an "at least one item matches" obligation, inverting "no defaulted field" into "carries a defaulted field". The `items`/`not` encoding cannot invert.
- `maxContains` SHALL stand only where it is an upper limit that a validator which does not know the keyword can only loosen, never as `maxContains: 0` and never under `not`. JSON Schema has no other keyword that counts the matching items of an unbounded array, and Quire has no upper limit on the number of links. The only places are the four "at most one link" rules: `Permission.json` at `/allOf/1/then/properties/relationships/maxContains` (`acts_on`), and `ClassReclassificationFrontmatter.json` at `/allOf/0/properties/relationships/allOf/0/anyOf/1/maxContains` (`reclassifies_from`) and `/allOf/0/properties/relationships/allOf/1/anyOf/1/maxContains` (`reclassifies_to`), and `ControlFrontmatter.json` at `/allOf/0/properties/relationships/anyOf/1/maxContains` (`owned_by_unit`). A new place needs a change of this list with its reason.
- A validator SHALL implement `maxContains` (JSON Schema draft 2019-09 or later) before its answer on these three limits can be relied on. One that does not know the keyword accepts a record with two such links; `quire validate --okf --strict` refuses it.
- `audit_event` is covered by the same rule for its own reason: an audit declaration that carries a literal payload value is carrying the record rather than declaring it.
- Each sensitive type SHALL admit an optional `material_ref` (`secret`, `encryption_key`), `issuer` (`jwt_claim`) or `binds` (`csrf_token`) `SemanticId` naming where the material or its binding lives.
- No sensitive type SHALL admit a key whose value is the material itself.
- The pinned Quire CLI's typed-table reader refuses a `default:` constraint cell with `semantic.unknown-constraint-keyword` — semantic-core's `ConstraintKeyword` set has no `default` member and neither authored form has a default slot — so the Markdown path reaches the same outcome earlier and a skeleton cannot express an embedded value at all. The schema rule is therefore defence in depth rather than the primary gate; its whole population is records that reach a consumer without passing the Markdown reader, which is what makes the operations-parameter guard and the non-inverting encoding load-bearing rather than edge cases. It is the second gate, for records that reach a consumer without passing the Markdown reader (a generated-language fixture, a frontend, a hand-built record), and is verified against hand-built records; the test says so rather than claiming extraction evidence.
- The module SHALL rewrite or remove a fixture that cannot satisfy a rule of this requirement.
- The module SHALL NOT relax a rule of this requirement to make a fixture pass.

## Constraints

| ID | Constraint | Type | Validation |
|----|------------|------|------------|
| FR-006-CON-1 | No vocabulary SHALL gain a member that expresses "assume the permissive value"; the unassessed member is always the least-granting one. | Security | Inspection |
| FR-006-CON-2 | The TypeSpec source SHALL express the `default`-refusal rule as a schema item rule, never as a lint or a convention. | Security | Test |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-006-AC-1 | Each of the ten emitted vocabularies has exactly the members listed, as a closed `enum`, and admits no other value. | Test |
| FR-006-AC-2 | For each vocabulary, a record carrying its unassessed member validates and a record carrying an invented member fails. | Test |
| FR-006-AC-3 | No shipped schema of this module carries a `default` in **schema position** at any depth. The discriminator is the criterion: semantic-core's `FieldDecl` and this module's `DefaultedField.json` both declare a *property* named `default`, which is a key of a `properties` object and not a keyword, so a scan that reports those means nothing. | Test |
| FR-006-AC-4 | For each of the thirty-nine types, a record carrying a field with a `default` — or, where the type admits `operations`, an operation parameter with a `default` — fails its schema, while the same record without it validates. The defaulted `FieldDecl` used to test this is itself a valid semantic-core `FieldDecl`, so the module's own rule is what refuses it rather than the grammar. | Test |
| FR-006-AC-7 | No shipped schema uses `minContains`. `maxContains` stands only at four places, each an upper limit of one link: `Permission.json` `/allOf/1/then/properties/relationships/maxContains` (`acts_on`), and `ClassReclassificationFrontmatter.json` `/allOf/0/properties/relationships/allOf/0/anyOf/1/maxContains` (`reclassifies_from`) and `/allOf/0/properties/relationships/allOf/1/anyOf/1/maxContains` (`reclassifies_to`), and `ControlFrontmatter.json` `/allOf/0/properties/relationships/anyOf/1/maxContains` (`owned_by_unit`). A validator that does not know the keyword refuses no record there that is valid with it, but accepts a record with two such links, so a validator must support `maxContains` (JSON Schema draft 2019-09 or later) before its answer can be relied on. `quire validate --okf --strict` refuses the record with two links at each of the four places. The schemas admit none or one. For a reclassification a missing link is a warning of its required relation (`reclassification-without-source`, `reclassification-without-result`), on which `--strict` fails. | Test |
| FR-006-AC-5 | A skeleton whose `Constraints` cell carries `default: <value>` is refused by the extractor with `semantic.unknown-constraint-keyword`, so the Markdown path cannot express embedded material. | Test |
| FR-006-AC-6 | `ControlEffectiveness` and `TrustLevel` — the two vocabularies ordered by how much they grant — begin at their unassessed member (`not_assessed`, `untrusted`). The other eight are unordered: their `unknown` member states that nobody assessed it, and no schema turns that into a grant. | Test |

## Dependencies

- **Upstream**: [FR-004](./FR-004-role-schemas.md)
- **Downstream**: [FR-005](./FR-005-executable-skeletons.md)
