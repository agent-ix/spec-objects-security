---
id: FR-058
title: "Clause outputs declare evidence producer kinds"
type: FR
---
# FR-058: Clause outputs declare evidence producer kinds

## Description

Each output in a published security clause set SHALL declare the retained
evidence producer kinds that can meaningfully demonstrate that output. Quoin
SHALL count evidence toward an output only when the retained evidence kind is
declared by that output. Each clause SHALL declare at least one expected
output.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-058-AC-1 | All outputs in the eight published security clause sets have a non-empty list of supported producer kinds; the list is semantically appropriate to the output, and SSDF practice implementation and CISA attestation evidence include `run` and `customer-artifact`. No clause has an empty expectedOutputs array, and the named stable clauses in the test refer to their expected output catalog keys. | A traced test asserts stable output keys, non-empty clause output lists and clause references in all eight catalogs and checks exact producer mappings. |
| FR-058-AC-2 | Quoin discharge results are direct for retained evidence whose producer kind is listed by the clause's expected output, and remain open with a kind mismatch for retained evidence whose producer kind is not listed. | A traced integration test uses Quire clause evaluation and Quoin discharge with positive and wrong-kind evidence records. |

## Dependencies

- FR-035
- FR-037
- FR-051
