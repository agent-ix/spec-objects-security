---
id: FR-069
title: "The module ships the CMMC Level 2 practices and a report profile"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-017"
    type: extends
  - target: "ix://agent-ix/spec-objects-security/FR-020"
    type: depends_on
  - target: "ix://agent-ix/spec-objects-security/FR-058"
    type: depends_on
  - target: "ix://agent-ix/spec-objects-security/FR-065"
    type: depends_on
  - target: "ix://agent-ix/quire-rs/FR-073"
    type: depends_on
---
# FR-069: The module ships the CMMC Level 2 practices and a report profile

## Description

A supplier to the US Department of Defense whose contract requires CMMC Level 2 has to
show 110 security requirements, also called practices. 32 CFR 170.14(c)(3) makes them
identical to the requirements of NIST SP 800-171 Rev. 2. Both texts are works of the
United States Government in the public domain.

The module ships the practices as the clause set `dod/cmmc-level-2@2024-12-16`, a source
profile and a submission profile, all named `dod-cmmc-level-2`. The version is the date on
which 32 CFR Part 170 took effect. With them a supplier generates one report that shows
each practice as covered by linked evidence, open, or not applicable with a reason.

Records of software development show only a part of what the practices ask for. The
profile therefore separates the practices they can support from those that need other
evidence, and names the other evidence.

## Behavior

### Clause set

- The set SHALL hold one clause for each of the 110 requirements, with the id that
  32 CFR 170.14(c)(1) defines, for example `AC.L2-3.1.1`.
- Each clause SHALL be `mandatory` and carry its domain in `subjects`, a summary of at
  most 60 characters in this module's own words as `title`, and no `text`.
- A practice about something that an assessment scope can lack SHALL apply only when the
  context gives `present` for it. The dimensions are `alternate-work-sites`,
  `collaborative-devices`, `media-transport`, `mobile-devices`, `nonlocal-maintenance`,
  `off-site-maintenance`, `public-systems`, `remote-access`, `voip` and `wireless-access`,
  each with the values `present` and `absent`. Every other practice SHALL apply without
  context.
- A practice whose own subject is a ban or a limit, such as the control of removable media,
  SHALL have no such dimension. Its absence is what the practice asks for and has to be
  shown.
- A practice that software development evidence can support SHALL expect
  `implementation-evidence` and also `other-systems-evidence`, because the practice covers
  every system in the assessment scope and not only the software. Every other practice
  SHALL expect one of the outputs that the organization supplies.
- No output of the set SHALL accept a test run or a scan. One run or one scan shows too
  little to close a practice. The supplier cites runs and scans inside a customer artifact
  that is recorded as evidence.

### Relation to NIST SP 800-53

- Each practice SHALL have at least one crosswalk entry to a control of
  `nist/sp800-53@5.2.0`, the set of [FR-017](./FR-017-module-declares-nist-and-asvs-clause-sets.md).
- The relation SHALL be `partial` when the practice asks for part of what the control asks
  for, and `informative` when the control only treats a related subject. It SHALL NOT be
  `equivalent`: NIST SP 800-171 is tailored from the controls and leaves parts of them out.
- The `rationale` of each entry SHALL say that the entry is this module's own mapping and
  not a mapping by NIST or the DoD. The mapping was made for Release 5.2.0. Appendix D of
  NIST SP 800-171 Rev. 2, which maps to Revision 4, was read for it.
- `docs/cmmc-level-2.md` SHALL list the relation of each practice and mark it as an own
  mapping.

### Profiles

- The source profile SHALL select this set alone and give `present` for every dimension. A
  practice is then open until evidence covers it or the repository states `absent`.
- The submission profile SHALL reference each practice exactly once.
- Its first section SHALL hold the requirements mapping matrix, which gives the state of
  each practice and, for one that does not apply, the reason that Quire reports. It SHALL
  ask the supplier for the assessment scope and for the reason of each practice that does
  not apply.
- The title of each section with practices SHALL start with `Development evidence:` or
  `Other evidence:`. A `Development evidence:` section SHALL name documents generated from
  development records and one item for the systems in the scope that those records do not
  describe. An `Other evidence:` section SHALL name at least one item that the supplier
  provides and no document, except that the incident response section names `incidents`
  ([FR-066](./FR-066-submission-profiles-show-incidents.md)).
- The description SHALL say that the report gives no score, that it is no assessment, and
  that a certification comes only from an authorized assessor. It SHALL say that no
  test run and no scan closes a practice by itself. It SHALL say that the word
  `attested` in the matrix means only that a recorded customer artifact is linked and that its
  content is not judged, and that the relation to NIST SP 800-53 is this module's own mapping.
- The profile SHALL NOT state or suggest that a practice is met.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-069-AC-1 | The set holds exactly the 110 ids of the source list, each `mandatory` with its domain, a title of at most 60 characters and no text. | Test |
| FR-069-AC-2 | With the context of the source profile all 110 practices are binding. With one dimension `absent`, exactly the practices of that dimension are not binding. Without context, exactly the practices with a dimension are unresolved. | Test |
| FR-069-AC-3 | Every practice has a crosswalk entry, every target is a control of `nist/sp800-53@5.2.0`, no entry is `equivalent`, no pair is repeated, and every rationale marks the entry as this module's own mapping. The table in `docs/cmmc-level-2.md` lists the same pairs. | Test |
| FR-069-AC-4 | The submission profile references each practice once. Its sections are of the two kinds, and the practices in a `Development evidence:` section are exactly those that expect `implementation-evidence` and `other-systems-evidence`. A practice moved to a section of the other kind is found. | Test |
| FR-069-AC-5 | The description of the submission profile holds the statements on score, assessment, certification, mapping, test runs and scans, and the word `attested`. No profile text says that a practice is met, or that the supplier is compliant or certified. | Test |
| FR-069-AC-6 | From an example repository, the generated package holds the matrix with all 110 practices, among them a covered practice shown as `attested` that names its evidence, an open practice and a practice that does not apply. It asks for the assessment scope and for the reasons why practices do not apply, and it holds the statements on score, assessment and certification. | Test |
| FR-069-AC-7 | For every practice, the package consumer (FR-070) refuses a lone test run and a lone scan as evidence of a kind that is not expected, and shows the practice as attested with a recorded customer artifact. A practice with two expected outputs stays open until the fact names the artifact for each in `evidenceFor`. | Test |

## Dependencies

- **Upstream**: [FR-017](./FR-017-module-declares-nist-and-asvs-clause-sets.md),
  [FR-020](./FR-020-source-profile-format.md),
  [FR-058](./FR-058-clause-output-evidence-producers.md) and
  [FR-065](./FR-065-clause-pack-scope.md); `agent-ix/quire-rs` FR-073 owns the clause set
  format. The package consumer (FR-070) evaluates the profile and writes the matrix and the
  package, in formats that `agent-ix/quoin` FR-181, FR-195, FR-244 and FR-245 specify.
