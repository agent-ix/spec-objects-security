//! The values that the record schemas accept and refuse, as the requirements
//! name them. The records are written by hand here, so these tests also stand
//! for a record that did not come from the Markdown reader.

mod support;

use std::collections::BTreeSet;

use ix_trace_rs::trace;
use jsonschema::Validator;
use serde_json::{Value, json};
use support::monitoring::validator;
use support::shipped::{manifest, models, object_types};

fn field(name: &str, scalar: &str) -> Value {
    json!({ "name": name, "type": { "target": { "kind": "KernelScalar", "value": scalar } } })
}

fn identity() -> Value {
    with(&field("id", "UUID"), "identity", json!(true))
}

fn clause() -> Value {
    json!({ "language": "ocl", "clauseId": "HasAnOwner" })
}

fn operation(params: &[Value]) -> Value {
    json!({ "name": "authorize", "params": params })
}

fn with(record: &Value, key: &str, value: Value) -> Value {
    let mut record = record.clone();
    record[key] = value;
    record
}

fn without(record: &Value, key: &str) -> Value {
    let mut record = record.clone();
    let removed = record.as_object_mut().expect("a record").remove(key);
    assert!(removed.is_some(), "no {key} in {record}");
    record
}

/// A smallest record of a model: the rows and keys its requirement asks for.
fn base(model: &str) -> Value {
    let identified = |rows: &[&str]| {
        let rows = rows.iter().map(|name| field(name, "String"));
        json!({ "fields": ([identity()].into_iter().chain(rows).collect::<Vec<_>>()) })
    };
    match model {
        "AuthFlow" => json!({ "operations": [operation(&[field("code", "String")])] }),
        "Policy" | "PasswordPolicy" | "CorsPolicy" | "SessionConfig" => {
            json!({ "clauses": [clause()] })
        }
        "AuditEvent" => json!({ "fields": [field("occurred_at", "Timestamp")] }),
        "AnomalyRecord" => {
            let minimum = json!([{
                "kind": "MinLengthConstraint",
                "value": { "keyword": "minLength", "value": 1 },
            }]);
            let statement = with(&field("statement", "String"), "constraints", minimum);
            json!({ "fields": [identity(), statement] })
        }
        "Control" => json!({
            "clauses": [clause()],
            "fields": [identity(), field("effectiveness", "String")],
        }),
        "TrustBoundary" => with(&identified(&["trust_level"]), "clauses", json!([clause()])),
        "Threat" => identified(&["stride_category"]),
        "Vulnerability" => identified(&["severity"]),
        "Risk" => with(
            &identified(&["likelihood", "impact"]),
            "decision",
            json!("undecided"),
        ),
        "AuditFinding" => with(
            &identified(&["status"]),
            "evidence_read",
            json!([{"file": "logs/access.md"}]),
        ),
        "DataClassification" => identified(&["level"]),
        "SoupRecord" => identified(&["purl"]),
        "ThreatModel" => {
            let model = with(&identified(&[]), "method", json!("stride_per_element"));
            with(&model, "reviewed_by", json!("A. Person"))
        }
        "ControlFrontmatter" | "AuditEventFrontmatter" => json!({}),
        _ => identified(&[]),
    }
}

/// One model with a record that it accepts.
struct Case {
    model: &'static str,
    validator: Validator,
    base: Value,
}

impl Case {
    fn new(model: &'static str) -> Self {
        let case = Self {
            model,
            validator: validator(model),
            base: base(model),
        };
        case.accepts(&case.base);
        case.refuses(&json!("not an object"), "");
        case
    }

    fn accepts(&self, record: &Value) {
        let errors: Vec<String> = self
            .validator
            .iter_errors(record)
            .map(|error| format!("{}: {error}", error.instance_path()))
            .collect();
        assert!(errors.is_empty(), "{} {record}: {errors:?}", self.model);
    }

    /// The record is refused, with an error at `at` or below it.
    fn refuses(&self, record: &Value, at: &str) {
        let places: Vec<String> = self
            .validator
            .iter_errors(record)
            .map(|error| error.instance_path().to_string())
            .collect();
        assert!(!places.is_empty(), "{} accepts {record}", self.model);
        assert!(
            places.iter().any(|place| place.starts_with(at)),
            "{} {record}: refused at {places:?}, not at {at}",
            self.model
        );
    }

    fn accepts_values(&self, key: &str, values: &[Value]) {
        for value in values {
            self.accepts(&with(&self.base, key, value.clone()));
        }
    }

    fn refuses_values(&self, key: &str, values: &[Value]) {
        for value in values {
            self.refuses(&with(&self.base, key, value.clone()), &format!("/{key}"));
        }
    }

