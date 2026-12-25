---
id: SOUP-011
title: "ExampleParserLibShared"
type: soup_record
object: soup_record
purl: "pkg:cargo/example-parser-lib@2.4.0"
name: example-parser-lib
version: "2.4.0"
supplier: unknown
serves:
  - ix://example-org/unloaded-kb/FR-100
known_anomalies:
  - statement: "Rejects inputs over 16 MiB without an error code."
    source_ref: ix://example-org/security-kb/ANOM-001
support_status: community_supported
end_of_support: 2027-06-30
disposition_clause: SOUP-RISK-EXAMPLE-010
---
# [SOUP-011] ExampleParserLibShared

The shared service parses requests with this library; it serves
[FR-100](ix://example-org/unloaded-kb/FR-100) in another repository.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| component_id | UUID | 1..1 | identity |
| purl | String | 1..1 | minLength: 1 |
| version | String | 0..1 |  |
