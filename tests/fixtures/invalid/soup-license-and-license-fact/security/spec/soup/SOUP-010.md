---
id: SOUP-010
title: "ExampleParserLib"
type: soup_record
object: soup_record
purl: "pkg:cargo/example-parser-lib@2.3.1"
name: example-parser-lib
version: "2.3.1"
supplier: unknown
license: Apache-2.0
license_fact_ref: ix://example-org/security-kb/SOUP-012
serves:
  - ix://example-org/security-kb/FR-001
known_anomalies:
  - statement: "Rejects inputs over 16 MiB without an error code."
    source_ref: ix://example-org/security-kb/ANOM-001
support_status: community_supported
end_of_support: 2027-06-30
disposition_clause: SOUP-RISK-EXAMPLE-010
---
# [SOUP-010] ExampleParserLib

The token API parses requests with this library; it serves
[FR-001](ix://example-org/security-kb/FR-001).

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| component_id | UUID | 1..1 | identity |
| purl | String | 1..1 | minLength: 1 |
| version | String | 0..1 |  |