    /// The model declares no such key and refuses a record that carries it.
    fn refuses_key(&self, key: &str, value: Value) {
        assert!(models()[self.model]["properties"].get(key).is_none());
        self.refuses(&with(&self.base, key, value), "");
    }
}

fn relation() -> Value {
    json!({
        "verb": "protects",
        "category": "governance",
        "target": "ix://example-org/security-kb/ASSET-001",
    })
}

#[test]
#[trace("FR-004-AC-2")]
fn an_asset_needs_a_field_that_identifies_it() {
    let asset = Case::new("Asset");
    asset.refuses(&json!({ "fields": [field("id", "UUID")] }), "/fields");
    asset.refuses(&json!({ "fields": [] }), "/fields");
    asset.refuses(&json!({}), "");
    asset.refuses(&json!("an asset must be an object"), "");
}

#[test]
#[trace("FR-074-AC-2", "FR-074-AC-3")]
fn an_asset_categorisation_schema_requires_its_object_and_decision_fields() {
    let schema = validator("AssetCategorisation");
    let valid = json!({
        "id": "CAT-001",
        "title": "Example categorisation",
        "type": "asset_categorisation",
        "asset": "ix://example-org/security-kb/ASSET-001",
        "determination": "in_scope",
        "impact_rating": "high",
    });
    assert!(schema.is_valid(&valid), "valid categorisation rejected");
    for key in [
        "id",
        "title",
        "type",
        "asset",
        "determination",
        "impact_rating",
    ] {
        let mut missing = valid.clone();
        missing.as_object_mut().unwrap().remove(key);
        assert!(!schema.is_valid(&missing), "missing {key} accepted");
    }
    assert!(!schema.is_valid(&json!("not a categorisation object")));
}

#[test]
#[trace("FR-074-AC-2")]
fn the_zone_conduit_and_responsibility_schemas_require_their_authored_fields() {
    let cases = [
        (
            "SecurityZone",
            json!({
                "id": "ZONE-001",
                "title": "Example zone",
                "type": "security_zone",
                "target_level": "level_2",
            }),
        ),
        (
            "SecurityConduit",
            json!({
                "id": "CONDUIT-001",
                "title": "Example conduit",
                "type": "security_conduit",
                "target_level": "unknown",
            }),
        ),
        (
            "SecurityResponsibility",
            json!({
                "id": "RESP-001",
                "title": "Example responsibility",
                "type": "security_responsibility",
                "party": "Example Ltd",
                "party_role": "asset_owner",
            }),
        ),
    ];
    let schemas = models();
    for (model, valid) in cases {
        let schema = validator(model);
        assert!(
            schema.is_valid(&valid),
            "{model} refuses its minimum record"
        );
        for key in schemas[model]["required"].as_array().unwrap() {
            let key = key.as_str().unwrap();
            let mut missing = valid.clone();
            missing.as_object_mut().unwrap().remove(key);
            assert!(!schema.is_valid(&missing), "{model} accepts missing {key}");
        }
        assert!(
            !schema.is_valid(&json!("not an object")),
            "{model} accepts a scalar"
        );
    }
}

#[test]
#[trace("FR-004-AC-1", "FR-048-AC-3")]
fn a_dpia_schema_requires_each_authored_assessment_field() {
    let schema = validator("Dpia");
    let valid = json!({
        "id": "DPIA-001",
        "title": "Example assessment",
        "type": "dpia",
        "risks": "Unauthorized access to personal data.",
        "measures": "Encrypt stored records.",
        "dpo_advice": "Review access controls quarterly.",
        "sign_off": "Approved by the controller.",
    });
    assert!(schema.is_valid(&valid), "complete DPIA rejected");
    for key in [
        "id",
        "title",
        "type",
        "risks",
        "measures",
        "dpo_advice",
        "sign_off",
    ] {
        let mut missing = valid.clone();
        missing.as_object_mut().unwrap().remove(key);
        assert!(!schema.is_valid(&missing), "missing {key} accepted");
    }
    for key in ["risks", "measures", "dpo_advice", "sign_off"] {
        for value in ["", "   "] {
            let mut blank = valid.clone();
            blank[key] = json!(value);
            assert!(!schema.is_valid(&blank), "blank {key} accepted");
        }
    }
    assert!(!schema.is_valid(&json!("not a DPIA object")));
}

#[test]
#[trace("FR-004-AC-3")]
fn a_role_has_no_operation_and_a_permission_or_scope_no_relation() {
    let operations = json!([operation(&[])]);
    Case::new("Role").refuses_key("operations", operations);
    for model in ["Permission", "Scope"] {
        Case::new(model).refuses_key("relations", json!([relation()]));
    }
    // The same relation is good where the model has the key.
    let role = Case::new("Role");
    role.accepts(&with(&role.base, "relations", json!([relation()])));
}

