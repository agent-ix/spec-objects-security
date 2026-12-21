---
id: FR-040
title: "The module ships a NIS2 Article 21 and 23 clause set and report profile"
type: FR
---
# FR-040: NIS2 Article 21 and 23 clause set and report profile

## Description

The module SHALL ship citation-only summaries of Article 21 risk measures,
Article 23 incident reporting duties and the technical and methodological
requirements and significance criteria of Commission Implementing Regulation
(EU) 2024/2690. A declared source profile selects the clause set. The
classification dimensions are entity type (essential or important) and
sector or service. Article 21 and 23 clauses apply to declared NIS2 entities.
The regulation's Annex and common incident criteria apply to its Article 1
services. Articles 5–14 apply to their respective service categories.
The declaration records the relevant service for the assessed repository
scope; for several covered services, evaluate each context separately.
Broad sectors such as energy and health, and the residual `-other` sector
values, do not select the implementing regulation.

The submission profile SHALL organize repository records for threat models,
component inventory, vulnerabilities and releases. The reviewed
security-controls document, machine-readable SBOM, vulnerability findings,
change records and organisation-wide and supply-chain evidence SHALL have
explicit gap entries when missing. The profile uses registered dossier
documents and client-provided evidence for items without a generator.
Applicability and gaps remain visible in export. The entity owns the legal
scope and reporting decisions.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-040-AC-1 | The clause set includes cited Article 21 risk measures, Article 23 reporting duties and Implementing Regulation 2024/2690 Annex and incident criteria with original summaries. | Test and inspection |
| FR-040-AC-2 | The declared profile selects general NIS2 clauses for essential and important entities and selects only the applicable implementing regulation provisions for their services. A repository without a selection evaluates no set. | Test |
| FR-040-AC-3 | The profile covers threat model, security-controls document, SBOM, vulnerability findings and change records, with organisation-wide and supplier-programme evidence supplied by the client. | Test |
| FR-040-AC-4 | A declared NIS2 repository exports the package with applicable and excluded sections and concrete missing-evidence gaps visible. | Test |

## Sources

Directive (EU) 2022/2555, Articles 21 and 23:
<https://eur-lex.europa.eu/eli/dir/2022/2555/oj?locale=en>

Commission Implementing Regulation (EU) 2024/2690, Article 1 (services),
Articles 2–14 (measures and significance) and Annex:
<https://eur-lex.europa.eu/eli/reg_impl/2024/2690/oj/eng>
