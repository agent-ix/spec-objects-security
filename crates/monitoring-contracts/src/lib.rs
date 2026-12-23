//! The run-time monitoring contracts of the Agent IX security module (FR-061,
//! FR-063), for a program that writes or reads them: the schemas of the numbered
//! monitor event, of the numbered sink event and of the monitoring session result.
//!
//! Every text is the shipped file, included when the crate is compiled. The
//! crate evaluates no rule.
//!
//! The feature `examples` adds the access-logging rule, the example results, and
//! the example streams of both events. Each example of sink events comes with its
//! generated rule. They are for the tests of such a program.

#[cfg(feature = "examples")]
mod examples;
#[cfg(feature = "examples")]
pub use examples::{
    Counts, ENDED, EXAMPLES, Example, Expected, FSL_VERSION, REQUEST, RESULTS_REFUSED,
    RESULTS_VALID, RULE, SINK_EXAMPLES, SinkExample, Verdict, WindowVerdict,
};

macro_rules! id {
    ($name:literal) => {
        concat!(
            "https://schemas.agent-ix.org/agent-ix/spec-objects-security/",
            $name,
            ".json"
        )
    };
}

macro_rules! schema {
    ($name:literal) => {
        (
            id!($name),
            include_str!(concat!(
                "../../../spec_objects_security/schemas/",
                $name,
                ".json"
            )),
        )
    };
}

/// The `$id` of the schema of one numbered monitor event.
pub const EVENT_SCHEMA_ID: &str = id!("NumberedMonitorEventV1");
/// The `$id` of the schema of one numbered sink event.
pub const SINK_EVENT_SCHEMA_ID: &str = id!("NumberedSinkEventV1");
/// The `$id` of the schema of a monitoring session result.
pub const RESULT_SCHEMA_ID: &str = id!("MonitoringSessionResultV1");

/// The `$id` and text of these three schemas and of every schema of the module that
/// they refer to, directly or not.
pub const SCHEMAS: &[(&str, &str)] = &[
    schema!("AccessObservation"),
    schema!("AccessObservationClassification"),
    schema!("AccessObservationKind"),
    schema!("AccessObservationSample"),
    schema!("AccessObservationText"),
    schema!("FslVersion"),
    schema!("MonitorCount"),
    schema!("MonitorSequence"),
    schema!("MonitorWindowCountsV1"),
    schema!("MonitoringCountsV1"),
    schema!("MonitoringGapV1"),
    schema!("MonitoringGapsV1"),
    schema!("MonitoringOutcomeV1"),
    schema!("MonitoringPeriodV1"),
    schema!("MonitoringReasonV1"),
    schema!("MonitoringRuleName"),
    schema!("MonitoringRuleV1"),
    schema!("MonitoringSessionResultV1"),
    schema!("MonitoringSourceName"),
    schema!("MonitoringViolationV1"),
    schema!("MonitoringViolationsV1"),
    schema!("NumberedMonitorEventV1"),
    schema!("NumberedSinkEventV1"),
    schema!("RegulatedDataCategory"),
    schema!("Rfc3339Instant"),
    schema!("Sha256Digest"),
    schema!("SinkObservation"),
    schema!("SinkObservationCategories"),
    schema!("SinkObservationCategory"),
    schema!("SinkObservationKind"),
    schema!("SinkObservationSample"),
    schema!("SinkWindowCountsV1"),
    schema!("SinkWriteCountsV1"),
];

/// The `$id` of each schema that [`SCHEMAS`] refer to and that this crate does not
/// hold.
pub const EXTERNAL_SCHEMA_IDS: &[&str] =
    &["https://schemas.agent-ix.org/semantic-core/0.4.4/Identifier.json"];
