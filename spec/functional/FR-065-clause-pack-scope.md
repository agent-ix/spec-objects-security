---
id: FR-065
title: "A clause pack states its scope, its omissions and its comparison with the source"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-017"
    type: extends
  - target: "ix://agent-ix/spec-objects-security/FR-033"
    type: extends
  - target: "ix://agent-ix/spec-objects-security/FR-035"
    type: extends
  - target: "ix://agent-ix/spec-objects-security/FR-037"
    type: extends
  - target: "ix://agent-ix/spec-objects-security/FR-040"
    type: extends
  - target: "ix://agent-ix/spec-objects-security/FR-043"
    type: extends
  - target: "ix://agent-ix/spec-objects-security/FR-049"
    type: extends
  - target: "ix://agent-ix/quire-rs/FR-073"
    type: references
---
# FR-065: A clause pack states its scope, its omissions and its comparison with the source

## Description

A clause pack can hold every requirement of its source or a selection. A reader
who sees that every clause of the pack is covered must be able to see also what
the pack does not hold. Each clause set of this module therefore states what was
selected, what was left out and why, and whether its ids were compared with the
source.

Like the reporting obligations of
[FR-051](./FR-051-reporting-obligations-in-source-clause-packs.md), the scope is
data in the clause set file with a schema of this module. Quire ignores the member
and evaluates the clauses as before. A consumer reads it from the installed file.

## Behavior

- Each clause set that the manifest declares SHALL carry one `scope` member that
  meets the emitted schema `ClausePackScopeV1`.
- `selection` SHALL say what was selected, by which rule, and the unit in which the
  ids of the source are counted.
- Each member of `omissions` SHALL name every omitted id in `ids`, give a short form
  for a reader in `what`, and give one `reason` that holds for all its ids. When
  clauses of the pack hold the content of the omitted ids, `heldBy` SHALL name them.
- When the source limits a requirement to some systems, products, entities or events
  and the clauses do not apply that limit, `selection` SHALL name the limit. It SHALL
  say who is exempt from the whole source and where that party's own duties are, if
  the source says so.
- The `reason` of an omitted requirement that binds the party the pack is for SHALL
  say so, together with the systems, products or entities to which the source limits
  the requirement. A duty that depends on an order, on a request or on a choice of the
  reader counts as a duty. A `reason` SHALL NOT say that a group of ids sets no duty
  while one of them sets one.
- For ids that the source withdrew or moved, `heldBy` SHALL name the clauses to which
  the source moved the content. When the source names none, the `reason` SHALL say so.
- A clause title SHALL state a duty no wider and no narrower than its source. A limit
  that the title leaves out SHALL be in `applicability` or in `selection`.
- An id of the source SHALL be a clause of the pack or be omitted once, never both
  and never neither. A complete pack has empty `omissions`.
- `comparison.status` SHALL be one of three values:

  | Status | Meaning | Other members |
  | --- | --- | --- |
  | `not_compared` | Nobody compared the pack with its source. | `reason` |
  | `compared_by_maintainer` | The maintainer of the pack compared it. This is no independent verification. | `edition`, `method`, `date`, `comparedBy`, `sourceIds` |
  | `compared_independently` | Someone other than the maintainer compared it. | the same, and `record`, which says where the record of that comparison is |

- The schema SHALL refuse members of one status under another. A pack that was not
  compared can therefore state no edition, date or count, and a pack without a
  record cannot state an independent comparison. The schema SHALL refuse a blank
  `record` and one that says only `none`. It cannot judge other text.
- `sourceIds` SHALL be the number of ids in the source: the clauses of the pack and
  the omitted ids.
- `comparedBy` SHALL say what compared, a person or an AI agent. `method` SHALL say
  what was compared and what was not.
- No clause set of this module SHALL state `compared_independently` while the
  README gives its status as not independently verified.
- The scope SHALL carry ids, original wording and citations only, and no text of
  the source.
- The scope SHALL NOT change which clauses Quire reports as binding.

