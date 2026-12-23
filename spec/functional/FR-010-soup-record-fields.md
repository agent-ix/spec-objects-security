---
id: FR-010
title: "A SOUP record states requirements served, anomalies, support status and end of support"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/US-001"
    type: "implements"
  - target: "ix://agent-ix/spec-objects-security/FR-009"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-security/FR-006"
    type: "depends_on"
---
# FR-010: A SOUP record states requirements served, anomalies, support status and end of support

## Description

Beyond identity ([FR-009](./FR-009-soup-record-identity-and-promotion.md)), a `soup_record`
carries four reviewer-authored facts that an SBOM cannot supply. The module states "not stated"
in two ways, by field kind. A scalar field (`support_status`, `end_of_support`) holds the literal
`unknown`. A list field (`serves`, `known_anomalies`) has no `unknown` member: an absent list
means nobody has stated it, and an empty list means the reviewer stated that there are none.
Neither form has a default, in the manner of [FR-006](./FR-006-security-safe-declarations.md).

The module reports a record whose `serves` names no requirement ([FR-013](./FR-013-soup-record-serves-requirement.md)), because a component that serves no
requirement is unjustified scope. `SoupSupportStatus` and `AnomalyOrigin` are owned by this requirement and are not among
the ten vocabularies counted by FR-006. `AnomalyOrigin` is deliberately ungraded: it states where a
finding came from, has no unassessed member, and an absent `origin` means not stated.

## Inputs

- The `soup_record` model of [FR-009](./FR-009-soup-record-identity-and-promotion.md).

## Outputs

- The `SoupSupportStatus` and `AnomalyOrigin` closed vocabularies and the field set of the `soup_record` schema under `spec_objects_security/schemas/`.

## Behavior

- The `soup_record` schema SHALL admit `serves`, a `SemanticId[]` naming the requirements the component serves.
- The `soup_record` schema SHALL admit `known_anomalies`, a list of anomaly statements, each with a free-text `statement` and an optional `source_ref` `SemanticId`.
- The `soup_record` schema SHALL admit on each anomaly an optional `origin`, a closed `AnomalyOrigin` vocabulary whose members are exactly `internal-test`, `field`, `complaint`, `soup-advisory`, so that a post-production finding is distinguishable from a development finding.
- The `soup_record` schema SHALL treat an absent anomaly `origin` as not stated.
- The `Anomaly` schema SHALL declare no severity or acceptability key.
- The `soup_record` schema SHALL treat an absent `serves` or `known_anomalies` as not stated and an empty one as stated none.
- The `soup_record` schema SHALL admit `support_status` only from the closed vocabulary `SoupSupportStatus`, whose members are exactly `supported`, `community_supported`, `unsupported`, `unknown`.
- The `soup_record` schema SHALL admit `end_of_support` only as a calendar date or the literal `unknown`.
- The `soup_record` schema SHALL admit an `end_of_support` of `unknown` together with a `support_status` of `supported`.
- The module SHALL emit no default for `serves`, `known_anomalies`, `support_status` or `end_of_support`.
- The module SHALL accept `serves` entries that name requirements declared in another repository.
- No check of this module reads a `known_anomalies` statement for a credential. FR-005-AC-9 of [FR-005](./FR-005-executable-skeletons.md) covers only the shipped skeletons and fixtures, by inspection.

## Constraints

| ID | Constraint | Type | Validation |
|----|------------|------|------------|
| FR-010-CON-1 | `SoupSupportStatus` is a closed `enum` whose unassessed member is `unknown`. | Design | Test |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-010-AC-1 | `SoupSupportStatus` has exactly the members `supported`, `community_supported`, `unsupported`, `unknown` as a closed enum; a record carrying `unknown` validates and one carrying an invented member fails. | Test |
| FR-010-AC-2 | A fixture with `known_anomalies: []` validates, a fixture with the field absent validates, and the two emit different records, the first with an empty list and the second with no key. | Test |
| FR-010-AC-3 | A fixture with `end_of_support: unknown` validates, a fixture with a calendar date validates, and a fixture with any other string fails. | Test |
| FR-010-AC-4 | The emitted `soup_record` schema carries no `default` keyword at any depth. | Test |
| FR-010-AC-7 | An anomaly carrying each of `internal-test`, `field`, `complaint` and `soup-advisory` as `origin` validates; an anomaly with no `origin` validates and emits no `origin` key; an anomaly with any other `origin` fails; the `Anomaly` schema declares no `default` and no severity or acceptability key. | Test |
| FR-010-AC-6 | Retired (2026-12-22): the credential scan this criterion named left with the Python tooling of this module (PR #88). No check refuses an anomaly statement that holds a credential. | Withdrawn |

## Dependencies

- **Upstream**: [FR-006](./FR-006-security-safe-declarations.md), [FR-009](./FR-009-soup-record-identity-and-promotion.md)
- **Downstream**: [FR-011](./FR-011-soup-risk-disposition.md), [FR-013](./FR-013-soup-record-serves-requirement.md)
