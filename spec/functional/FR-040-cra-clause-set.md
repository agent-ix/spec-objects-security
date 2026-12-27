---
id: FR-040
title: "The module declares the EU Cyber Resilience Act clause set"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-017"
    type: "extends"
  - target: "ix://agent-ix/spec-objects-security/FR-020"
    type: "depends_on"
  - target: "ix://agent-ix/quire-rs/FR-083"
    type: "depends_on"
---
# FR-040: The module declares the EU Cyber Resilience Act clause set

## Description

The module ships a citation-only clause set for manufacturers of products with digital elements
under [Regulation (EU) 2024/2847](https://eur-lex.europa.eu/eli/reg/2024/2847/oj/eng)
(Cyber Resilience Act, CRA, published 20 November 2024). The set covers Annex I Parts I and II,
the obligations of manufacturers in Article 13, reporting in Article 14, technical documentation
in Article 31 and Annex VII, conformity assessment routes in Article 32 and the declaration under
Article 28 and Annex V.

It is a selection. It holds each paragraph of Articles 13, 14, 28, 31 and 32 that puts a duty on
the manufacturer, and Article 32(5) as a permitted route. It does not hold the other articles,
some of which also bind a manufacturer, such as Article 23 on identifying other economic
operators and Article 30 on the CE marking. Its `scope` names every omitted provision with the
reason ([FR-065](./FR-065-clause-pack-scope.md)).

The set is an evidence checklist for the cited edition. A manufacturer determines whether the
CRA applies, selects the applicable product category (Articles 7–8 and Annexes III–IV), and
assesses the conditions and exceptions in the Regulation. In particular, the cybersecurity
risk assessment determines the relevance and implementation of each Annex I Part I(2)
requirement. A binding clause means it belongs in the manufacturer's assessment. It does not
establish that the legal obligation is triggered in a particular incident, achieved, or in force
on a particular date. Articles 69 and 71 give the application dates, which the set records as
reference metadata ([FR-068](./FR-068-cra-application-dates.md)). Changes to the legislation, special regimes, event triggers and the reporting
clock are outside this edition's applicability calculation.

## Behavior

- The manifest `clause_sets` list SHALL name `clauses/eu-cra-2024-2847.json`,
  keyed `eu/cra-2024-2847@2024-11-20-data2`.
- The set SHALL use the cited article or annex provision as each clause id, short original
  titles and no reproduced legislative text. It SHALL include every numbered or lettered
  requirement of Annex I Parts I and II, Annex V and Annex VII, Article 13(1)–(9) and (12)–(23),
  Article 14(1)–(8), Article 28(1)–(4), Article 31(1)–(4) and Article 32(1)–(5) and (5a). Article 32(5a) and the wording of Articles 13(4)
  and 31(3) are those of Regulation (EU) 2025/327, Article 104 ([FR-068](./FR-068-cra-application-dates.md)).
  Article 32(5a) SHALL be a mandatory clause for all four classes; whether a product is classified as
  an EHR system is a question for the manufacturer, and the clause title SHALL name the condition.
- Every other provision SHALL be in the omissions of the set's `scope`. Article 13(10)
  is omitted because it permits and does not require. Article 13(11) is omitted because public
  archives of old versions are voluntary. A manufacturer that keeps one must clearly inform its
  users about the risks of unsupported software, and the scope SHALL say so. Article 13(24) and
  (25), Article 14(9) and (10), Article 28(5), Article 31(5) and Article 32(6) are omitted
  because they address the Commission or authorities.
- Article 14(5) SHALL be a mandatory clause: a manufacturer applies its two tests of severity to
  decide whether Article 14(3) requires a notification.
- The set SHALL declare the `cra-product-class` dimension with values `ordinary`,
  `important-class-i`, `important-class-ii` and `critical`. These correspond to products
  outside the Annex III/IV categories, Annex III class I, Annex III class II and Annex IV.
- Article 32(2), (3) and (4) SHALL bind for their respective classes only.
  Article 32(1) SHALL bind for all four classes. Article 32(5) SHALL be a permitted route for the two
  important classes, subject to the manufacturer's assessment of the statutory conditions.
  Without a valid product class, the class-specific routes remain unresolved.
- Common requirements SHALL bind across all four classes. The class dimension SHALL NOT
  suppress the Annex I, Article 14, Annex V or Annex VII assessment obligations. Conditions
  such as hardware illustrations, risk relevance, requests by authorities and notified
  body involvement remain questions for the manufacturer to resolve.
- The source profile `profiles/eu-cra-2024-2847.yaml` SHALL select the exact CRA set key.
  It SHALL leave the product class unset so a repository's source-profile selection
  declares the class expressly.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-040-AC-1 | The manifest and source profile select the exact CRA clause set and the set carries the official source, original titles and citation-only structure. | Test |
| FR-040-AC-2 | The declared ids cover the Annex I, V and VII provisions, Article 13(1)–(9) and (12)–(23), Article 14(1)–(8), Article 28(1)–(4), Article 31(1)–(4) and Article 32(1)–(5) and (5a), and no other provision. Each clause references a declared expected output. | Test |
| FR-040-AC-3 | Quire evaluates common clauses as binding for all four product classes, evaluates the Article 32 class routes according to their class, and leaves class-specific routes unresolved for missing or invalid class context. | Test |
| FR-040-AC-4 | Quire publish-check accepts the module. | Test |

## Dependencies

- **Upstream**: [FR-017](./FR-017-module-declares-nist-and-asvs-clause-sets.md), [FR-020](./FR-020-source-profile-format.md), quire-rs FR-083
- **Downstream**: FR-041, [FR-068](./FR-068-cra-application-dates.md), [FR-065](./FR-065-clause-pack-scope.md)
