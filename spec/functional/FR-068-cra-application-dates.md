---
id: FR-068
title: "The CRA pack records from when its clauses apply and shows it"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-040"
    type: extends
  - target: "ix://agent-ix/spec-objects-security/FR-041"
    type: extends
---
# FR-068: The CRA pack records from when its clauses apply and shows it

## Description

An evaluation reports a clause of the CRA set as binding from the declared product class only; it
does not say from when the clause applies. The set of [FR-040](./FR-040-cra-clause-set.md) SHALL
therefore state the application dates of its clauses in the member `source.applicationDates`, and
the transition for products already on the market in `source.applicationExceptions`, from Articles
69 and 71 of Regulation (EU) 2024/2847 (OJ L, 2024/2847, 20 November 2024, English text).

The dates SHALL be:

| Date | Clauses | Source |
|---|---|---|
| 2026-09-11 | `Art14(1)` to `Art14(8)` | Article 71(2), second subparagraph |
| 2027-12-11 | every other clause of the set | Article 71(2), first subparagraph |

Chapter IV (Articles 35 to 51), which applies from 11 June 2026, holds no clause of the set.

The exceptions SHALL be:

- Article 69(2): a product placed on the market before 11 December 2027 is subject to the
  requirements of the Regulation only if, from that date, it is subject to a substantial
  modification.
- Article 69(3): by way of derogation from Article 69(2), Article 14 applies to all products in the
  scope of the Regulation that were placed on the market before 11 December 2027.

## Behavior

- Each record SHALL name the clauses it covers, and each clause of the set SHALL have exactly one
  date.
- The dates are reference metadata. They SHALL NOT be a clause applicability dimension and SHALL NOT
  change an evaluation. The manufacturer decides whether the Regulation applies to a product, when
  the product was placed on the market and whether a change to it is a substantial modification.
- The title of each section of the `eu-cra-2024-2847` submission profile that names clauses SHALL
  end with the date from which those clauses apply, as `(applies from 11 September 2026)` or
  `(applies from 11 December 2027)`. A section SHALL NOT name clauses with different dates. The
  generated package prints the titles.
- The `description` of the submission profile, which the generated package prints, and the README
  SHALL name both dates with what applies from them, SHALL say that the package's `applies` answers
  only whether a section belongs in the assessment and not whether its date has been reached, and
  SHALL state the transition of Article 69(2) and (3).

## Amendment

Regulation (EU) 2025/327 on the European Health Data Space (OJ L, 2025/327, 5 March 2025, CELEX
32025R0327, English text), Article 104, replaces Article 13(4) and Article 31(3) and inserts Article
32(5a). It applies from 26 March 2027 (Article 105, second subparagraph), before the date from which
these three provisions bind a manufacturer, 11 December 2027.

- The set SHALL record the amendment in `source.amendments` with the amending act, its identifier and
  official address, the amending article, the date `2027-03-26`, the citation of that date and the
  clauses `Art13(4)`, `Art31(3)` and `Art32(5a)`.
- The titles of these three clauses SHALL be original summaries of the amended provisions: that the
  risk assessment of a product of Article 12 or Article 32(5a) may be part of the assessment another
  Union act requires, that such a product has one set of technical documentation, and that an EHR
  system is assessed by the procedure of Regulation (EU) 2025/327.
- The three clauses SHALL keep the date of the table above in `source.applicationDates`.
- The submission profile SHALL hold `Art32(5a)` in its own section. Its description and the README
  SHALL name the amending act, the three provisions and the date 26 March 2027.
- The README SHALL say that the amending act gives later dates to some of its own provisions on EHR
  systems (Article 105), which the pack does not apply.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-068-AC-1 | The set records exactly the dates, clauses and citations of the table above, each clause has one date, and a missing, changed or uncited date fails the test. | Test |
| FR-068-AC-2 | The set states the exceptions of Article 69(2) and (3) with their citations; no date is an applicability dimension or part of a clause expression, and Quire gives the same outcomes with and without the dates. | Test |
| FR-068-AC-3 | Each section title of the submission profile ends with the date of its clauses, and the description names both dates, the Article 69 transition and what `applies` means. A section whose title has no date or another date fails the test. | Test |
| FR-068-AC-4 | The README names both dates with what applies from them and states the transition of Article 69(2) and (3). | Test |
| FR-068-AC-5 | The set records the amendment as stated, holds `Art32(5a)` and titles the three amended clauses after the amended text. A missing, changed or uncited member of the record fails the test. | Test |
| FR-068-AC-6 | The description of the submission profile and the README name the amending act, the three provisions and 26 March 2027. | Test |

## Dependencies

- **Upstream**: [FR-040](./FR-040-cra-clause-set.md), [FR-041](./FR-041-cra-submission-profile.md).
- The source is the published text of Articles 69 and 71. On 2026-12-23 the Publications Office
  lists the English corrigenda of 5 December 2024, 2 July 2025 and 17 October 2025 and the amendment
  by Regulation (EU) 2025/327; none of them changes Article 69 or 71. A later amendment or
  corrigendum of these articles, or of the amended provisions, requires reviewed metadata.
