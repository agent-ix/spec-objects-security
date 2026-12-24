---
id: FR-074
title: "A categorisation, zone, conduit and responsibility record what a person decided"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/US-001"
    type: implements
  - target: "ix://agent-ix/spec-objects-security/FR-002"
    type: depends_on
---
# FR-074: A categorisation, zone, conduit and responsibility record what a person decided

## Description

The module SHALL let people record, for any industrial or other system, whether
an asset is in the scope of a regulatory scheme and at what impact rating, the
security zones and conduits with their target security levels, and the security
role and duties of each party. These are authored statements. The module SHALL
NOT derive a rating, a level, a role or a duty, and SHALL NOT judge one.

The records serve assets of any kind. They replace neither `asset`, which
declares what is protected, nor `trust_boundary`, which declares a boundary and
its trust level, nor the access grants of `role` and of the Governance
`role_assignment`.

## Inputs

- A Markdown object with `type` equal to one of the four object types, whose
  frontmatter carries the facts.

## Outputs

- The exported object types `asset_categorisation`, `security_zone`,
  `security_conduit` and `security_responsibility`, their schemas
  `AssetCategorisation`, `SecurityZone`, `SecurityConduit` and
  `SecurityResponsibility`, and one template each.
- The support schemas `RecordDate`, `ScopeDetermination`, `ImpactRating`,
  `TargetSecurityLevel` and `PartyRole`.

## Behavior

- Every record SHALL have a non-blank `id` and `title` and the `type` of its
  object type, MAY have `object`, equal to that `type`, and SHALL admit no other
  key that its row below does not list.
- A fact that is not known SHALL be left out, or stated as the `unknown` member
  where the key is required. The module SHALL supply no default.
- A date SHALL be a calendar day written `YYYY-MM-DD`. A reference to another
  object SHALL be a qualified `SemanticId`.
- A list SHALL have at least one entry when present.

| Object type | Required keys | Optional keys |
|---|---|---|
| asset_categorisation | `asset`, `determination`: `in_scope`, `out_of_scope` or `unknown`; `impact_rating`: `high`, `medium`, `low`, `none` or `unknown` | `scheme`, `criteria` (list), `decided_on`, `decided_by` |
| security_zone | `target_level`: `level_1`, `level_2`, `level_3`, `level_4` or `unknown` | `assets`, `boundaries` (both lists of references), `decided_on`, `decided_by` |
| security_conduit | `target_level` | `zones`, `connections` (both lists of references), `decided_on`, `decided_by` |
| security_responsibility | `party`, `party_role`: `asset_owner`, `service_provider`, `product_supplier` or `unknown` | `duties` (list), `assets` (list of references), `decided_on`, `decided_by` |

- A categorisation with `determination: out_of_scope` SHALL have
  `impact_rating: none`. One with `determination: unknown` SHALL have
  `impact_rating: unknown`.
- `scheme` names the regulation or standard under which the asset was
  categorised, in the words of the author.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-074-AC-1 | The module exports the four object types; each template validates, and extraction holds the authored values unchanged. | Test |
| FR-074-AC-2 | A record without a required key, with a value outside a vocabulary, with a blank string, a day that no calendar has, a bare reference, an empty list or a key that is not listed fails validation. | Test |
| FR-074-AC-3 | A categorisation whose `impact_rating` contradicts its `determination` fails validation. | Test |
| FR-074-AC-4 | A record that states only its required keys validates, and its extracted record holds no other fact. | Test |

## Dependencies

- **Upstream**: [FR-002](./FR-002-emitted-json-schemas.md) defines the emitted schemas.
- **Downstream**: an audit of a system reads these records. A person's signature
  over a record is an attestation that this module does not make.