#[test]
#[trace("FR-004-AC-7")]
fn each_policy_needs_a_clause_and_has_no_operation() {
    for model in ["Policy", "PasswordPolicy", "CorsPolicy", "SessionConfig"] {
        let policy = Case::new(model);
        policy.refuses_values("clauses", &[json!([])]);
        policy.refuses(&json!({}), "");
        policy.refuses_key("operations", json!([operation(&[])]));
        policy.accepts(&with(
            &policy.base,
            "fields",
            json!([field("grade", "String")]),
        ));
    }
    let session = Case::new("SessionConfig");
    session.accepts(&with(
        &session.base,
        "binds_flow",
        json!("ix://example-org/security-kb/FLOW-001"),
    ));
    for value in [json!("not a semantic id"), json!([]), json!({})] {
        session.refuses(&with(&session.base, "binds_flow", value), "/binds_flow");
    }
}

#[test]
#[trace("FR-004-AC-13")]
fn every_clause_item_is_a_semantic_core_clause_ref() {
    let shipped = models();
    for entry in object_types(&manifest()) {
        let file = entry["data_schema"]["schema"].as_str().expect("schema");
        let model = file
            .trim_start_matches("schemas/")
            .trim_end_matches(".json");
        if shipped[model]["properties"].get("clauses").is_none() {
            continue;
        }
        let schema = validator(model);
        let record = with(&base(model), "clauses", json!([clause()]));
        assert!(schema.is_valid(&record), "{model}: {record}");
        assert!(
            !schema.is_valid(&with(&base(model), "clauses", json!([]))),
            "{model}: empty clauses"
        );
        assert!(
            !schema.is_valid(&with(&base(model), "clauses", json!("not an array"))),
            "{model}: non-array clauses"
        );
        for bad in [
            json!({}),
            json!("not a clause"),
            json!({"language":"ocl","clauseId":""}),
        ] {
            let record = with(&base(model), "clauses", json!([bad.clone()]));
            assert!(!schema.is_valid(&record), "{model}: {bad}");
        }
    }
}

#[test]
#[trace("FR-004-AC-8")]
fn an_auth_flow_needs_an_operation_and_has_no_relation() {
    let flow = Case::new("AuthFlow");
    flow.refuses_values("operations", &[json!([])]);
    flow.refuses(&json!({}), "");
    flow.refuses_key("relations", json!([relation()]));
}

#[test]
#[trace("FR-004-AC-1", "FR-004-AC-15")]
fn a_kind_and_a_vector_are_text_and_a_rotation_is_a_whole_unit_duration() {
    let mfa = Case::new("MfaMethod");
    mfa.accepts(&with(&mfa.base, "operations", json!([operation(&[])])));
    for (model, key) in [("MfaMethod", "kind"), ("Threat", "vector")] {
        let case = Case::new(model);
        case.accepts_values(key, &[json!("a"), json!("a longer text")]);
        case.refuses_values(key, &[json!(""), json!(1), json!(["a"]), json!(null)]);
    }
    for (model, key) in [
        ("EncryptionKey", "rotation"),
        ("CsrfToken", "rotation_window"),
    ] {
        let case = Case::new(model);
        case.accepts_values(
            key,
            &[
                "P90D",
                "P2W",
                "P1Y2M3DT4H5M6S",
                "PT15M",
                "P1Y",
                "P1Y3D",
                "P2M",
                "P1WT1H",
                "PT4H6S",
                "PT1S",
            ]
            .map(Value::from),
        );
        case.refuses_values(
            key,
            &[
                "P",
                "PT",
                "P1DT",
                "P1YT",
                "P1D1D",
                "PT1H1H",
                "P1D1Y",
                "P3D2M",
                "PT5M1H",
                "PT1S1M",
                "P1Y2W",
                "P2W3D",
                "P1Y1M1W1D",
                "P0.5D",
                "PT0.5S",
                "P1.5W",
                "90D",
                "quarterly",
                "",
                " P90D",
                "P90D\n",
                "-P1D",
            ]
            .map(Value::from),
        );
        case.refuses_values(key, &[json!(30), json!(["P90D"])]);
    }
}

