//! What the module ships, read as data: the manifest, the schemas and the
//! keywords of a schema that hold another schema.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use saphyr::{LoadableYamlNode, Yaml};
use serde_json::{Map, Value};

use super::monitoring::{BASE, read_json};
use super::root;

/// The keywords whose value maps a name to a schema.
const NAMED: [&str; 4] = [
    "$defs",
    "dependentSchemas",
    "patternProperties",
    "properties",
];
/// The keywords whose value is a schema.
const SINGLE: [&str; 10] = [
    "additionalProperties",
    "contains",
    "else",
    "if",
    "items",
    "not",
    "propertyNames",
    "then",
    "unevaluatedItems",
    "unevaluatedProperties",
];
/// The keywords whose value is a list of schemas.
const LISTED: [&str; 4] = ["allOf", "anyOf", "oneOf", "prefixItems"];
/// The keywords that hold no schema.
const PLAIN: [&str; 26] = [
    "$id",
    "$ref",
    "$schema",
    "const",
    "default",
    "dependentRequired",
    "deprecated",
    "description",
    "enum",
    "examples",
    "format",
    "maxContains",
    "maxItems",
    "maxLength",
    "maxProperties",
    "maximum",
    "minContains",
    "minItems",
    "minLength",
    "minProperties",
    "minimum",
    "pattern",
    "required",
    "title",
    "type",
    "uniqueItems",
];

/// The JSON value of a YAML node.
fn json(node: &Yaml) -> Value {
    if let Some(items) = node.as_vec() {
        Value::Array(items.iter().map(json).collect())
    } else if let Some(entries) = node.as_mapping() {
        let entries = entries.iter().map(|(key, value)| {
            let key = key.as_str().expect("a YAML key is a string");
            (key.to_owned(), json(value))
        });
        Value::Object(entries.collect::<Map<_, _>>())
    } else if let Some(text) = node.as_str() {
        text.into()
    } else if let Some(flag) = node.as_bool() {
        flag.into()
    } else if let Some(number) = node.as_integer() {
        number.into()
    } else if let Some(number) = node.as_floating_point() {
        number.into()
    } else {
        assert!(node.is_null(), "a YAML node of an unread kind: {node:?}");
        Value::Null
    }
}

pub fn parse_yaml(text: &str) -> Value {
    let documents = Yaml::load_from_str(text).expect("parse YAML");
    assert_eq!(documents.len(), 1, "one YAML document");
    json(&documents[0])
}

pub fn read_yaml(path: &Path) -> Value {
    parse_yaml(&fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display())))
}

pub fn manifest() -> Value {
    read_yaml(&root().join("spec_objects_security/manifest.yaml"))
}

pub fn object_types(manifest: &Value) -> &Vec<Value> {
    manifest["object_types"].as_array().expect("object_types")
}

pub fn object_type<'a>(manifest: &'a Value, name: &str) -> &'a Value {
    object_types(manifest)
        .iter()
        .find(|entry| entry["name"] == name)
        .unwrap_or_else(|| panic!("no object type {name}"))
}

/// The declared locators of an object type, by the key they fill.
pub fn locators(entry: &Value) -> &Map<String, Value> {
    entry["body_extraction"]["yield_pattern"]["match"]
        .as_object()
        .unwrap_or_else(|| panic!("{} declares no locator", entry["name"]))
}

/// The shipped schemas, by model name.
pub fn models() -> BTreeMap<String, Value> {
    let dir = root().join("spec_objects_security/schemas");
    let models: BTreeMap<_, _> = fs::read_dir(&dir)
        .expect("schemas/")
        .map(|entry| entry.expect("entry").path())
        .map(|path| {
            assert_eq!(path.extension().expect("extension"), "json", "{path:?}");
            let name = path.file_stem().expect("stem").to_string_lossy();
            (name.into_owned(), read_json(&path))
        })
        .collect();
    assert!(!models.is_empty(), "the module ships no schema");
    models
}

pub fn strings(value: &Value) -> Vec<&str> {
    value
        .as_array()
        .unwrap_or_else(|| panic!("not a list: {value}"))
        .iter()
        .map(|item| {
            item.as_str()
                .unwrap_or_else(|| panic!("not a string: {item}"))
        })
        .collect()
}

/// Calls `visit` with the pointer and the object of every schema inside
/// `schema`, itself included. A property that is named like a keyword is not a
/// keyword. An unknown keyword stops the test, so that no schema is overlooked.
pub fn each_schema(schema: &Value, visit: &mut dyn FnMut(&str, &Map<String, Value>)) {
    walk(schema, "", visit);
}

fn walk(schema: &Value, at: &str, visit: &mut dyn FnMut(&str, &Map<String, Value>)) {
    if schema.is_boolean() {
        return;
    }
    let object = schema
        .as_object()
        .unwrap_or_else(|| panic!("{at}: not a schema: {schema}"));
    visit(at, object);
    for (keyword, value) in object {
        let at = format!("{at}/{keyword}");
        if NAMED.contains(&keyword.as_str()) {
            for (name, inner) in value.as_object().expect("a map of schemas") {
                walk(inner, &format!("{at}/{name}"), visit);
            }
        } else if SINGLE.contains(&keyword.as_str()) {
            walk(value, &at, visit);
        } else if LISTED.contains(&keyword.as_str()) {
            for (index, inner) in value.as_array().expect("schemas").iter().enumerate() {
                walk(inner, &format!("{at}/{index}"), visit);
            }
        } else {
            assert!(
                PLAIN.contains(&keyword.as_str()) || keyword.starts_with("x-quire-"),
                "{at}: tell tests/support/shipped.rs what this keyword holds"
            );
        }
    }
}

/// `name` and every model of this module that it references, directly or not.
pub fn closure(models: &BTreeMap<String, Value>, name: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut open = vec![name.to_owned()];
    while let Some(name) = open.pop() {
        let model = models
            .get(&name)
            .unwrap_or_else(|| panic!("no model {name}"));
        if !found.insert(name) {
            continue;
        }
        each_schema(model, &mut |_, schema| {
            if let Some(target) = schema.get("$ref").and_then(Value::as_str)
                && let Some(file) = target.strip_prefix(BASE)
            {
                open.push(file.trim_end_matches(".json").to_owned());
            }
        });
    }
    found
}

/// The places in `name` and in the models it references that carry `keyword`.
pub fn uses(models: &BTreeMap<String, Value>, name: &str, keyword: &str) -> Vec<String> {
    let mut found = Vec::new();
    for name in closure(models, name) {
        each_schema(&models[&name], &mut |at, schema| {
            if schema.contains_key(keyword) {
                found.push(format!("{name}.json#{at}"));
            }
        });
    }
    found
}
