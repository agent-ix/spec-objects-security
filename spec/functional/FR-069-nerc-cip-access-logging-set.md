---
id: FR-069
title: "The module ships a NERC CIP access and logging clause set"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-049"
    type: depends_on
  - target: "ix://agent-ix/spec-objects-security/FR-065"
    type: depends_on
---
# FR-069: The module ships a NERC CIP access and logging clause set

## Description

The evidence of who reached a system, who was refused and what was logged has its
duties outside the standards of
[FR-049](./FR-049-nerc-cip-software-evidence.md). The module supplies a second
clause set, `nerc/cip-access-logging`, with the access management, electronic
access, system access control and event logging requirements, and the access
duties for low impact systems. It is built from the standards that NERC publishes
without charge. It holds identifiers, applicability and wording of this module,
no text and no title of a standard. It is not independently verified.

## Behavior

- The set SHALL hold CIP-004-7 R4 to R6, CIP-005-7 R1 to R3, CIP-007-6 R4 and R5,
  each by its parts, and of CIP-003-9 the policy for low impact systems (R1 Part
  1.2) and Sections 3 and 6 of Attachment 1, each by its numbered items.
- Its `source` and the `edition` of its comparison SHALL name each standard with
  its version and the address where NERC publishes it. Its `scope`
  ([FR-065](./FR-065-clause-pack-scope.md)) SHALL name every other requirement
  of those standards as omitted, with a reason, SHALL say that the versions are
  those taken to be in force on the date of the comparison, and SHALL say that no
  person or third party verified the set.
- The set SHALL declare the dimensions `responsible-entity` and `impact-rating`
  as FR-049 does, and the dimensions `external-routable-connectivity`,
  `control-center` and `dial-up-connectivity`, each with the values `yes` and
  `no`. The person supplies each value; the set sets no default.
- Each clause of CIP-004-7, CIP-005-7 and CIP-007-6 SHALL bind only for a
  `utility` with a `high` or `medium` impact system, under the limit of its
  applicable systems: only high impact, or a medium impact system only when it has
  external routable connectivity, when it is at a control center, or either, or a
  system only when it has dial-up connectivity. A dimension that a limit does not
  reach SHALL NOT leave the clause unresolved.
- Each clause of CIP-003-9 SHALL bind only for a `utility` with a `low` impact
  system, and the dial-up item only when the system has dial-up connectivity.
- Each title SHALL name the limit of the clause to a rating, a connectivity or a
  control center.
- The source profile and the submission profile of FR-049 SHALL name this set,
  and the submission profile SHALL reference each of its clauses once.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-069-AC-1 | The set holds exactly the clause ids listed for it in the test data, and its omitted ids and clause ids together equal the ids of the four selected parts of the standards. | Test |
| FR-069-AC-2 | `quire clauses evaluate` gives, for each pair of an impact rating and the three yes-or-no values listed in the test, exactly the binding clauses that the test lists from the applicable systems of the standards. | Test |
| FR-069-AC-3 | For a `utility` without any value, every clause is unresolved and each reason names `impact-rating`; with `impact-rating: none`, and for a `supplier`, every clause is not binding. | Test |
| FR-069-AC-4 | The scope names each standard with its version and address, states `compared_by_maintainer`, and says that the set is not independently verified. | Test and inspection |

## Dependencies

- **Upstream**: [FR-049](./FR-049-nerc-cip-software-evidence.md),
  [FR-065](./FR-065-clause-pack-scope.md).

## References

- <https://www.nerc.com/globalassets/standards/reliability-standards/cip/cip-003-9.pdf>
- <https://www.nerc.com/globalassets/standards/reliability-standards/cip/cip-004-7.pdf>
- <https://www.nerc.com/globalassets/standards/reliability-standards/cip/cip-005-7.pdf>
- <https://www.nerc.com/globalassets/standards/reliability-standards/cip/cip-007-6.pdf>
