---
id: SOUP-022
title: "ExampleFirmware2"
type: soup_record
object: soup_record
purl: "pkg:generic/example-firmware@2.0.0"
version: "2.0.0"
relationships:
  - target: ix://example-org/security-kb/FR-001
    type: references
serves:
  - ix://example-org/security-kb/FR-001
---
# [SOUP-022] ExampleFirmware2

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| component_id | UUID | 1..1 | identity |
| purl | String | 1..1 | minLength: 1 |