/// The number of object types in FR-006-AC-4 is older than the module. This
/// test covers each type that declares fields or operations.
#[test]
#[trace("FR-006-AC-4")]
fn no_type_takes_a_field_or_a_parameter_with_a_default() {
    let defaulted = with(
        &field("grade", "String"),
        "default",
        json!({ "kind": "semantic", "value": "effective" }),
    );
    let core = core_field();
    assert!(core.is_valid(&defaulted), "a good field of semantic-core");

    let models = models();
    let (mut fields, mut params) = (0, 0);
    for entry in object_types(&manifest()) {
        let file = entry["data_schema"]["schema"].as_str().expect("schema");
        let model = file
            .trim_start_matches("schemas/")
            .trim_end_matches(".json");
        let properties = &models[model]["properties"];
        let validator = validator(model);
        let good = base(model);
        if properties.get("fields").is_some() {
            let append = |item: Value| {
                let mut rows = good["fields"].as_array().cloned().unwrap_or_default();
                rows.push(item);
                with(&good, "fields", json!(rows))
            };
            assert!(
                validator.is_valid(&append(field("grade", "String"))),
                "{model}"
            );
            assert!(!validator.is_valid(&append(defaulted.clone())), "{model}");
            fields += 1;
        }
        if properties.get("operations").is_some() {
            let list = |item: Value| with(&good, "operations", json!([operation(&[item])]));
            assert!(
                validator.is_valid(&list(field("grade", "String"))),
                "{model}"
            );
            assert!(!validator.is_valid(&list(defaulted.clone())), "{model}");
            params += 1;
        }
    }
    let declaring = |key: &str| {
        models
            .values()
            .filter(|model| model["properties"].get(key).is_some())
            .count()
    };
    assert_eq!(fields, declaring("fields"), "each type with fields");
    assert_eq!(params, declaring("operations"), "each type with operations");
}

/// The validator of a semantic-core field.
fn core_field() -> Validator {
    let schemas = support::monitoring::schemas();
    let id = schemas
        .keys()
        .find(|id| id.ends_with("/FieldDecl.json"))
        .expect("semantic-core FieldDecl")
        .clone();
    let registry = jsonschema::Registry::new()
        .extend(schemas)
        .expect("schema ids")
        .prepare()
        .expect("every $ref resolves offline");
    jsonschema::options()
        .with_registry(&registry)
        .build(&json!({ "$ref": id }))
        .expect("compile the schema")
}

#[test]
#[trace("FR-014-AC-1", "FR-015-AC-1")]
fn a_mapping_requires_a_set_and_a_clause_and_takes_no_third_key() {
    let models = models();
    let required: BTreeSet<_> = support::shipped::strings(&models["ControlMapping"]["required"])
        .into_iter()
        .collect();
    assert_eq!(required, ["set", "clause"].into());
    let control = Case::new("Control");
    let good = json!({ "set": "example.invalid/std@1", "clause": "EX-1" });
    let row = |mapping: Value| with(&control.base, "mappings", json!([mapping]));
    control.accepts(&row(good.clone()));
    for key in ["framework", "control_id", "doc", "title", "text", "note"] {
        control.refuses(&row(with(&good, key, json!("a text"))), "/mappings/0");
    }
    for key in ["set", "clause"] {
        control.refuses(&row(without(&good, key)), "/mappings/0");
    }
}

#[test]
#[trace("FR-014-AC-2")]
fn a_set_is_an_authority_an_id_and_a_version_of_at_most_64_bytes_each() {
    let mapping = validator("ControlMapping");
    let takes =
        |set: &str, clause: &str| mapping.is_valid(&json!({ "set": set, "clause": clause }));
    let (most, over) = ("a".repeat(64), "a".repeat(65));
    assert!(takes("example.invalid/std@1", "EX-1"));
    for set in [
        "example.invalid/std@",
        "example.invalid/@1",
        "/std@1",
        "std@1",
        "a/b/c@1",
        "a/b@1@2",
    ] {
        assert!(!takes(set, "EX-1"), "{set}");
    }
    let sets = |part: &str| {
        [
            format!("{part}/std@1"),
            format!("example.invalid/{part}@1"),
            format!("example.invalid/std@{part}"),
        ]
    };
    for set in sets(&most) {
        assert!(takes(&set, "EX-1"), "{set}");
    }
    for set in sets(&over) {
        assert!(!takes(&set, "EX-1"), "{set}");
    }
    assert!(takes("example.invalid/std@1", &most));
    assert!(!takes("example.invalid/std@1", &over));
    assert!(!takes("example.invalid/std@1", ""));
}

#[test]
#[trace("FR-016-AC-2", "FR-016-AC-5")]
fn a_scope_exclusion_names_its_people_and_its_approval() {
    let exclusion = validator("ScopeExclusion");
    let good = json!({
        "set": "example.invalid/std@1",
        "clause": "EX-1",
        "responsible": "ix://example-org/security-kb/COMP-001",
        "rationale": "The platform owns this clause.",
        "decision": "delegated",
        "decision_owner": "ix://example-org/security-kb/SEC-OWNER-001",
        "approval_ref": "APPROVAL-001",
    });
    assert!(exclusion.is_valid(&good));
    assert!(!exclusion.is_valid(&json!({})));
    for key in ["responsible", "decision_owner", "approval_ref"] {
        assert!(!exclusion.is_valid(&without(&good, key)), "no {key}");
    }
    for key in ["responsible", "decision_owner"] {
        for value in ["COMP-001", "https://example.invalid/COMP-001", ""] {
            let record = with(&good, key, json!(value));
            assert!(!exclusion.is_valid(&record), "{key}: {value}");
        }
    }
    for key in ["rationale", "approval_ref"] {
        for value in ["", " ", "\n"] {
            let record = with(&good, key, json!(value));
            assert!(!exclusion.is_valid(&record), "{key}: {value:?}");
        }
    }
}

