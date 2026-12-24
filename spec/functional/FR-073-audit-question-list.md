---
id: FR-073
title: "An audit question list has one published format"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/US-001"
    type: implements
  - target: "ix://agent-ix/spec-objects-security/FR-002"
    type: depends_on
---
# FR-073: An audit question list has one published format

## Description

The module SHALL publish one format for a list of audit questions, so that the
author of a clause pack and a program that audits evidence read the same
definition. A list states what to ask. It SHALL NOT hold an answer, a verdict or
a score.

## Inputs

- A JSON document written by the author of a list.

## Outputs

- The `AuditQuestionListV1` schema and its support schema `AuditQuestionV1`.
- One example list at `spec_objects_security/examples/audit-question-list.json`.
  The example shows the format and is not the question list of any regulation.
- The question lists of the module at `spec_objects_security/questions/`:
  `nis2.json`, `cra.json` and `nerc-cip.json`.

## Behavior

- A list SHALL have `schema` with the value `audit-question-list/v1`, a non-blank
  `title`, a non-blank `regulation` that names the regulation or standard the
  questions are about, and `questions` with at least one question.
- `questions` SHALL be an object whose keys are the question ids, so that a list
  holds one question for an id. An id SHALL be 1 to 64 characters from ASCII
  letters, digits, `.`, `_` and `-`, starting with a letter or digit.
- The author of a list SHALL keep the id of a question when its wording changes,
  and SHALL NOT give a used id to another question. The `question` of an audit
  finding ([FR-072](./FR-072-audit-finding-record.md)) is this id.
- A question SHALL have a non-blank `text` in the author's own words, `clauses`
  with at least one clause reference and `evidence` with at least one evidence
  kind.
- A clause reference SHALL be the `ControlMapping` record of
  [FR-014](./FR-014-control-mappings-are-clause-references.md): a clause set key
  `authority/id@version` and a clause id.
  The `clauses` member of a question is a list of these records. It is not the
  clause grammar of semantic-core, which a declaration record carries under the
  same name (FR-004-CON-1).
- A verdict is about the question. The clauses say what the question is about,
  and a reader SHALL NOT report a clause as met from the verdict on a question
  that names it.
- An evidence kind SHALL be a producer kind as a clause set output catalog states
  it ([FR-058](./FR-058-clause-output-evidence-producers.md)). The vocabulary is
  open. A kind has no leading or trailing whitespace.
- A clause reference or an evidence kind SHALL appear once in a question.
- The list and each question SHALL admit no other member.
- A module that has question lists SHALL keep each as one JSON file at
  `<module>/questions/<name>.json`, beside its `clauses/` directory. The files of
  that directory are the lists of the module. The manifest declares none.
- The npm package of this module SHALL carry its `questions/` directory.
- Every clause that a shipped list names SHALL be a clause of a clause set that
  the same module ships. Every evidence kind of a question SHALL be a producer
  kind of an expected output of one of the clauses of that question.
- A question in a shipped list is a request an auditor can make, in the own words
  of its author. It SHALL NOT hold text of the regulation or standard.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-073-AC-1 | The example list validates against `AuditQuestionListV1`. | Test |
| FR-073-AC-2 | A list fails validation when `schema`, `title`, `regulation` or `questions` is missing or has another value than stated, when it has no question, or when a question id breaks the id rule. | Test |
| FR-073-AC-3 | A question fails validation when `text`, `clauses` or `evidence` is missing, empty or blank, when a clause reference or a kind is malformed or repeated, or when the list or the question has another member, such as a score or a verdict. | Test |
| FR-073-AC-4 | Every list in `questions/` and the example validate, every clause they name is held by a clause set of this module, and every evidence kind of a question is a producer kind of an expected output of one of its clauses. | Test |
| FR-073-AC-5 | The npm package carries each file of `questions/`. | Test |
| FR-073-AC-6 | No question text of a shipped list is text of the regulation or standard. | Inspection |

## Dependencies

- **Upstream**: [FR-014](./FR-014-control-mappings-are-clause-references.md) defines the clause reference; [FR-058](./FR-058-clause-output-evidence-producers.md) states the producer kinds.
- **Downstream**: clause packs write question lists; a program that audits evidence reads them.
