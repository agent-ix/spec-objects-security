---
id: CONN-LOG
title: "LogShipment"
type: connection
object: connection
relationships:
  - target: CLASS-HEALTH
    type: carries
  - target: SINK-APP-LOG
    type: delivers_to
---
# [CONN-LOG] LogShipment

The only way in which data reaches SINK-APP-LOG.