#[test]
#[trace("FR-029-AC-2")]
fn an_option_type_is_one_of_three_words() {
    let control = Case::new("Control");
    assert!(control.base.get("option_type").is_none());
    control.accepts_values(
        "option_type",
        &["design", "protective", "information"].map(Value::from),
    );
    control.refuses_values(
        "option_type",
        &[json!("shield"), json!(["design"]), json!(""), json!(null)],
    );
}

#[test]
#[trace("FR-004-AC-16", "FR-032-AC-1", "FR-032-AC-2", "FR-032-AC-3")]
fn a_vulnerability_states_its_lifecycle_in_known_words_people_and_dates() {
    let vulnerability = Case::new("Vulnerability");
    vulnerability.accepts_values(
        "status",
        &["open", "in_remediation", "remediated", "closed"].map(Value::from),
    );
    vulnerability.refuses_values(
        "status",
        &["risk_accepted", "unknown", "Open", ""].map(Value::from),
    );

    let disposed = with(&vulnerability.base, "disposition", json!("Fixed."));
    vulnerability.refuses(&disposed, "");
    vulnerability.accepts(&with(&disposed, "disposition_by", json!("E. Person")));
    for blank in ["", " ", "\t"] {
        vulnerability.refuses(
            &with(&disposed, "disposition_by", json!(blank)),
            "/disposition_by",
        );
        let unnamed = with(&vulnerability.base, "disposition", json!(blank));
        vulnerability.refuses(
            &with(&unnamed, "disposition_by", json!("E. Person")),
            "/disposition",
        );
    }

    for key in ["discovered_at", "disclosed_at", "fixed_at"] {
        vulnerability.accepts_values(
            key,
            &["2026-11-24", "2028-02-29", "2000-02-29", "2026-12-31"].map(Value::from),
        );
        vulnerability.refuses_values(
            key,
            &[
                "2027-02-29",
                "2100-02-29",
                "2026-02-30",
                "2026-04-31",
                "2026-13-01",
                "2026-00-10",
                "2026-01-00",
                "2026-1-1",
                "11/24/2026",
                "2026-11-24T00:00:00Z",
                "today",
                "",
            ]
            .map(Value::from),
        );
    }
}

/// `base` without the row `name`.
fn without_row(record: &Value, name: &str) -> Value {
    let rows = record["fields"].as_array().expect("fields");
    let kept: Vec<&Value> = rows.iter().filter(|row| row["name"] != name).collect();
    assert_eq!(kept.len() + 1, rows.len(), "one row {name}");
    with(record, "fields", json!(kept))
}

#[test]
#[trace(
    "FR-004-AC-4",
    "FR-004-AC-5",
    "FR-004-AC-6",
    "FR-004-AC-10",
    "FR-004-AC-14"
)]
fn a_graded_type_states_its_grade_as_a_row() {
    for (model, row) in [
        ("Threat", "stride_category"),
        ("Vulnerability", "severity"),
        ("Risk", "likelihood"),
        ("Risk", "impact"),
        ("AuditFinding", "status"),
        ("Control", "effectiveness"),
        ("DataClassification", "level"),
        ("TrustBoundary", "trust_level"),
    ] {
        let case = Case::new(model);
        case.refuses(&without_row(&case.base, row), "/fields");
    }
    let classification = Case::new("DataClassification");
    let malformed_field = with(
        &classification.base,
        "fields",
        json!([identity(), { "name": 7, "type": 1 }]),
    );
    classification.refuses(&malformed_field, "/fields");
    for model in ["Control", "TrustBoundary"] {
        let case = Case::new(model);
        case.refuses(&without(&case.base, "clauses"), "");
        case.refuses_values("clauses", &[json!([])]);
    }
    Case::new("Threat").refuses_values("stride_category", &[json!("assume_ok")]);
    Case::new("TrustBoundary").refuses_values("trust_level", &[json!("trusted_by_default")]);
    Case::new("DataClassification").refuses_key("relations", json!([relation()]));
}

