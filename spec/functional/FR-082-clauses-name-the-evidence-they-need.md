---
id: FR-082
title: "Clauses name the kind of evidence and the facts that they need"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/US-001"
    type: implements
  - target: "ix://agent-ix/quire-rs/FR-106"
    type: references
  - target: "ix://agent-ix/spec-artifacts-process/FR-029"
    type: references
---
# FR-082: Clauses name the kind of evidence and the facts that they need

## Description

Some outputs are documents that the customer keeps, such as a written procedure. Any
module can declare a record for one, and this module does not know which modules are
installed. A clause that such a record can answer SHALL therefore name with `needs` the
kind of evidence and the facts that the record must show, and no record type.

## Behavior

- Exactly these clauses SHALL name `needs`, with the kinds and facts of
  spec-artifacts-process [FR-029](ix://agent-ix/spec-artifacts-process/FR-029):

| Clause set | Output | Kind | Facts | Clauses |
|---|---|---|---|---|
| `cmmc-level-2` | `training-records` | `completed-training` | `person`, `subject`, `completed`, `date` | `AT.L2-3.2.1`, `AT.L2-3.2.2`, `AT.L2-3.2.3` |
| `csf` | `policy-documentation` | `company-policy` | `statement`, `owner`, `revision` | `GV.PO-01` |
| `csf` | `policy-documentation` | `company-policy` | `statement`, `revision`, `review_cycle` | `GV.PO-02` |
| `nis2-2024-2690` | `incident-report` | `incident-report` | `what_happened`, `notice` | `23.1`, `23.4(b)` |
| `nis2-2024-2690` | `incident-report` | `incident-report` | `notice` | `23.2`, `23.4(a)`, `23.4(c)`, `23.4(e)` |
| `nis2-2024-2690` | `incident-report` | `incident-report` | `what_happened`, `notice`, `recovery` | `23.4(d)` |
| `nis2-2024-2690` | `risk-management-evidence` | `recovery-drill` | `plan`, `backup_check`, `timed_restore`, `lessons` | `21.2.c` |
| `csf` | `control-implementation` | `recovery-drill` | `plan`, `timed_restore` | `RC.RP-01` |
| `csf` | `control-implementation` | `recovery-drill` | `backup_check`, `timed_restore` | `PR.DS-11`, `RC.RP-03` |
| `csf` | `control-implementation` | `recovery-drill` | `timed_restore`, `lessons` | `ID.IM-02` |

- `training-records`: A training counts when it says who finished what and when. A failed training does not show `completed`.
- `policy-documentation`: GV.PO-01 asks for a policy that someone is responsible for. GV.PO-02 asks for its review.
- `incident-report`: Each clause asks for one step of the reporting, so it needs the facts of that step only. A person reads who was told, and when.
- `recovery-drill`: the kind is declared by spec-objects-operational
  [FR-012](ix://agent-ix/spec-objects-operational/FR-012). Each such clause also needs
  `timed_restore`, so that a failed drill never counts. Whether the drill is signed by a
  trusted key is checked by `quoin recovery-evidence`.
- A drill covers the backup and recovery part of NIS2 `21.2.c`. Business continuity
  and crisis response need other records, although no `needs` names them.
- CSF `RC.RP-05` SHALL NOT name the kind. It asks that restored assets are verified,
  and no fact of the kind says that the restored data was checked.
- NIS2 `23.3` SHALL NOT name a kind. Whether an incident is significant is a judgment that no fact shows.
- `needs` SHALL NOT change what the output accepted before. The producers of its catalog entry stay as they are.
- A record that shows the facts is evidence that was supplied. Whether what it says is true and enough stays a person's judgment.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-082-AC-1 | The clauses that name `needs`, and what each names, are those of the table. | Test |
| FR-082-AC-2 | Each output under `needs` is an expected output of its clause. | Test |

## Dependencies

- **Upstream**: quire-rs FR-106, which reads `needs`, and spec-artifacts-process FR-029,
  which declares the kinds. An engine without FR-106 ignores `needs`,
  or refuses the clause set when it checks the members of one (quire-rs FR-073-AC-15).
- **Downstream**: `agent-ix/dossier`, which accepts a record by the facts that it shows.
