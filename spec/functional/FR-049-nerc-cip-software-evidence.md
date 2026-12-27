---
id: FR-049
title: "The module ships NERC CIP software and supplier evidence profiles"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-017"
    type: depends_on
  - target: "ix://agent-ix/spec-objects-security/FR-020"
    type: depends_on
  - target: "ix://agent-ix/quoin/FR-180"
    type: depends_on
  - target: "ix://agent-ix/quoin/FR-181"
    type: depends_on
  - target: "ix://agent-ix/quoin/FR-244"
    type: depends_on
  - target: "ix://agent-ix/quoin/FR-245"
    type: depends_on
  - target: "ix://agent-ix/quoin/FR-246"
    type: depends_on
---
# FR-049: The module ships NERC CIP software and supplier evidence profiles

## Description

The module supplies citation-only original summaries for the software-related
parts of currently effective NERC CIP-010-4, CIP-007-6, CIP-013-2 and
CIP-008-6. It groups utility evidence and supplier-provided product evidence
for a utility's supply-chain plan. CIP Responsible Entity duties remain with
the utility; declaring a vendor context does not make a supplier subject to
those duties. The package lists client evidence and missing dossier records
without making compliance or incident-reporting decisions.

## Behavior

- The clause set SHALL cite CIP-010-4 configuration management R1 Parts 1.1 to
  1.6, including the check of security controls for a change in R1.4, the test
  before production in R1.5, and source identity and integrity verification in
  R1.6 when the method is available from the software source, baseline monitoring
  in R2.1, and vulnerability assessments R3, CIP-007-6 security patch management
  R2 Parts 2.1 to 2.4, including the implementation of mitigation plans in R2.4,
  CIP-013-2 supply-chain plan R1.1/R1.2, plan implementation R2, and
  R1.2.2/R1.2.4/R1.2.5, and
  CIP-008-6 incident planning R1 and reporting R4. It SHALL contain original
  summaries and identifiers only, without copied standard text.
- The `scope` of the set SHALL name what the set does not hold
  ([FR-065](./FR-065-clause-pack-scope.md)): the parts that it holds only through their
  requirement (CIP-010-4 R3 Parts 3.1 to 3.4, CIP-008-6 R1 Parts 1.1 to 1.4 and R4
  Parts 4.1 to 4.3) or their part (CIP-013-2 R1.2.1, R1.2.3 and R1.2.6, and the
  numbered items below the parts of CIP-010-4 R1); the sentences of CIP-010-4 R1
  and R2, CIP-007-6 R2 and CIP-013-2 R1, which it holds through their parts; and
  the requirements outside the selection, which still bind the utility for its
  applicable systems: CIP-007-6 R1, R3, R4 and R5 (R4 and R5 are in
  `nerc/cip-access-logging`), CIP-010-4 R4 with its Attachment
  1, CIP-013-2 R3 and CIP-008-6 R2 and R3.
- The set SHALL declare the classification dimension `impact-rating` with the
  values `high`, `medium`, `low` and `none`: the rating, under CIP-002, of the BES
  Cyber System that the software of the repository belongs to, and `none` for a
  system with no rating. The person supplies it; neither the set nor the profile
  sets a default. A clause of the set SHALL bind only when the responsible entity
  is `utility` and the rating is `high` or `medium`, and CIP-010-4 R1.5 and R2.1
  only when it is `high`. Without the rating, each clause of a utility is
  unresolved, with a reason that names the dimension.
- The `selection` of the scope SHALL say that the set does not apply the external
  routable connectivity of a system. It SHALL also say that a utility with neither
  high nor medium impact systems is exempt from the four standards, that the duties
  for low impact systems are in CIP-003, that the set
  `nerc/cip-access-logging` ([FR-071](./FR-071-nerc-cip-access-logging-set.md))
  holds the access duties of CIP-003-9 for low impact systems, and that such a
  utility must also name a CIP Senior Manager and document any delegation
  (CIP-003-9 R3 and R4).
- The `reason` of each requirement outside the selection SHALL name the applicable
  systems of its parts: high impact, medium impact, medium impact at control centers,
  or medium impact with external routable connectivity.