#[test]
#[trace("FR-004-AC-9")]
fn an_audit_event_states_when_and_never_which() {
    let event = Case::new("AuditEvent");
    event.refuses_values("fields", &[json!([field("occurred_at", "String")])]);
    let identified = json!([field("occurred_at", "Timestamp"), identity()]);
    event.refuses_values("fields", &[identified]);
    event.refuses_key("operations", json!([operation(&[])]));
}

#[test]
#[trace("FR-006-AC-2")]
fn each_graded_key_takes_its_unassessed_member_and_no_invented_one() {
    for (model, key, unassessed) in [
        ("Vulnerability", "severity", "unknown"),
        ("Risk", "likelihood", "unknown"),
        ("Risk", "impact", "unknown"),
        ("Threat", "stride_category", "unknown"),
        ("Control", "effectiveness", "not_assessed"),
        ("AuditFinding", "status", "unknown"),
        ("DataClassification", "level", "unknown"),
        ("TrustBoundary", "trust_level", "unknown"),
        ("Secret", "lifecycle", "unknown"),
        ("MfaMethod", "factor_kind", "unknown"),
    ] {
        let case = Case::new(model);
        case.accepts_values(key, &[json!(unassessed)]);
        case.refuses_values(key, &[json!("invented"), json!(""), json!(null)]);
    }
}

#[test]
#[trace("FR-006-AC-1")]
fn every_vocabulary_has_exactly_its_closed_requirement_members() {
    let shipped = models();
    for (name, members) in [
        (
            "Severity",
            &["none", "low", "medium", "high", "critical", "unknown"][..],
        ),
        (
            "Likelihood",
            &[
                "rare",
                "unlikely",
                "possible",
                "likely",
                "almost_certain",
                "unknown",
            ][..],
        ),
        (
            "Impact",
            &[
                "negligible",
                "minor",
                "moderate",
                "major",
                "severe",
                "unknown",
            ][..],
        ),
        (
            "StrideCategory",
            &[
                "spoofing",
                "tampering",
                "repudiation",
                "information_disclosure",
                "denial_of_service",
                "elevation_of_privilege",
                "unknown",
            ][..],
        ),
        (
            "ControlEffectiveness",
            &[
                "not_assessed",
                "ineffective",
                "partially_effective",
                "effective",
            ][..],
        ),
        (
            "FindingStatus",
            &[
                "open",
                "in_remediation",
                "remediated",
                "risk_accepted",
                "false_positive",
                "unknown",
            ][..],
        ),
        (
            "ConfidentialityLevel",
            &[
                "public",
                "internal",
                "confidential",
                "restricted",
                "unknown",
            ][..],
        ),
        (
            "TrustLevel",
            &["untrusted", "semi_trusted", "trusted", "unknown"][..],
        ),
        (
            "SecretLifecycle",
            &[
                "proposed",
                "active",
                "rotating",
                "revoked",
                "compromised",
                "unknown",
            ][..],
        ),
        (
            "MfaFactorKind",
            &["knowledge", "possession", "inherence", "unknown"][..],
        ),
    ] {
        assert_eq!(shipped[name]["type"], "string", "{name}");
        assert_eq!(shipped[name]["enum"], json!(members), "{name}");
    }
}

#[test]
#[trace("FR-004-AC-17", "FR-032-AC-8")]
fn an_anomaly_declares_an_identity_and_a_statement_that_is_not_empty() {
    let anomaly = Case::new("AnomalyRecord");
    let statement = anomaly.base["fields"][1].clone();
    let rows = |statement: Value| json!({ "fields": [identity(), statement] });
    anomaly.accepts(&rows(statement.clone()));
    anomaly.refuses(&without_row(&anomaly.base, "id"), "/fields");
    anomaly.refuses(&without_row(&anomaly.base, "statement"), "/fields");
    anomaly.refuses(&rows(without(&statement, "constraints")), "/fields");
    let mut missing_kind = statement.clone();
    missing_kind["constraints"][0]
        .as_object_mut()
        .expect("a constraint")
        .remove("kind");
    anomaly.refuses(&rows(missing_kind), "/fields");
    let mut missing_constraint_value = statement.clone();
    missing_constraint_value["constraints"][0]
        .as_object_mut()
        .expect("a constraint")
        .remove("value");
    anomaly.refuses(&rows(missing_constraint_value), "/fields");
    let mut other_kind = statement.clone();
    other_kind["constraints"][0]["kind"] = json!("MaximumLengthConstraint");
    anomaly.refuses(&rows(other_kind), "/fields");
    let mut non_object_value = statement.clone();
    non_object_value["constraints"][0]["value"] = json!("not a constraint value");
    anomaly.refuses(&rows(non_object_value), "/fields");
    let mut missing_keyword = statement.clone();
    missing_keyword["constraints"][0]["value"]
        .as_object_mut()
        .expect("a constraint value")
        .remove("keyword");
    anomaly.refuses(&rows(missing_keyword), "/fields");
    let mut missing_minimum = statement.clone();
    missing_minimum["constraints"][0]["value"]
        .as_object_mut()
        .expect("a constraint value")
        .remove("value");
    anomaly.refuses(&rows(missing_minimum), "/fields");
    let mut other_keyword = statement.clone();
    other_keyword["constraints"][0]["value"]["keyword"] = json!("maxLength");
    anomaly.refuses(&rows(other_keyword), "/fields");
    let mut other = statement.clone();
    other["type"]["target"]["value"] = json!("Integer");
    anomaly.refuses(&rows(other), "/fields");
    let mut empty = statement;
    empty["constraints"][0]["value"]["value"] = json!(0);
    anomaly.refuses(&rows(empty), "/fields");
}

