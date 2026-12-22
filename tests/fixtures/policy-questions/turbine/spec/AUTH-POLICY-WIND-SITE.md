---
id: AUTH-POLICY-WIND-SITE
title: "Wind site access policy"
type: authorization_policy
object: authorization_policy
policy_language: cedar
policy_file: policies/wind-site.cedar
schema_file: policies/wind-site.cedarschema
cedar_entities:
  principal_type: WindSite::User
  roles:
    ROLE-SITE-OPERATOR: WindSite::Role::"site-operator"
    ROLE-SUPPLIER-TECHNICIAN: WindSite::Role::"supplier-technician"
  resources:
    ASSET-TURBINE-7: WindSite::Turbine7
    ASSET-SPARE-PARTS: WindSite::SparePartsRegister
  actions:
    change_settings: WindSite::Action::"change_settings"
    read: WindSite::Action::"read"
relationships:
  - {type: governs, target: ix://example-org/wind-site/ROLE-SITE-OPERATOR}
  - {type: governs, target: ix://example-org/wind-site/ROLE-SUPPLIER-TECHNICIAN}
---
# [AUTH-POLICY-WIND-SITE] Wind site access policy

## Purpose

Only the site operator changes the settings of the turbine. A supplier
technician reads its measurements.
