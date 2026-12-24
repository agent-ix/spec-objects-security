---
id: FR-041
title: "The module ships a CRA technical documentation profile and declaration template"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-040"
    type: "extends"
  - target: "ix://agent-ix/quoin/FR-244"
    type: "references"
---
# FR-041: The module ships a CRA technical documentation profile and declaration template

## Description

The module ships a Quoin submission profile for CRA technical documentation (Annex VII).
It lays out the clause set from [FR-040](./FR-040-cra-clause-set.md) over the existing dossier
documents. The manufacturer's technical documentation also needs records Quoin cannot
produce, including the original machine-readable SBOM, risk applicability decisions, market
and user information, regulatory submissions, assessment route evidence and the completed
declaration of conformity. The profile identifies those items as client provided.

## Behavior

- The module SHALL ship `submissions/eu-cra-2024-2847.yaml`, using
  `submission-profile-v1`, with every clause of the CRA set referenced exactly once.
- Sections SHALL name registered document kinds including the threat model, software
  description, architecture, SOUP list, anomalies, vulnerability management plan,
  verification report and release record. Each section SHALL name the additional
  Annex VII material or other manufacturer evidence that those records alone do not provide.
  The SOUP list supports component review; the manufacturer supplies the machine-readable
  SBOM.
- One section SHALL hold Article 13(21)–(23): correction, withdrawal or recall of a product that
  does not conform, answers to market surveillance authorities, and the notice before operations
  end. Its evidence is client provided.
- The `incident-reporting` section SHALL name the `exposure-report` document kind
  (`DOS-EXP`), the page of potential and observed exposure for an incident or affected
  release. The manufacturer supplies the exposure request to the package consumer (FR-070);
  the profile supplies none.
- Class-specific conformity routes SHALL have separate sections so a selected class marks
  only the relevant class routes as applicable.
- The submission profile SHALL NOT declare that a requirement is satisfied. With the
  repository's source-profile evaluation supplied, the package index of the package consumer
  (FR-070) shows the section
  applicability and missing or incomplete evidence; conditional requirements remain
  for the manufacturer to evaluate.
- The module SHALL ship `submissions/eu-cra-2024-2847-declaration-of-conformity.md` as a
  blank human-completed template covering Annex V points 1–8, including the conformity
  assessment and signature fields. The template SHALL leave the conformity statement,
  responsibility statement and signature to the manufacturer or authorized signatory.
  A blank template is never evidence of a signed declaration.
- The npm archive SHALL include the clause set, source profile, submission profile and
  declaration template.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-041-AC-1 | All profile clause references resolve to the exact CRA set version and cover every CRA clause exactly once. Each section has evidence or a client-provided item, and class routes have distinct sections. | Test |
| FR-041-AC-2 | The declaration template contains blank fields for Annex V points 1–8, with no prefilled responsibility statement, conformity claim or signature. | Test |
| FR-041-AC-3 | The npm archive includes all four shipped CRA files with their source contents. | Test |
| FR-041-AC-4 | A repository declaring `cra-product-class: important-class-ii` exports a CRA technical documentation bundle marking the class II route applicable, the class I route outside the profile and missing release and SBOM evidence as gaps. | Test |
| FR-041-AC-5 | The submission profile names `exposure-report` in its `incident-reporting` section and in no other section. | Test |

The page [submission package tests](../../tests/data/submission-acceptance.md) says
how to run the test and records the last complete run.

## Dependencies

- **Upstream**: FR-040, quoin FR-244–FR-246.
