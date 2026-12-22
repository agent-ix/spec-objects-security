---
id: AUTH-POLICY-001
title: "Authorization policy example"
type: authorization_policy
object: authorization_policy
policy_language: cedar
policy_file: policies/example.cedar
schema_file: schemas/example.cedarschema
relationships:
  - type: references
    target: ix://agent-ix/spec-objects-security/POLICY-example
    extra: forbidden
question_trace_bindings:
  - role_id: ROLE-example
    asset_id: ASSET-example
    verb: read
    trace_ids: [FR-001-AC-1]
  - principal_type: "Example::User"
    action: 'Example::Action::"read"'
    resource_type: "Example::Document"
    trace_ids: [FR-001-AC-2]
---
# [AUTH-POLICY-001] Authorization policy example

## Purpose

Describe what access the policy governs.