- Each clause title SHALL name the impact ratings to which the standard limits the
  requirement. CIP-010-4 R1.5 and R2.1 apply only to high impact systems. Of
  CIP-010-4 R3, Parts 3.2 and 3.3 apply only to high impact systems. Every other
  clause applies to high and medium impact systems.
- CIP-010-4 R1.5 concerns every change to a high impact system that deviates from its
  baseline, and asks for the test where it is technically feasible.
- For CIP-007-6 R2.4 the clause and the submission profile SHALL say that the
  timeframe is the one in the mitigation plan, and that only a revision of the plan
  or an extension of the timeframe needs approval, by the CIP Senior Manager or
  delegate.
- The source profile SHALL declare the responsible entity as `utility` or
  `supplier`. CIP-010-4, CIP-007-6, CIP-013-2 and CIP-008-6 Responsible Entity
  requirements SHALL bind only for the utility context.
- The source profile and the submission profile SHALL name both NERC CIP sets,
  this set and `nerc/cip-access-logging`. Their descriptions SHALL ask for the
  impact rating and SHALL point a low impact utility to CIP-003.
- The submission profile SHALL group utility configuration baselines and
  changes, patch assessments, utility procurement and supply-chain plan,
  vendor disclosure and integrity/authenticity evidence, coordinated response,
  and incident reporting. It SHALL identify machine-readable SBOM,
  vulnerability findings, baselines, signed releases and client-controlled
  items as evidence gaps where the registered dossier generators cannot
  produce them. The submission profile SHALL classify supplier-originated
  evidence requested by a utility plan as supplier-provided input, not as a
  supplier's legal CIP obligation. The report SHALL list supplier-originated
  product evidence, including SBOMs and signed releases, in an evidence-only
  section without attaching utility CIP legal clauses, so
  supplier exports retain vendor prompts under the nonbinding supplier context
  while omitting the utility's procurement-plan prompt.
- The module SHALL also ship a versioned clause set and evidence profile for
  CIP-009-6 recovery plans, tests and lessons. The set SHALL account for every
  numbered requirement part, express high and medium impact applicability,
  leave low impact systems not binding, and represent the 15-month, 36-month,
  90-day and 60-day limits as machine-readable timing data. Its submission
  profile SHALL put each applicable recovery part with its corresponding
  client evidence item so package output reports the supplied evidence or its
  missing-evidence gap for high impact and medium impact Control Center contexts.
- The `incident-reporting` section SHALL name the `exposure-report` document kind
  (`DOS-EXP`), the page of potential and observed exposure for an incident or affected
  release. The utility supplies the exposure request to the package consumer (FR-070);
  the profile supplies none.
- Given a repository's source-profile evaluation, the package consumer (FR-070)
  SHALL generate a submission package whose section applicability follows the
  utility context and whose dossier report lists missing records and client-provided evidence.
  The generated package report SHALL carry those applicability and gap results.
  DOCX export SHALL preserve content for registered supporting dossier kinds.
- Each clause of the set SHALL have the force `mandatory`. It SHALL declare as
  expected outputs `baseline-records` for CIP-010-4 R1 and R2, with
  `release-records` also for R1.2 and R1.6; `vulnerability-assessment-records`
  for CIP-010-4 R3; `patch-source-records`, `patch-evaluation-records`,
  `patch-action-records` and `patch-plan-records` for CIP-007-6 R2.1, R2.2, R2.3
  and R2.4, with `release-records` also for R2.3; `supplier-evidence` for
  CIP-013-2, with `incident-notices` also for R1.2.2 and `release-records` also
  for R1.2.5; and `incident-notices` for CIP-008-6.
- The submission profile SHALL hold the clauses of the set in these sections, and
  each section SHALL ask for these client items. `configuration`: CIP-010-4 R1 and
  R2; `controlled-system-scope`. `patch-management`: CIP-010-4 R3 and CIP-007-6
  R2; `patch-source-and-disposition` and `signed-release-evidence`.
  `supply-chain`: CIP-013-2; `utility-supply-chain-plan` and
  `sbom-and-vulnerability-findings`. `incident-reporting`: CIP-008-6;
  `qualifying-incident-decisions-and-notices`.
