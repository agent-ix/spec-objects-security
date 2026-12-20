---
id: SINK-LLM-COVERED
title: "SupportAssistantPrompt"
type: data_sink
object: data_sink
kind: llm_prompt
processor_agreement: covered
processor: part_api
audience_roles: [support_agent]
region: [eu]
purpose: [answer-support-requests]
relationships:
  - target: CLASS-001
    type: carries
---
# [SINK-LLM-COVERED] SupportAssistantPrompt

The prompt sent to the support assistant model. The processor agreement covers health and personal data at this sink.
