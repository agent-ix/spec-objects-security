---
id: AUTH-POLICY-001
title: "Authorization policy example"
type: authorization_policy
object: authorization_policy
policy_language: cedar
policy_file: policies/example.cedar
schema_file: schemas/example.cedarschema
cedar_entities:
  principal_type: Example::User
  roles:
    ROLE-example: Example::Role::"example"
  resources:
    ASSET-example: Example::Document
  actions:
    read: Example::Action::"invoice.read"
question_trace_bindings:
  - role_id: ROLE-example
    asset_id: ASSET-example
    verb: read
    trace_ids: [FR-001-AC-1]
  - principal_type: "Example::User"
    action: "Example::Action::\"invoice.read\""
    resource_type: "Example::Document"
    trace_ids: [FR-001-AC-2]
relationships:
  - type: governs
    target: ix://example-org/security-kb/ROLE-001
  - type: governs
    target: ix://example-org/security-kb/PERM-001
  - type: governs
    target: ix://example-org/security-kb/CLASS-001
  - type: references
    target: ix://example-org/security-kb/POL-001
---
<!-- authorization_policy authoring template. The optional cedar_entities
     block maps role ids, asset ids and permission verbs to authored Cedar
     names. Each question_trace_bindings row selects exactly one key form:
     role_id/asset_id/verb for ordinary-question projection, or
     principal_type/action/resource_type for change-impact projection.
     While the Cedar policy file is not written yet, state
     policy_state: planned and leave policy_file and question_trace_bindings
     out; schema_file is then optional. -->
# [AUTH-POLICY-001] Authorization policy example

## Purpose

Describe what access the policy governs.
