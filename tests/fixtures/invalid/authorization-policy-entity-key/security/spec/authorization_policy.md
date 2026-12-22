---
id: AUTH-POLICY-001
title: "Authorization policy example"
type: authorization_policy
object: authorization_policy
policy_language: cedar
policy_file: policies/example.cedar
schema_file: schemas/example.cedarschema
cedar_entities:
  principal_type: User
  unexpected: not-allowed
  roles:
    " ROLE-example ": Role::"example"
  resources:
    ASSET-example: Document
  actions:
    read: Action::"read"
question_trace_bindings:
  - role_id: ROLE-example
    asset_id: ASSET-example
    verb: read
    trace_ids: [FR-001-AC-1]
  - principal_type: "Example::User"
    action: "Action::\"read\""
    resource_type: "Example::Document"
    trace_ids: [FR-001-AC-2]
---
# [AUTH-POLICY-001] Authorization policy example

## Purpose

Describe what access the policy governs.