- The package SHALL NOT claim that a clause or evidence item is satisfied.
  CIP-010-5 and CIP-008-7.1 remain future-enforcement standards effective
  2028-07-01. Incident deadline-clock behavior and inter-release change-report
  behavior remain outside this requirement.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-049-AC-1 | Current clause identifiers are CIP-010-4 R1.1 to R1.6, R2.1 and R3, CIP-007-6 R2.1 to R2.4, CIP-013-2 R1.1/R1.2/R2/R1.2.2/R1.2.4/R1.2.5 and CIP-008-6 R1/R4, with original titles and official citations only. | Test and inspection |
| FR-049-AC-2 | Real clause evaluation binds Responsible Entity clauses for `utility` and leaves them not binding for `supplier`; supplier evidence remains a client input under the utility's CIP-013 plan. | Test |
| FR-049-AC-3 | Package generation by the package consumer (FR-070) carries utility section applicability and contains concrete missing baseline/release, SBOM, vulnerability and client-evidence gaps. Supplier package generation retains supplier product-evidence, SBOM and signature prompts while omitting utility verification and supply-chain-plan gaps. | Test |
| FR-049-AC-4 | The profile and export make no compliance claim; future standards and deferred deadline-clock/change-report behavior are identified accurately. | Inspection |
| FR-049-AC-5 | The submission profile references every clause of both sets exactly once, and the submission profile and the source profile name the exact version of each set. A copy without CIP-010-4 R1.4 and a copy with an older version fail this check. | Test |
| FR-049-AC-6 | The `selection` names impact rating, external routable connectivity, the exemption and CIP-003. Each of the eight requirements outside the selection gives the applicable systems of its parts. Each clause title names its impact ratings, with only high impact for CIP-010-4 R1.5 and R2.1. The title of CIP-007-6 R2.4 and the submission profile name the timeframe in the plan and the CIP Senior Manager or delegate as approver of a revision or extension. | Test and inspection |
| FR-049-AC-7 | For a `utility`, evaluation without `impact-rating` leaves every clause of the set unresolved with a reason that names `impact-rating`; `low` and `none` leave every clause not binding; `medium` binds every clause except CIP-010-4 R1.5 and R2.1, which do not bind; `high` binds every clause. For a `supplier` every clause is not binding, with or without a rating. | Test |
| FR-049-AC-8 | The submission profile names `exposure-report` in its `incident-reporting` section and in no other section. | Test |
| FR-049-AC-9 | Every clause of the set is `mandatory` and declares exactly the expected outputs that Behavior gives for it. | Test |
| FR-049-AC-10 | The `configuration`, `patch-management`, `supply-chain` and `incident-reporting` sections of the submission profile hold exactly the clauses of the set and ask for exactly the client items that Behavior gives for them. | Test |
| FR-049-AC-11 | The versioned CIP-009-6 set accounts for every numbered requirement part, uses the stated impact applicability and timing limits, and its consumer report maps each applicable part to its corresponding supplied evidence or evidence gap for high impact and medium impact Control Center contexts. | Test and inspection |

## Dependencies

- **Upstream**: [FR-017](./FR-017-module-declares-nist-and-asvs-clause-sets.md),
  [FR-020](./FR-020-source-profile-format.md); Quoin FR-180, FR-181 and FR-244.
- **Downstream**: [FR-065](./FR-065-clause-pack-scope.md); Quoin FR-245 and FR-246; PLAT-2375 and PLAT-2371 track the
  deferred deadline clock and inter-release change report.

## References

- NERC CIP-010-4, Configuration Change Management and Vulnerability
  Assessments: <https://www.nerc.com/standards/reliability-standards/cip/cip-010-4>
- NERC CIP-007-6, System Security Management:
  <https://prod.nerc.com/standards/reliability-standards/cip/cip-007-6>
- NERC CIP-013-2, Supply Chain Risk Management:
  <https://prod.nerc.com/standards/reliability-standards/cip/cip-013-2>
- NERC CIP-008-6, Incident Reporting and Response Planning:
  <https://prod.nerc.com/standards/reliability-standards/cip/cip-008-6>
- NERC CIP-003-9, Security Management Controls, for low impact systems (not in the set):
  <https://www.nerc.com/pa/Stand/Reliability%20Standards/CIP-003-9.pdf>
