---
id: THREAT-SHARED
title: "SessionFixation"
type: threat
object: threat
stride_category: spoofing
vector: "a session identifier fixed by the attacker before the victim signs in"
---
# [THREAT-SHARED] SessionFixation

A threat another repository owns, which a security requirement in the security
repository answers across repositories.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| threat_id | UUID | 1..1 | identity |
| stride_category | String | 1..1 | minLength: 1 |
