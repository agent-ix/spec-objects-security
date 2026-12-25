---
id: FR-048
title: "A DPIA records a person's assessment and the processing it covers"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-028"
    type: depends_on
  - target: "ix://agent-ix/spec-objects-security/FR-021"
    type: depends_on
---
# FR-048: A DPIA records a person's assessment and the processing it covers

## Description

The module SHALL let people record a data protection impact assessment (DPIA)
for processing they assess as high risk. The DPIA records the processing
activity and data-flow model elements it covers, the risks identified, planned
or adopted measures, the data protection officer's advice, and the person's
sign-off. These are authored statements and decisions. The module SHALL check
that the record is complete and linked; it SHALL NOT decide that processing is
high risk, assess a risk, judge a measure, generate DPO advice, or approve the
assessment.

## Inputs

- A Markdown object with `type: dpia` and non-empty person-authored `risks`, `measures`, `dpo_advice` and `sign_off` frontmatter fields.
- A `Dpia` TypeSpec model and generated frontmatter schema.
- An `assesses` relationship to one or more `processing_activity` objects.
- A `scopes` relationship to one or more `connection`, `data_sink` or `part` objects.
- Required frontmatter fields `risks`, `measures`, `dpo_advice` and `sign_off`, each carrying a non-whitespace person-authored string.

## Outputs

- An exported `dpia` object type, its generated schemas, manifest entry and skeleton.
- A required-relation check for processing activities and data-flow elements.
- Authored fields and sections available to downstream GDPR report profiles.

## Behavior

- `assesses` SHALL target `processing_activity`; `scopes` SHALL target `connection`, `data_sink` or `part`.
- Each DPIA frontmatter relationship SHALL be of type `assesses` or `scopes` and SHALL carry no key other than `target`, `type` and `cardinality`.
- A DPIA SHALL link to at least one processing activity and at least one data-flow element.
- The `risks`, `measures`, `dpo_advice` and `sign_off` frontmatter fields SHALL each be a non-whitespace authored string. Omitting a field or supplying an empty or whitespace-only value SHALL fail validation with a diagnostic naming that field.
- The module SHALL preserve the authored text and links. It SHALL NOT infer content, status, identity, adequacy or approval.
- A DPIA MAY state `object: dpia`, as every other record of this module can. A consumer that checks one record needs it to know that the data schema applies.
- A missing, empty or whitespace-only required frontmatter field SHALL fail validation with a located diagnostic. A missing required relation SHALL produce a located completeness finding. An invalid target kind or missing target SHALL fail validation with a located link diagnostic.
- A DPIA skeleton and a valid corpus example SHALL demonstrate the complete record and valid links.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-048-AC-1 | The module exports `dpia`; its schema and complete skeleton validate. | Test |
| FR-048-AC-2 | A complete DPIA with `assesses` and `scopes` links validates and extraction preserves the authored links and text. | Test |
| FR-048-AC-3 | Missing, empty or whitespace-only `risks`, `measures`, `dpo_advice` or `sign_off` frontmatter fails validation with a located diagnostic naming the field. | Test |
| FR-048-AC-4 | Omitting the `assesses` link or all `scopes` links produces a located completeness finding; an `assesses` link to a non-processing-activity, a `scopes` link to a non-data-flow object, and either link to a missing target each fail with a located link diagnostic. | Test |
| FR-048-AC-5 | Authored text and links remain unchanged; no risk rating, measure adequacy, DPO advice, author, decision or approval is generated. | Test |
| FR-048-AC-6 | The object is available as authored evidence for a downstream GDPR report profile; this module adds no report-generation or legal-conformance decision. | Inspection |
| FR-048-AC-7 | A DPIA frontmatter relationship of a type other than `assesses` or `scopes`, or with a key other than `target`, `type` and `cardinality`, fails the frontmatter schema. | Test |
| FR-048-AC-8 | A DPIA with `object: dpia` validates, and one that names another type there is refused. | Test |

## Dependencies

- **Upstream**: [FR-028](./FR-028-processing-activity.md) defines processing activities; the architecture module defines `connection`, `data_sink` and `part`.
- **Downstream**: Quoin's GDPR report profile (PLAT-2398) can include the extracted DPIA evidence.
