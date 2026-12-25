---
id: FR-080
title: "A rejected control that names a risk or a threat is reported"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/US-001"
    type: implements
  - target: "ix://agent-ix/spec-objects-security/FR-027"
    type: depends_on
---
# FR-080: A rejected control that names a risk or a threat is reported

## Description

`untreated-risk` and `threat-without-treatment` ([FR-027](./FR-027-threat-treatment-and-completeness-rules.md)) are
satisfied by any incoming `mitigates` edge. A control that a person has rejected, or one that is out of date, therefore
still clears them. The module SHALL report a rejected control that claims to treat a risk or a threat, so that the cleared
finding is not the last word.

## Inputs

- `control` documents and their frontmatter `status` and `mitigates` relationships.

## Outputs

- Two `traceability.flow_rules` with the checks `rejected-control-treats-risk` and `rejected-control-treats-threat`.
- `ControlFrontmatter.json`, which declares `status`.

## Behavior

- A `control` whose frontmatter `status` is `rejected` and that names a `risk` with `mitigates` SHALL raise a
  `rejected-control-treats-risk` warning on the control.
- A `control` whose frontmatter `status` is `rejected` and that names a `threat` with `mitigates` SHALL raise a
  `rejected-control-treats-threat` warning on the control.
- A `control` that states no `status`, or another one, SHALL raise neither warning.
- A rejected control still settles `untreated-risk` and `threat-without-treatment`. Quire's flow conditions read all the
  controls reached together, and `to_where` accepts only listed values, so neither can leave out rejected controls and keep
  those that state no `status`.
- The module has no expiry date for a `control`: a `control` that states `expires_at` or `validity_interval` is refused.
  No rule compares a date or `verification_interval_days` with today.
  A control that is out of date settles both findings and raises no warning.
- A reader of a risk or a threat SHALL NOT take a missing finding to mean that a control is in force.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-080-AC-1 | A rejected `control` that names a `risk` with `mitigates` raises `rejected-control-treats-risk`, and the risk raises no `untreated-risk`. | Test |
| FR-080-AC-2 | A rejected `control` that names a `threat` with `mitigates` raises `rejected-control-treats-threat`. | Test |
| FR-080-AC-3 | A `control` with no `status`, or with `status: approved`, raises neither warning and settles `untreated-risk`. | Test |
| FR-080-AC-4 | A `control` with a `verification_interval_days` raises no finding for its age and settles `untreated-risk`. | Test |

## Dependencies

- **Upstream**: [FR-027](./FR-027-threat-treatment-and-completeness-rules.md)
