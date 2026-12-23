---
id: FR-016
title: "A scope_exclusion states that a clause is outside a component, with a responsible party"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/US-001"
    type: "implements"
  - target: "ix://agent-ix/spec-objects-security/FR-014"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-security/FR-004"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-security/FR-005"
    type: "depends_on"
  - target: "ix://agent-ix/quire-rs/FR-081"
    type: "depends_on"
  - target: "ix://agent-ix/quoin/FR-040"
    type: "depends_on"
---
# FR-016: A scope_exclusion states that a clause is outside a component, with a responsible party

## Description

A clause that is outside the component's boundary was a prose row in a table with a responsible component named in
free text, which a reader could leave blank. The module SHALL add a `scope_exclusion` object type that states it as a
record whose responsible party is required.

The `scope_exclusion` declares a boundary and carries a person's proposed out-of-scope disposition metadata. Those
fields do not approve the exclusion. Quoin emits a disposition fact only when a person separately supplies the
FR-046 attestation naming the actor, authority and validity interval; the fact retains the approval reference as
evidence of that authorization (see `agent-ix/quoin` FR-173).

The type is the twenty-fifth object type of the module, so the counts of
[FR-003](./FR-003-semantic-manifest-contract.md) through [FR-006](./FR-006-security-safe-declarations.md) include it: it has a
role-schema row in [FR-004](./FR-004-role-schemas.md), a skeleton under [FR-005](./FR-005-executable-skeletons.md) and the
no-default rule of FR-006.

The key is `responsible` for the component, service or document accountable for the clause, and `decision_owner` for the person or authority accountable for the proposed disposition. The key `owner` is reserved by the engine's systems mapping and cannot be populated from a section (agent-ix/quire-rs FR-075/FR-081). Quoin FR-173 maps the extracted `decision_owner` to the discharge fact's `owner`; it does not conflate either value with `responsible`.

The authored form has one inline-code value under each required heading: `## Set`, `## Clause`, `## Responsible`,
`## Rationale`, `## Decision`, `## Decision owner` and `## Approval ref`. `## Expires at` is an additional inline-code
value required only for `temporary_exception`. `## Decision` holds one of `delegated`,
`accepted_risk`, `temporary_exception` or `not_applicable`. The headings normalize to their record keys (`decision_owner`,
`approval_ref`, and `expires_at`) under `record-sections` (agent-ix/quire-rs FR-081); the `Owner` heading is intentionally
not used. The decision, owner and approval reference are explicit human-authored proposed disposition metadata; Quire
validates their shape. A separate attestation establishes authorization. The manifest uses these sections for the data
projection. The frontmatter carries the document's `id`, `title`, `type` and `object`.

## Behavior

