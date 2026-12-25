---
id: FR-058
title: "Clause outputs declare evidence producer kinds"
type: FR
---
# FR-058: Clause outputs declare evidence producer kinds

## Description

The module SHALL list one or more retained evidence producer kinds that
meaningfully demonstrate the claim in every published output catalog entry.
Each clause SHALL declare at least one expected output.

An output that lists `customer-artifact` MAY also list `repository-record:<type>`
for a typed record of the repository, where this module declares the type and the
type has a place for what the description names. The customer then gives either
one, and neither is judged. `patch-records` of the NERC CIP software set SHALL
list `patch_source`, `patch_evaluation`, `patch_decision` and
`vulnerability_assessment`
([FR-075](./FR-075-patch-evaluation-and-vulnerability-assessment.md)) beside its
other kinds.

Quoin's existing FR-211 discharge prerequisites still apply: a matching
retained kind alone does not establish a direct result.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-058-AC-1 | All outputs in NIST SSDF 1.1, CISA SSD attestation 1.0, NIST CSF 2.0, NIST SP 800-53 5.2.0, EU CRA 2024/2847, NIS2 2024/2690, NERC CIP software 2026, CMMC Level 2, and OWASP ASVS 5.0.0 have non-empty, supported producer lists that match the evidence needed for their claims. SSDF practice implementation and CISA attestation evidence include `run` and `customer-artifact`. No clause has an empty `expectedOutputs` array, and each named policy clause references only its authored-document output. | Test |
| FR-058-AC-2 | For a binding clause with a valid, in-force direct fact and no unresolved approval prerequisite that cites a retained customer artifact listed by the clause's expected output, the package consumer (FR-070) discharges the clause as attested and says that the content of the record is not judged. It leaves the otherwise identical wrong-kind fact open with a kind mismatch. | Test |

## Dependencies

- FR-035
- FR-037
- FR-051
- FR-069
