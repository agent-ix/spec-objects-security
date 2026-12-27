---
id: FR-023
title: "A data_classification states its regulated-data categories as a list separate from its confidentiality level"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/US-001"
    type: "implements"
  - target: "ix://agent-ix/spec-objects-security/FR-004"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-security/FR-006"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-security/FR-043"
    type: "references"
  - target: "ix://agent-ix/quoin/FR-275"
    type: "references"
  - target: "ix://agent-ix/quire-rs/FR-011"
    type: "references"
  - target: "ix://agent-ix/quire-rs/FR-069"
    type: "depends_on"
  - target: "ix://agent-ix/quire-rs/FR-081"
    type: "references"
---
# FR-023: A data_classification states its regulated-data categories as a list separate from its confidentiality level

## Description

A `data_classification` has a confidentiality `level` but says nothing about which regulated kind of data it describes, so
nothing can state that a flow carries health data. The module SHALL let a person state, on a `data_classification`, the
regulated-data categories its data belongs to: `health`, `personal` and `financial`. A fourth category,
[`physical_operation`](#physical_operation), classifies an asset that is physical equipment, or a control system that commands
it, and not data. The categories are a separate axis from `level`. Health data may be `confidential` or `restricted`; the
module defines no consistency rule between the two. The axis extends the existing `data_classification`; no parallel object
type is added.

The category names are generic. `personal` and `health` take their meaning from public law: "personal data" and "data
concerning health" in GDPR Art 4(1), Art 4(15) and Art 9, and "protected health information" in HIPAA, 45 CFR 160.103. This
requirement itself defines [`physical_operation`](#physical_operation). It names and quotes no paywalled standard.

The `carries` edge that puts a classification on a connection is owned by `agent-ix/spec-objects-architecture` FR-013. The
trust-boundary crossing edge on a connection is owned by PLAT-1532. Boundary-crossing rules, denials and sinks are
[out of scope](#out-of-scope).

### `physical_operation`

**Meaning.** This requirement defines the category. What is at stake is control of physical equipment, or harm through its
physical operation: someone who can command, configure or disable the asset can change what the equipment does in the world,
or stop it.

**When an author uses it.** For the classification of an asset that is physical equipment, or a control system that commands
it, such as a turbine and its controller. A computer that only stores or processes data does not get the category. The asset
links to that classification with `references`. The category does not say that the asset holds regulated data. Data that the
equipment produces, such as telemetry, does not get the category because of its origin; its author states it only when access
to that data also gives control of the equipment. An asset that is in the category and also holds personal data states both
categories.

**Basis.** The basis only names a law that the category relates to: Article 21(1) and (2) of Directive (EU) 2022/2555 (NIS2),
as this module's clause set `eu/nis2-2024-2690@2024-10-17-data2` ([FR-043](./FR-043-nis2-risk-management-and-reporting.md))
summarizes them in clauses 21.1 and 21.2: proportionate security measures that reduce service impacts, and an all-hazards
approach that safeguards systems and their physical environment. The directive does not define or require this category.
Naming it does not say that it applies to an asset or its operator, and is no legal conclusion.

Status of this basis: not independently verified; authored and reviewed by AI agents.

## Inputs

- A `data_classification` document whose frontmatter may carry `regulated_categories` or `no_regulated_categories`.
- The `DataClassification` model in `typespec/main.tsp`.

## Outputs

- The closed enum `RegulatedDataCategory` with exactly `health`, `personal`, `financial`, `physical_operation`, emitted as
  `spec_objects_security/schemas/RegulatedDataCategory.json`.
- Two optional keys on the `DataClassification` record and schema: `regulatedCategories` and `noRegulatedCategories`.
- A `frontmatter_field` locator for each of them on the `data_classification` manifest entry.

## Behavior

- The module SHALL declare `RegulatedDataCategory` as a closed enum whose members are exactly `health`, `personal`,
  `financial` and `physical_operation`, in that order.
- `RegulatedDataCategory` SHALL have no member for "unknown" and none for "no category". Adding a member is a spec change.
- `DataClassification` SHALL admit an optional `noRegulatedCategories` whose only value is `true`. It is a person's statement
  that no category of the vocabulary applies to the class. Its authored source is the frontmatter key
  `no_regulated_categories`, read with a `frontmatter_field` locator that has `required: false`.
- The absence of both keys SHALL mean that the categories are not stated. It SHALL NOT mean that no category applies. So a
  classification that was valid before this statement existed stays valid and keeps its record.
  [FR-025](./FR-025-control-safeguards-and-starter-flow-rules.md) reports it when a connection, a sink or a data field carries it.
- Validation SHALL refuse `no_regulated_categories` with another value than `true`, and the two keys together. An empty list
  and a `regulated_categories` key without a value SHALL stay refused, so neither can be read as "none".
- `DataClassification` SHALL admit an optional `regulatedCategories`, a `RegulatedDataCategory[]` with at least one item and
  unique items.
- The `data_classification` manifest entry SHALL extract the frontmatter list `regulated_categories` into
  `regulatedCategories` with a `frontmatter_field` locator that has `required: false`. The located value is already a list,
  so the locator sets no `multiple: true`, which would wrap the list in a second array (see Engine impact).
- Frontmatter `regulated_categories` SHALL be the sole authored source of the categories. The module SHALL NOT accept a
  section form such as a `## Regulated Categories` section or a `## Properties` row for them, and the schema property
  `regulatedCategories` SHALL NOT be a record-sections key. The authored source of `level` stays as it is: its
  `## Properties` table row.
- When a `## Regulated Categories` section appears without frontmatter `regulated_categories`, validation SHALL report an
  error diagnostic `semantic.feature-not-extractable` saying that `regulatedCategories` is read from frontmatter,
  not from a section; the section data is never silently
  dropped.
- When a `## Regulated Categories` section and frontmatter `regulated_categories` both appear, validation SHALL report a
  warning, and the record SHALL use only the frontmatter list.
- `level` SHALL stay as it is, independent of the categories.
- `health` SHALL NOT imply `personal`; the author states each category.
- `physical_operation` SHALL reach a record only as an author states it. The module SHALL NOT derive it from an asset's kind,
  name, clauses or links, nor from a `characteristics` token such as `industrial:turbine_identifier`.
- No starter flow rule of [FR-025](./FR-025-control-safeguards-and-starter-flow-rules.md) selects `physical_operation`; those
  rules are about health and personal data.
- The schema SHALL carry no `default` for `regulatedCategories`
  ([NFR-004](../non-functional/NFR-004-regulated-categories-and-level-are-never-derived.md)).
- The `data_classification` template SHALL show `regulated_categories` in its frontmatter and validate with zero errors.

## Engine impact

A quire-rs change is required, owned by PLAT-1441. Current quire-rs does not validate `body_extraction` values against the
semantic `data_schema` (quire-rs FR-011 defines the extraction, and `data_schema` runs over the semantic declaration record),
and the frontmatter projection of quire-rs FR-069 keeps the authored key, `regulated_categories`. Against the closed
`DataClassification` schema that key is an unknown property, and `regulatedCategories` is never filled. So FR-069 (or the
quire-rs requirement that owns the projection) must map the frontmatter key `regulated_categories` into the extracted
`regulatedCategories` key before closed-schema validation, so that `enum`, `minItems` and `uniqueItems` apply to the list and
a bad member is reported with its path.

The module has `record-sections` enabled (FR-003), and by default quire-rs FR-081 reads a `## Regulated Categories` section
into any readable schema property of that name, which would accept a section form of `regulatedCategories`. The engine SHALL
therefore make `regulatedCategories` a frontmatter-owned key in this module, using the module-scoped ownership mechanism of
quoin FR-123. This is module-scoped ownership, not a precedent from the FR-075 systems members. The engine SHALL report the
two section cases as stated in Behavior: an error (`semantic.feature-not-extractable`, saying that `regulatedCategories` is
read from frontmatter, not from a section) for a
section without frontmatter, and a warning for a section alongside frontmatter, with the record using only the frontmatter
list. The engine changes and their test cases (a valid list, an unknown member, an empty list, a duplicated member, an absent
field, a section-only error and a section-plus-frontmatter warning) are delivered by PLAT-1441. This requirement does not
promise that code. FR-023-AC-1 to AC-3 and AC-6 to AC-10 hold only once the engine work lands.

The `multiple: true` setting named in the ticket's design notes would produce a list inside a list and is therefore not
used. Section forms are handled by the owned-key rule above.

## Out of scope

- Boundary-crossing rules, denials and sinks (the LLM prompt and tool call): PLAT-1533, PLAT-1535, PLAT-1537, PLAT-1538.
- The trust-boundary crossing edge on a connection: PLAT-1532 owns it.
- Records of processing: PLAT-1657. The threat-model artifact: milestone M3.
- Any automatic derivation of category or level from field names, data schemas or code.
- A consistency rule between category and `level`.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-023-AC-1 | A classification with `regulated_categories: [health]` passes `quire validate`, and its extracted record carries `regulatedCategories: ["health"]` (a flat list, not a nested one). | Test |
| FR-023-AC-2 | A classification with `regulated_categories: [medical]` fails `quire validate` with a located message naming `regulated_categories` (or `regulatedCategories`) and the value `medical`. | Test |
| FR-023-AC-3 | A classification with `regulated_categories: []` fails validation, and one with a duplicated member (`[health, health]`) fails validation. | Test |
| FR-023-AC-4 | A classification without the field validates, and its record has no `regulatedCategories` key. No default is filled in. | Test |
| FR-023-AC-5 | `RegulatedDataCategory.json` has exactly the members `health`, `personal`, `financial`, `physical_operation`, in that order, and no `unknown` member. | Test |
| FR-023-AC-6 | `[health, personal]` and `[financial]` validate; a classification with `level: restricted` and `regulated_categories: [health]` validates, and one with `regulated_categories: [health]` and no `personal` validates, so neither axis implies the other. | Test |
| FR-023-AC-7 | The `data_classification` locator for `regulated_categories` has `required: false` and no `multiple: true`. | Inspection |
| FR-023-AC-8 | The `data_classification` template shows `regulated_categories` and validates with zero errors. | Test |
| FR-023-AC-9 | A classification with a `## Regulated Categories` section and no frontmatter `regulated_categories` fails `quire validate` with an error diagnostic `semantic.feature-not-extractable` saying that `regulatedCategories` is read from frontmatter, not from a section. `quire extract --semantic` over the document exits non-zero with the same diagnostic and prints no record, so no `regulatedCategories` key reaches a consumer. | Test |
| FR-023-AC-10 | A classification with a `## Regulated Categories` section and frontmatter `regulated_categories: [health]` reports a warning, and the extracted record carries `regulatedCategories: ["health"]` from the frontmatter only. | Test |
| FR-023-AC-11 | A classification with `regulated_categories: [physical_operation]` validates, and its record carries `regulatedCategories: ["physical_operation"]`. A turbine asset that references it validates. A turbine-named classification that does not state the category has no `regulatedCategories` key. | Test |
| FR-023-AC-12 | `quoin policy-analysis generate --watch physical_operation` (quoin FR-275), run over an authored policy with a turbine asset of that category and an asset without it, emits a question for each mapped role and verb without a direct grant on the turbine, and none for the other asset. A `--watch` value outside the vocabulary is refused with a message that lists all four members. | Test |
| FR-023-AC-13 | A classification with `no_regulated_categories: true` validates, and its record carries `noRegulatedCategories: true` and no `regulatedCategories` key. The record of a classification with neither key has neither. | Test |
| FR-023-AC-14 | Each of these fails validation with a located message: `no_regulated_categories: false`, `no_regulated_categories: true` together with `regulated_categories: [health]`, and `regulated_categories` without a value. | Test |

## Dependencies

- **Upstream**: [FR-004](./FR-004-role-schemas.md), [FR-006](./FR-006-security-safe-declarations.md); quire-rs FR-069 with the
  frontmatter-to-`regulatedCategories` mapping, and FR-081 with `regulatedCategories` frontmatter-owned (quoin FR-123), delivered by the PLAT-1441 engine work; [FR-043](./FR-043-nis2-risk-management-and-reporting.md), the clause set that the basis of `physical_operation` names
- **Constrained by**: [NFR-004](../non-functional/NFR-004-regulated-categories-and-level-are-never-derived.md)
- **Downstream**: `agent-ix/spec-objects-architecture` FR-013 (the `carries` edge); PLAT-1440, PLAT-1441, PLAT-1532 (these tickets block on this spec)
