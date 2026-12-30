---
id: FR-026
title: "A threat_model states its method, who led it, its scope and the threats considered"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/US-001"
    type: "implements"
  - target: "ix://agent-ix/spec-objects-security/FR-003"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-security/FR-004"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-security/FR-005"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-security/FR-006"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-security/FR-025"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-security/NFR-005"
    type: "constrained_by"
---
# FR-026: A threat_model states its method, who led it, its scope and the threats considered

## Description

The model already records what data each connection carries, which trust boundaries it crosses, where data lands and which
controls protect it. The module already has `threat`, `control`, `risk` and `asset`. Nothing yet says which part of the model
a person has analysed for threats, so no rule can ask "was this crossing considered?". The module SHALL add a
`threat_model` object type that scopes an analysis to model elements and names the threats it considered.

A `threat_model` is a document a person writes. It does not generate threats, rate them or conclude that a system is secure.
The method names a free, public technique: STRIDE applied per element or per interaction, as described in OWASP's free
threat-modelling guidance and in NIST SP 800-154 (free). This requirement names and quotes no paywalled standard.

The `scopes` verb is a security-owned relation distinct from ISO's `covers` requirement-coverage edge. This module's
`edge_types` block declares `scopes` for model elements and `considers` for threats; neither relation aliases the ISO verb. The objects `connection`, `data_sink` and `part`, and the `crosses` edge, are owned by
`agent-ix/spec-objects-architecture` (PR #51 / PLAT-1532 and PR #52 / PLAT-1440); `trust_boundary` is declared by this
module. This requirement names no requirement id for the architecture objects until those land.

## Inputs

- A `threat_model` document: frontmatter `id`, `title`, `type: threat_model`, `object: threat_model`, `method`,
  `reviewed_by`; edges `scopes` and `considers`; body sections `## Scope`, `## Assumptions`, `## Out of scope`.
- The `ThreatModel` model in `typespec/main.tsp` and the `threat_model` entry of `spec_objects_security/manifest.yaml`.

## Outputs

- The closed enum `ThreatModelMethod`, emitted as `spec_objects_security/schemas/ThreatModelMethod.json`, with exactly the
  members `stride_per_element` and `stride_per_interaction`.
- The record schema `ThreatModel.json` and an open frontmatter schema `ThreatModelFrontmatter.json`, referenced by the
  `threat_model` manifest entry through `frontmatter_schema_ref`.
- A `threat_model` manifest entry and a `threat_model` template `spec_objects_security/templates/threat_model.md`.

## Behavior

### Frontmatter

- `ThreatModel` SHALL require `method`, a `ThreatModelMethod`, and `reviewed_by`, a non-empty string naming the person who
  led the analysis.
- `ThreatModelMethod` SHALL be a closed enum of exactly `stride_per_element` and `stride_per_interaction`, with no `unknown`
  or `none` member. A value outside it, such as `guesswork`, SHALL fail validation with a located message.
- A `threat_model` with no `reviewed_by`, or with an empty `reviewed_by`, SHALL fail validation.
- The schema SHALL carry no `default` for `method` or `reviewed_by`, and the module SHALL NOT fill either from git history,
  a tool identity or any other field.
- Frontmatter `method` and `reviewed_by` SHALL be the sole authored source of each.

### Edges

- The module manifest SHALL declare `scopes` and `considers` in `edge_types`. The security `scopes` edge is distinct from
  ISO's `covers` edge, whose target is a requirement and whose source is a test or matrix. Removing either security edge
  declaration SHALL make loading a rule that uses it fail naming the verb; ISO's `covers` declaration SHALL NOT satisfy it.
- The `threat_model` manifest entry SHALL list `allowed_links.scopes: [part, connection, data_sink, trust_boundary]` and
  `allowed_links.considers: [threat]`. [FR-084](./FR-084-threats-name-links-between-systems.md) adds a role to `scopes`.
- A `threat_model` SHALL declare at least one `scopes` edge. A `threat_model` with no `scopes` edge SHALL fail validation,
  because a model that scopes nothing has no analyzed elements.
- A `considers` edge MAY be absent. A model that scopes an element and considers no threat is the case the completeness rules
  of [FR-027](./FR-027-threat-treatment-and-completeness-rules.md) report.
- A `scopes` edge to a document that is not a `part`, `connection`, `data_sink`, `trust_boundary` or a record with that role, and a `considers` edge
  to a document that is not a `threat`, SHALL be refused with a link diagnostic.

### Body

- A `threat_model` SHALL carry the level-2 sections `## Scope`, `## Assumptions` and `## Out of scope`, each non-empty free
  text. A missing or empty section SHALL fail validation.
- The module SHALL NOT parse these sections into facts. They are for a reader.

### Template

- The `threat_model` template SHALL show every required key and section and SHALL validate with zero errors.

### Exports

- `threat_model` is one of the thirty-nine object types. `semantic.exports` SHALL name it ([FR-003](./FR-003-semantic-manifest-contract.md)),
  and it is one of the thirty-nine types covered by the schema, template and no-default contracts of
  [FR-004](./FR-004-role-schemas.md), [FR-005](./FR-005-executable-skeletons.md) and
  [FR-006](./FR-006-security-safe-declarations.md).

## Rationale

A committed `threat_model` or `threat` document is person-authored; the module does not distinguish a document by author, and
a draft outside the corpus is never loaded. This is context for [NFR-005](../non-functional/NFR-005-threats-ratings-and-acceptance-are-person-authored.md),
not a testable obligation of this requirement.

## Out of scope

- Generating threats by machine (STRIDE per element) and any default `considers` list.
- Rating a threat. `likelihood` and `impact` stay on `risk`, as written by a person.
- Runtime monitoring of a threat.
- The completeness rules and the acceptance of an untreated threat: [FR-027](./FR-027-threat-treatment-and-completeness-rules.md).
- The generated report: quoin FR-202.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-026-AC-1 | A `threat_model` with `method: stride_per_element`, `reviewed_by: "A. Person"`, one `scopes` edge to a `connection`, one `considers` edge to a `threat` and the three body sections validates with zero errors; so does the template. | Test |
| FR-026-AC-2 | `method: guesswork` fails `quire validate` with a message naming `method`. `ThreatModelMethod.json` has exactly the two members and no `unknown` or `none`. | Test |
| FR-026-AC-3 | A `threat_model` with no `reviewed_by` fails validation naming `reviewed_by`; one with `reviewed_by: ""` fails. | Test |
| FR-026-AC-4 | A `threat_model` with no `scopes` edge fails validation. One with `scopes` edges to a `part`, a `connection`, a `data_sink` and a `trust_boundary` validates without a link diagnostic. | Test |
| FR-026-AC-5 | A `scopes` edge to a `risk` and a `considers` edge to a `control` each yield a link diagnostic naming the edge. A `threat_model` with `scopes` and no `considers` validates. | Test |
| FR-026-AC-6 | A `threat_model` missing `## Assumptions`, and one whose `## Out of scope` is empty, each fail validation naming the section. | Test |
| FR-026-AC-7 | `ThreatModel.json` carries no `default` for `method` or `reviewed_by`, and an extracted record has no `method` or `reviewed_by` key the author did not write. | Test |
| FR-026-AC-8 | No manifest entry, rule text, template or README added by this requirement names or quotes a paywalled standard; the only sources named are STRIDE, OWASP's free threat-modelling guidance and NIST SP 800-154. | Inspection |
| FR-026-AC-9 | The security manifest declares `scopes` and `considers`; ISO's `covers` remains a separate requirement-coverage edge. Removing either security declaration makes loading fail naming that verb. | Test |
| FR-026-AC-10 | `semantic.exports` names `threat_model`; `ThreatModel.json` is emitted without `default` keys; the `threat_model` template validates; the empty record `{}` fails `ThreatModel.json`. | Test |

## Dependencies

- **Upstream**: [FR-004](./FR-004-role-schemas.md), [FR-005](./FR-005-executable-skeletons.md),
  [FR-006](./FR-006-security-safe-declarations.md), [FR-025](./FR-025-control-safeguards-and-starter-flow-rules.md);
  security owns `scopes` for model-element scope; spec-artifacts-iso owns `covers` for test/matrix requirement coverage; spec-objects-architecture owns `part`, `connection`, `data_sink`
  (PLAT-1532, PLAT-1440, PR #51/#52).
- **Downstream**: [FR-027](./FR-027-threat-treatment-and-completeness-rules.md), quoin FR-202, PLAT-1543.