### Version of a pack

The `version` of a clause set names the edition or the dated snapshot of its source.
A pack that gains clauses of the same edition normally keeps its version, so that a fact
recorded under its key stays valid; the new clauses have no fact and are open. A pack
whose version is the date of a snapshot of this module gets a new date when its
clauses change.

When a release explicitly assigns a data revision to distinguish two shipped clause
populations from the same source edition, the version SHALL append that revision to
the source date. The release text SHALL name both set keys and explain that facts
for the previous key must be recorded against the new key to count. The CRA and NIS2
sets in v0.31.0 use `data2` for this purpose.

A clause stands for one provision of the edition, and its title is only a summary of
it. A corrected title does not change the provision, so the version of a pack that
names an edition stays the same. The evidence behind a recorded fact can still be too
narrow when the old title said less than the provision, and neither the version nor
the ids show that.

The README, which the npm package ships, SHALL list each clause whose title changed
under an unchanged version, in the section "Clauses with a corrected title": per
release the key of the set and the clause ids. The section SHALL ask the user to look
again at evidence that was recorded for these clauses before that release. A row
written before its release exists names the last release instead, as "after 0.30.0".
Later corrections add rows, and no row is removed. A set with a new version needs no
row, because facts recorded under the old version no longer count for it.

The release text SHALL name the clauses that were added and the version that was
replaced, and SHALL point to this section of the README.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-065-AC-1 | Each clause set of the manifest has a `scope` that meets `ClausePackScopeV1`. | Test |
| FR-065-AC-2 | For each clause set, its clause ids and its omitted ids have no id in common and together equal the list of the ids of the source in `tests/data/clause-source-ids/`. `sourceIds` equals the length of that list. Each `heldBy` names clauses of the pack. A pack with a clause removed fails this comparison. For each withdrawn id of `nist/sp800-53@5.2.0`, `heldBy` equals the controls that the OSCAL catalog names, listed in `tests/data/clause-source-successors/`; for CP-10(3) and SC-19 the catalog names none, and their `reason` says so. | Test |
| FR-065-AC-3 | The schema accepts each of the three statuses with its members. It refuses `not_compared` with an edition, a date or a count, `compared_by_maintainer` without one of its members or with `record`, `compared_independently` without `record` or with the `record` `none`, a blank text, an omission without ids or reason, and an unknown member. | Test |
| FR-065-AC-4 | No clause set of the manifest states `compared_independently`. | Test |
| FR-065-AC-5 | For each clause set, the outcomes that `quire clauses evaluate` gives are the same with and without `scope`. | Test |
| FR-065-AC-6 | The scopes of the NERC CIP, CRA and NIS2 sets name each limit of their source that the clauses do not apply, and each reason that says a requirement binds the reader gives the limit of that requirement. The reasons name the duties of CRA Articles 4, 11, 13(25), 17(2), 47, 52 and 56 and of NIS2 Article 23(7), which stand among provisions for authorities. | Test and inspection |
| FR-065-AC-7 | For each clause set whose version equals the released one in `tests/data/released-clause-titles.tsv`, the README rows "after" that release list exactly the clauses that the release held with another title. The comparison finds a clause that is missing from the list and a listed clause whose title did not change. | Test |

## Dependencies

- **Upstream**: [FR-017](./FR-017-module-declares-nist-and-asvs-clause-sets.md),
  [FR-033](./FR-033-nist-csf-clause-set.md), [FR-035](./FR-035-nist-ssdf-clause-set.md),
  [FR-037](./FR-037-cisa-attestation-clause-set.md), [FR-040](./FR-040-cra-clause-set.md),
  [FR-043](./FR-043-nis2-risk-management-and-reporting.md) and
  [FR-049](./FR-049-nerc-cip-software-evidence.md) own the clause sets;
  `agent-ix/quire-rs` FR-073 owns the clause set format.
- **Downstream**: the report generator prints the scope of the packs it uses.