#[test]
#[trace("FR-010-AC-7", "FR-032-AC-10")]
fn an_anomaly_of_a_component_needs_a_statement_and_no_identity() {
    let soup = Case::new("SoupRecord");
    let of = |anomaly: Value| with(&soup.base, "known_anomalies", json!([anomaly]));
    soup.accepts(&of(json!({ "statement": "Rejects large inputs." })));
    soup.refuses(&of(json!({ "origin": "field" })), "/known_anomalies/0");
    let identified = json!({ "statement": "Rejects large inputs.", "identity": "A-1" });
    soup.refuses(&of(identified), "/known_anomalies/0");
}

#[test]
#[trace("FR-010-AC-7")]
fn a_component_anomaly_has_only_the_authored_origin_and_optional_source_reference() {
    let soup = Case::new("SoupRecord");
    fn contains_key(value: &Value, key: &str) -> bool {
        match value {
            Value::Object(object) => {
                object.contains_key(key) || object.values().any(|child| contains_key(child, key))
            }
            Value::Array(items) => items.iter().any(|child| contains_key(child, key)),
            _ => false,
        }
    }
    let mut shipped = models();
    let anomaly_schema = shipped.remove("Anomaly").expect("Anomaly schema");
    for key in ["default", "severity", "acceptability"] {
        assert!(
            !contains_key(&anomaly_schema, key),
            "Anomaly schema contains {key}"
        );
    }
    let anomaly = |extra: Value| {
        let mut value = json!({ "statement": "Rejects large inputs." });
        value
            .as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        with(&soup.base, "known_anomalies", json!([value]))
    };

    for origin in ["internal-test", "field", "complaint", "soup-advisory"] {
        soup.accepts(&anomaly(json!({ "origin": origin })));
    }
    soup.accepts(&anomaly(json!({}))); // absent means not stated
    soup.accepts(&anomaly(
        json!({ "source_ref": "ix://example-org/security-kb/CONN-001" }),
    ));
    soup.refuses(
        &anomaly(json!({ "origin": "unknown" })),
        "/known_anomalies/0/origin",
    );
    soup.refuses(
        &anomaly(json!({ "origin": null })),
        "/known_anomalies/0/origin",
    );
    soup.refuses(
        &anomaly(json!({ "statement": "" })),
        "/known_anomalies/0/statement",
    );
    soup.refuses(
        &anomaly(json!({ "statement": 7 })),
        "/known_anomalies/0/statement",
    );
    soup.refuses(
        &anomaly(json!({ "source_ref": 7 })),
        "/known_anomalies/0/source_ref",
    );
    soup.refuses(
        &with(
            &soup.base,
            "known_anomalies",
            json!(["Rejects large inputs."]),
        ),
        "/known_anomalies/0",
    );
    for key in ["severity", "acceptability", "default"] {
        soup.refuses(&anomaly(json!({ key: "x" })), "/known_anomalies/0");
    }
}

#[test]
#[trace("FR-072-AC-4")]
fn a_nonconforming_finding_needs_nonblank_missing_statements() {
    let finding = Case::new("AuditFinding");
    let nonconforming = with(&finding.base, "verdict", json!("minor"));
    finding.accepts(&with(
        &nonconforming,
        "missing",
        json!(["No read event was recorded."]),
    ));
    finding.refuses(&with(&nonconforming, "missing", json!([])), "/missing");
    finding.refuses(&with(&nonconforming, "missing", json!([""])), "/missing/0");
    finding.refuses(&with(&nonconforming, "missing", json!([7])), "/missing/0");
}

