---
id: AUTH-POLICY-BODY
title: "Policy body text extraction test"
type: authorization_policy
object: authorization_policy
policy_language: cedar
policy_file: policies/example.cedar
schema_file: schemas/example.cedarschema
---
# [AUTH-POLICY-BODY] Policy body text extraction test

## Purpose

This policy governs read access. Body marker: `BODY_SOURCE_ONLY`. Its source includes `permit(principal, action, resource);`.
