---
id: SOUP-021
title: "ExampleFirmware1"
type: soup_record
object: soup_record
purl: "pkg:generic/example-firmware@1.0.0"
version: "1.0.0"
relationships:
  - target: ix://example-org/security-kb/FR-001
    type: references
serves:
  - ix://example-org/security-kb/FR-001
---
# [SOUP-021] ExampleFirmware1

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| component_id | UUID | 1..1 | identity |
| purl | String | 1..1 | minLength: 1 |
