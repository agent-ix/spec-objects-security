---
id: SR-1629
title: "Gap analysis — spec-objects-security repository audit"
type: SpecReview
analysis: gap-analysis
scope: "spec/, spec_objects_security/, crates/, tests/"
review_set: subset
relationships:
  - { target: "ix://agent-ix/spec-objects-security", type: references }
---
# SR-1629: Gap analysis — spec-objects-security repository audit

## Summary

The verdict and numbered findings refer to [the audited source](https://github.com/agent-ix/spec-objects-security/tree/50b44bcee41899e392887e41a1397f7f6938f988) (50b44bcee). The follow-up below distinguishes changes on main from evidence collected at that revision.

This audit read the specification, module data, crates and tests of the changes from `30b3c44b` to `50b44bce` and checked whether criterion, test and code agree. It was repository-driven and plan completion was not assessed. The monitoring contracts, the rule generator, the access rule and the refusals of invalid records agree with their criteria, apart from the two input edges in FND-004 and FND-008. The NERC CIP, CRA and NIS2 clause sets leave clauses out without saying so, while a package generated from them says that no clause is missing.

## Verdict

**FAIL** at the audited revision. The review records 2 high, 5 medium, 5 low findings.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | high | The NERC CIP set leaves out CIP-007-6 R2 Part 2.4 and CIP-010-4 R1 Parts 1.4 and 1.5, which lie inside requirements that FR-049 names. Nothing shipped says so, the generated page says that no clause is missing, and the tagged test fixes the count at 17 | FR-049-AC-1, spec_objects_security/clauses/nerc-cip-software-2026.json, tests/nerc_cip.rs:544 |
| FND-002 | high | The CRA and NIS2 sets are selections and do not name what they leave out. CRA: Article 13(1), (15), (16), (21), (22), (23) and Article 14(5). NIS2: Article 20, Regulation 2024/2690 Article 2 and the numbered Annex subsections. The generated page says that no clause is missing | FR-040, FR-043, spec_objects_security/clauses/ |
| FND-003 | medium | The warning about AI authorship and missing independent verification appears only in the README. No clause set, profile or generated page carries it | README.md, FR-033, FR-035, FR-037, FR-040, FR-043, FR-049 |
| FND-004 | medium | A tenant made of blanks is accepted, for the asset as for the permission, although FR-044 asks for a nonblank string | FR-044-AC-2, typespec/main.tsp:398 |
| FND-005 | medium | The consumer criteria of the CSF, SSDF, CISA, NIS2 and NERC profiles rest only on ignored tests that call commands which Quoin main no longer has | FR-034-AC-2, FR-036-AC-2, FR-036-AC-6, FR-038-AC-2, FR-043-AC-4, FR-049-AC-3 |
| FND-006 | medium | Export from a declared source profile has no test for CSF, SSDF and CISA, and only one ignored test for CRA and the enterprise profiles | FR-034-AC-4, FR-036-AC-4, FR-038-AC-5, FR-041-AC-4, FR-052-AC-5 |
| FND-007 | medium | The tagged tests hold no case with an omitted key or Purpose section, or with a list or empty path. The behaviour held when run by hand | FR-054-AC-2, FR-054-AC-4, tests/corpus.rs |
| FND-008 | low | A policy path with a line break before a parent segment is accepted. Quoin refuses a path outside the repository when it reads the file | FR-054-AC-5, spec_objects_security/schemas/AuthorizationPolicy.json |
| FND-009 | low | Criteria in scope are checked by tests or fixtures without the trace marker | FR-016-AC-2, FR-016-AC-5, FR-017-AC-4, FR-017-AC-7, FR-023, FR-039, NFR-006-AC-2, NFR-007, NFR-008 |
| FND-010 | low | The reader test for contradictory digest histories is not in this repository | FR-053-AC-4 |
| FND-011 | low | The criteria that need the real monitor, and the OT export, are not run by `make test` or by the CI file, while the matrix shows them as tagged | FR-055, FR-059, FR-061-AC-12, FR-062-AC-4, FR-064, FR-042-AC-5, FR-042-AC-6 |
| FND-012 | low | Three shipped profiles tell the user to run `quoin dossier`, which Quoin main no longer has | spec_objects_security/submissions/ |

## Coverage

The following counts describe the original audit.

- Scope: diff 30b3c44be17ad2c8b4a0b6546dcd01e9a656ffc7...50b44bcee41899e392887e41a1397f7f6938f988
- Reconciliation: quire matrix (quire 0.59.0) — no run evidence read
- Plan completion: not assessed
- Criteria, whole repository (71 requirements, 484 criteria): tagged 182 · untagged 232 · tagged-by-ignored-test 9 · method-without-symbol 61
- Matrix plausibility: plausible. Most untagged criteria belong to FR-001 to FR-032. The engine found 56 criterion ids that stand in test comments without a trace marker. Those are missing tags, not lost tests.
- Evidence: no run evidence
- Untraced behaviors / stubs: 0
- Requirements in scope: 47 (41 functional, 4 non-functional, 2 integration)
- Semantic review: ran over 37 requirements: FR-016, FR-033 to FR-064, NFR-006 to NFR-009. For each, the criteria and the main test assertions were read. The 61 criteria are recorded one by one in a separate file.
- Read in part only: FR-017 (AC-1, AC-3, AC-4, AC-7) and FR-023 (AC-5, AC-11, AC-12)
- Not judged: FR-003, FR-004, FR-005, FR-009, FR-020, FR-021, IT-002, IT-003, and all requirements outside the diff
- Tests run at this commit: access_logging_monitor, sink_monitor, monitoring_contracts, monitoring_crate, flow_monitor, bindings, clauses, cra and nerc_cip, with fsl 0.3.1: 111 passed, 0 failed, 1 ignored. Not run: corpus, records, manifest, skeletons, severity, nis2, submissions, policy_questions, plat2377_profiles, ot_export.
- Clause ids compared with the published sources: SP 800-53 5.2.0 (1014 of 1014 active), CSF 2.0 (106 of 106 subcategories), SSDF 1.1 (42 of 42 tasks), ASVS 5.0.0 (345 of 345), the CISA form items, and the base controls of SP 800-82 Rev. 3 Table 22 are complete. For the CRA only Articles 13, 14, 28, 31, 32 and Annexes I, V and VII were compared. No legal text was judged.
- The package pages behind FND-001 to FND-003 came from an existing build of the package generator, not from one built at its audited head.

## Follow-up on 2026-12-26

PR #125 added explicit accounting for missing clauses. At the comparison
revision, `tests/clause_scope.rs:53–105` checks the union of included and
omitted IDs against the checked-in source lists in
`tests/data/clause-source-ids/` in both directions. It reports duplicates
and missing holders. A clause missing from both a list and its pack would
escape this test. The original comparison with published sources was a
separate check. A fixed count could miss an omitted ID replaced by a
different one. This check addresses FND-001 and FND-002. The design matrix
also reported dropped relations. The tag counts below say nothing about
completeness of that design model. No independent legal assessment was made.

### Recomputed matrix

The archived Quoin build at `5ed9accc1` reproduced the original criterion IDs
and static statuses. The same tool read [the comparison tree](https://github.com/agent-ix/spec-objects-security/tree/fab70d267f9fb90bc2908a95c005a19112e3af6f) (`fab70d267`).
Both rows count the whole repository. Changes in the population can change
these totals. A tag alone gives no evidence of a passing execution.

| Tree | Criteria | Tagged | Untagged | Ignored only | Method without symbol | Retired |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Audited | 484 | 182 | 232 | 9 | 61 | 0 |
| Comparison | 620 | 532 | 1 | 18 | 63 | 6 |

The original critical-criterion sample had 61 entries, including 11 gaps or skips.
The release review keeps skipped and unmet checks open as evidence gaps.
The comparison was a static scan and focused reading. No full suite ran.
