---
id: FR-043
title: "The module ships a NIS2 Article 20, 21 and 23 clause set and report profile"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-017"
    type: "extends"
  - target: "ix://agent-ix/spec-objects-security/FR-020"
    type: "depends_on"
  - target: "ix://agent-ix/quoin/FR-244"
    type: "depends_on"
  - target: "ix://agent-ix/quoin/FR-245"
    type: "depends_on"
  - target: "ix://agent-ix/quoin/FR-246"
    type: "depends_on"
---
# FR-043: NIS2 Article 20, 21 and 23 clause set and report profile

## Description

The module SHALL ship citation-only summaries of Article 20 management body
duties (approval and oversight of the measures, and training), Article 21 risk
measures, Article 23 incident reporting duties and the technical and methodological
requirements and significance criteria of Commission Implementing Regulation
(EU) 2024/2690. A declared source profile selects the clause set. The
classification dimensions are entity type (essential or important) and
sector or service. Article 20, 21 and 23 clauses apply to declared NIS2 entities.
An absent or unrecognized entity type leaves those clauses unresolved.
The regulation's Annex and common incident criteria apply to its Article 1
services for a declared entity. Articles 5–14 apply to their respective
service categories. An absent or unrecognized entity type cannot make an
implementing regulation clause binding.
The declaration records the relevant service for the assessed repository
scope; for several covered services, evaluate each context separately.
Broad sectors such as energy and health, and the residual `-other` sector
values, do not select the implementing regulation.

The set is a selection. It holds Article 20, Article 21(1)–(4), Article 23(1)–(4),
Articles 3–14 of the Implementing Regulation, the 13 Annex headings, and the 10
leaf points under Annex points 4.1 and 4.2 as separate clauses. The existing
`2690.Annex.4` clause remains for compatibility. The report profile puts the
continuity plan and backup recovery test in separate sections so supplied plan
evidence can be met while missing restore-test evidence remains a gap. Its
`scope` ([FR-065](./FR-065-clause-pack-scope.md)) SHALL name the rest:
Article 21(5) and Article 23(5)–(11), which address the Commission, CSIRTs and
authorities, with the statement that under Article 23(7) an authority may require
the entity to inform the public; the other articles and the annexes of the Directive; Articles 1, 2, 15
and 16 of the Implementing Regulation; and every numbered point under the other
12 headings, which the set holds only through its heading. Article 20(2) requires
training for the members of management bodies and encourages it for employees; the
clause SHALL say which is which.

The submission profile SHALL organize repository records for threat models,
component inventory, vulnerabilities and releases. The reviewed
security-controls document, machine-readable SBOM, vulnerability findings,
change records and organisation-wide and supply-chain evidence SHALL have
explicit gap entries when missing. The profile uses registered dossier
documents and client-provided evidence. The product and system risk section
selects the registered Security controls, access and data flows report
(`security-controls`, `dossier/DOS-SEC.md`).
The Article 21(2)(e) section SHALL name the component inventory, vulnerability
findings and change records. The Article 21(2) and (3) evidence SHALL include
all-hazards protection and coordinated critical supply-chain risk assessment.
The Article 23 evidence SHALL identify the reporting windows, cross-border
assessment, recipient notices and continuing-incident reports.
The `incident-management` section SHALL name the `exposure-report` document kind
(`DOS-EXP`), the page of potential and observed exposure for an incident or
affected release. The entity supplies the exposure request to the package
consumer (FR-070); the profile supplies none.
The Article 20 evidence SHALL be the approval and oversight records of the
management bodies and the training records of their members, supplied by the client.
Applicability and gaps remain visible in export. The entity owns the legal
scope and reporting decisions.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-043-AC-1 | The clause set includes cited Article 20 management approval, oversight and training, Article 21 risk measures, all-hazards and supply-chain assessment, Article 23 reporting duties and statutory windows, and Implementing Regulation 2024/2690 Annex and incident criteria with original summaries. Each leaf point 4.1.1–4.1.4 and 4.2.1–4.2.6 is a separate clause; group headings 4.1 and 4.2 are not clauses; the existing point 4 clause remains available to existing reports. | Test and inspection |
| FR-043-AC-2 | The declared profile selects general NIS2 clauses for essential and important entities and selects only the applicable implementing regulation provisions for their services. When entity type is missing or unrecognized, no clause binds and the applicable-service routes are unresolved. A repository without a selection evaluates no set. | Test |
| FR-043-AC-3 | The profile maps Article 20 to management approval and training records that the client supplies, covers threat model and security-controls documents, maps Article 21(2)(e) to SBOM, vulnerability findings and change records, and names all-hazards and supplier-programme evidence supplied by the client. | Test |
| FR-043-AC-4 | A declared NIS2 repository exports the package with applicable and excluded sections and concrete missing-evidence gaps visible. With a confirmed continuity plan and no confirmed restore test, the continuity-plan clause is met and the restore-test clause is a gap in the generated report. | Test |
| FR-043-AC-5 | The submission profile names `exposure-report` in its `incident-management` section and in no other section. | Test |

## Dependencies

- **Upstream**: [FR-017](./FR-017-module-declares-nist-and-asvs-clause-sets.md), [FR-020](./FR-020-source-profile-format.md), Quoin FR-244–FR-246.
- **Document generator**: [Quoin Security controls, access and data flows](https://github.com/agent-ix/quoin/blob/c403977303ab05acf75799846fbd01d89fce6d86/spec/functional/FR-249-dossier-security-controls.md).

## Sources

Directive (EU) 2022/2555, Articles 20, 21 and 23:
<https://eur-lex.europa.eu/eli/dir/2022/2555/oj?locale=en>

Commission Implementing Regulation (EU) 2024/2690, Article 1 (services),
Articles 2–14 (measures and significance) and Annex:
<https://eur-lex.europa.eu/eli/reg_impl/2024/2690/oj/eng>