- The `scope_exclusion` record schema SHALL require `set`, `clause`, `responsible`, `rationale`, `decision`, `decision_owner` and `approval_ref`.
- The sealed `scope_exclusion` schema SHALL additionally permit the optional `expires_at` property; no property outside these eight keys is admitted.
- The module SHALL seal `ScopeExclusion.json` at its root so Quire can admit shared document metadata in its private validation view while the published schema and the extracted declaration stay limited to the eight payload keys (`agent-ix/quire-rs` FR-069-AC-50).
- `responsible` SHALL be a `SemanticId` naming the component, service or document that is responsible for the clause.
- The `## Responsible` and `## Decision owner` sections SHALL each contain the bare id of a bundle artifact. The manifest's section locators check this syntax during document validation. A party outside the repository can be represented by a local artifact.
- `rationale` SHALL be a non-empty string.
- `decision` SHALL be exactly one of `delegated`, `accepted_risk`, `temporary_exception` or `not_applicable`.
- `not_applicable` states that the clause does not apply to the responsible component, as for an excluded control of a statement of applicability. `rationale` is the reason and `decision_owner` is who decided it.
- The module records the `not_applicable` decision and derives no coverage from it. A package consumer that reports a `not_applicable` disposition under a current attestation SHALL show the clause as not applicable, with the reason and the decision owner, counting it neither as covered nor as open. Without a current attestation the clause stays open.
- An exclusion with no `## Rationale` section or a blank one SHALL fail validation.
- `decision_owner` SHALL be a non-empty `SemanticId` naming the person or authority accountable for the decision.
- `decision_owner` SHALL remain distinct from `responsible`.
- `approval_ref` SHALL be a non-empty string identifying the approval record.
- `approval_ref` SHALL NOT itself be treated as proof of approval.
- `expires_at` SHALL be a string containing an RFC 3339 date-time instant with an explicit UTC designator or numeric UTC offset, using the instant comparison contract of Quoin FR-040.
- The schema SHALL declare `expires_at` as a `string` with `format: date-time` and enforce the format during record validation.
- A `temporary_exception` SHALL have a valid `expires_at`.
- `delegated`, `accepted_risk` and `not_applicable` SHALL NOT carry `expires_at`.
- An empty `expires_at`, a non-RFC-3339 value such as `tomorrow`, or a date-time with no timezone SHALL fail record validation.
- The expiry is an authored limit on the proposed disposition. Quoin FR-173 requires and enforces that it is no later than the FR-046 attestation's `expiresAt`.
- The `scope_exclusion` schema SHALL reject every property outside the seven required properties and optional `expires_at`.
- The `scope_exclusion` schema SHALL declare no approval-status or score property.
- The module SHALL export `scope_exclusion` and ship a skeleton that validates.
- The manifest entry for `scope_exclusion` SHALL project only the seven required `section_body` locators and the `required: false` `section_body` locator for `## Expires at`. Frontmatter identity SHALL remain available as document metadata.
- An authored exclusion with no `## Responsible` section SHALL fail validation with `semantic.record-invalid` naming `responsible`.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-016-AC-1 | `ScopeExclusion.json` requires exactly `set`, `clause`, `responsible`, `rationale`, `decision`, `decision_owner` and `approval_ref`, permits optional `expires_at`, rejects every other key, and `scope_exclusion` appears in the manifest `exports`. | Test |
| FR-016-AC-2 | A record without `responsible`, `decision_owner` or `approval_ref`, with either identifier not a `SemanticId`, or with empty `rationale` or `approval_ref` fails validation. | Test |
| FR-016-AC-3 | Each of `delegated`, `accepted_risk`, `temporary_exception` and `not_applicable` is accepted as `decision`; any other value is rejected. `temporary_exception` without `expires_at` and any other value with `expires_at` are rejected. | Test |
| FR-016-AC-4 | The `scope_exclusion` skeleton validates with no `semantic.record-invalid` and has no placeholder token. Removing any required section makes validation fail naming the corresponding key. | Test |
| FR-016-AC-5 | The empty record `{}` fails `ScopeExclusion.json`. | Test |
| FR-016-AC-6 | The manifest data projection consists of seven required `section_body` locators for the required headings and one optional `section_body` locator for `## Expires at`. | Test |
| FR-016-AC-7 | With a bundle package supplied, bare bundle ids in `## Responsible` and `## Decision owner` validate. A qualified identity in either heading fails with a pattern finding naming the corresponding key, even when the identity resolves in the bundle. An id for an artifact outside the bundle fails resolution. | Test |
| FR-016-AC-8 | With bundle artifacts `COMP-001` and `SEC-OWNER-001`, the `scope_exclusion` skeleton validates. `quire extract --semantic` returns exactly `set`, `clause`, `responsible`, `rationale`, `decision`, `decision_owner`, `approval_ref` and `expires_at` in the semantic record, with the authored values and the two references resolved to their bundle identities. `quire parse` returns the authored `id`, `title`, `type` and `object` in `frontmatter`. | Test |
| FR-016-AC-9 | An expiry `2026-11-14T12:00:00Z` validates, while empty expiry, `tomorrow`, and `2026-11-14T12:00:00` fail validation; an explicit numeric UTC offset is also accepted. | Test |
| FR-016-AC-10 | A complete exclusion with decision `not_applicable` and no `## Expires at` validates, and `quire extract --semantic` returns exactly the seven required keys with the authored values. The same document with a blank or missing `## Rationale`, a missing `## Decision owner`, or an `## Expires at` value fails validation. `ScopeExclusionNotApplicable.json` accepts that record and refuses it with `expires_at` or with another decision. | Test |

## Dependencies

- **Upstream**: [FR-003](./FR-003-semantic-manifest-contract.md), [FR-004](./FR-004-role-schemas.md), [FR-005](./FR-005-executable-skeletons.md), [FR-014](./FR-014-control-mappings-are-clause-references.md); `agent-ix/quire-rs` FR-081; `agent-ix/quoin` FR-040
- **Downstream**: `agent-ix/quoin` FR-173