#[test]
#[trace("FR-054-AC-4")]
fn an_authorization_policy_schema_requires_cedar_and_relative_source_paths() {
    let schema = validator("AuthorizationPolicy");
    let valid = json!({
        "policy_language": "cedar",
        "policy_file": "policies/example.cedar",
        "schema_file": "schemas/example.cedarschema",
    });
    assert!(
        schema.is_valid(&valid),
        "valid authorization policy rejected"
    );
    for key in ["policy_language", "policy_file", "schema_file"] {
        let mut missing = valid.clone();
        missing.as_object_mut().unwrap().remove(key);
        assert!(!schema.is_valid(&missing), "missing {key} accepted");
    }
    for (key, value) in [
        ("policy_language", json!("other")),
        ("policy_file", json!([])),
        ("policy_file", json!("")),
        ("policy_file", json!("policies/example.txt")),
        ("schema_file", json!([])),
        ("schema_file", json!("")),
        ("schema_file", json!("schemas/example.json")),
    ] {
        let mut invalid = valid.clone();
        invalid[key] = value;
        assert!(
            !schema.is_valid(&invalid),
            "invalid {key} accepted: {invalid}"
        );
    }
    assert!(!schema.is_valid(&json!("not an authorization policy")));
}

#[test]
#[trace("FR-009-CON-1", "FR-022-AC-9")]
fn a_soup_record_is_closed_and_its_vex_statements_are_optional() {
    let soup = Case::new("SoupRecord");
    let statement = json!({
        "advisory": "CVE-2026-12345",
        "status": "fixed",
        "assessed_by": "Ada Example",
        "assessed_at": "2026-11-25",
    });
    soup.accepts_values("vex_statements", &[json!([]), json!([statement])]);
    soup.refuses_values("vex_statements", &[json!(statement), json!([{}])]);
    let extra = with(&statement, "signature", json!("x"));
    soup.refuses_values("vex_statements", &[json!([extra])]);
    soup.accepts_values("purl", &[json!("pkg:cargo/example@1.0.0")]);
    for key in ["digest", "signer", "acceptance", "vex", "purls"] {
        soup.refuses_key(key, json!("x"));
    }
}

#[test]
#[trace("FR-057-AC-3")]
fn an_audit_event_records_access_schema_requires_each_field_binding() {
    let schema = validator("AuditEventRecordsAccess");
    let valid = json!({
        "actor_field": "actor",
        "item_field": "item",
        "action_field": "action",
    });
    assert!(
        schema.is_valid(&valid),
        "valid records_access binding rejected"
    );
    for key in ["actor_field", "item_field", "action_field"] {
        let mut missing = valid.clone();
        missing.as_object_mut().unwrap().remove(key);
        assert!(!schema.is_valid(&missing), "missing {key} accepted");
    }
    assert!(!schema.is_valid(&json!("not a binding object")));
}

#[test]
#[trace("FR-060-AC-2")]
fn an_audit_event_records_sink_schema_requires_all_six_field_bindings() {
    let schema = validator("AuditEventRecordsSink");
    let valid = json!({
        "sink_field": "sink",
        "categories_field": "categories",
        "role_field": "role",
        "purpose_field": "purpose",
        "provider_field": "provider",
        "region_field": "region",
    });
    assert!(
        schema.is_valid(&valid),
        "valid records_sink binding rejected"
    );
    for key in [
        "sink_field",
        "categories_field",
        "role_field",
        "purpose_field",
        "provider_field",
        "region_field",
    ] {
        let mut missing = valid.clone();
        missing.as_object_mut().unwrap().remove(key);
        assert!(!schema.is_valid(&missing), "missing {key} accepted");
    }
    assert!(!schema.is_valid(&json!("not a binding object")));
}

#[test]
#[trace("FR-024-AC-5")]
fn a_trust_boundary_takes_a_level_and_no_crossing() {
    let boundary = Case::new("TrustBoundary");
    boundary.accepts_values("trust_level", &[json!("semi_trusted")]);
    boundary.refuses_key("crosses", json!(["ix://example-org/security-kb/CONN-001"]));
    boundary.refuses(&without_row(&boundary.base, "trust_level"), "/fields");
}

#[test]
#[trace("FR-039-AC-1", "FR-039-AC-3")]
fn evidence_references_and_retention_are_optional_and_never_empty() {
    let one = "ix://example-org/security-kb/evidence/EV-1";
    for model in ["Control", "ControlFrontmatter"] {
        let case = Case::new(model);
        case.accepts_values("verification_evidence_refs", &[json!([one])]);
        case.refuses_values(
            "verification_evidence_refs",
            &[json!([]), json!([one, one]), json!(["EV-1"]), json!(one)],
        );
    }
    for model in ["AuditEvent", "AuditEventFrontmatter"] {
        let case = Case::new(model);
        case.accepts_values("retention", &[json!("90 days"), json!(" 90 days ")]);
        case.refuses_values("retention", &[json!(""), json!(" \t\n"), json!(90)]);
    }
}
