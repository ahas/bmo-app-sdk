//! The parts of a service's own API document.

use schemars::generate::SchemaGenerator;
use schemars::{JsonSchema, Schema};
use serde_json::{Value, json};

/// A JSON body of type `T`.
pub fn content<T: JsonSchema>(generator: &mut SchemaGenerator) -> Option<Value> {
    Some(json!({ "application/json": { "schema": generator.subschema_for::<T>() } }))
}

/// A path parameter holding text.
pub fn path_parameter(generator: &mut SchemaGenerator, name: &str, description: &str) -> Value {
    path_parameter_of::<String>(generator, name, description)
}

/// A path parameter of type `T`.
pub fn path_parameter_of<T: JsonSchema>(
    generator: &mut SchemaGenerator,
    name: &str,
    description: &str,
) -> Value {
    json!({
        "name": name,
        "in": "path",
        "required": true,
        "description": description,
        "schema": generator.subschema_for::<T>(),
    })
}

/// One query parameter for each property of `schema`, required as `required` says.
fn parameters(schema: &Value, required: impl Fn(&str) -> bool) -> Vec<Value> {
    let Some(properties) = schema["properties"].as_object() else {
        return Vec::new();
    };
    properties
        .iter()
        .map(|(name, property)| {
            let mut parameter = json!({
                "name": name,
                "in": "query",
                "required": required(name),
                "schema": property,
            });
            if let Some(description) = property.get("description") {
                parameter["description"] = description.clone();
            }
            parameter
        })
        .collect()
}

/// The query parameters of `Q`, required where the type requires them.
pub fn query<Q: JsonSchema>(generator: &mut SchemaGenerator) -> Vec<Value> {
    let schema = Q::json_schema(generator).to_value();
    let required: Vec<&str> = schema["required"]
        .as_array()
        .map(|names| names.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    parameters(&schema, |name| required.contains(&name))
}

/// The query parameters of `Q`, every one optional.
pub fn optional_query<Q: JsonSchema>(generator: &mut SchemaGenerator) -> Vec<Value> {
    parameters(&Q::json_schema(generator).to_value(), |_| false)
}

/// Two parameter lists as one.
pub fn with(mut first: Vec<Value>, rest: Vec<Value>) -> Vec<Value> {
    first.extend(rest);
    first
}

/// The error answer of `codes`, each said by its meaning in the service's `table` of code, status and meaning.
pub fn error_answer<Status>(
    error: &Schema,
    codes: &[&str],
    table: &[(&str, Status, &str)],
) -> Value {
    let description = codes
        .iter()
        .map(|code| {
            let meaning = table
                .iter()
                .find(|(name, ..)| name == code)
                .map(|(.., meaning)| *meaning)
                .unwrap_or("");
            format!("`{code}`: {meaning}")
        })
        .collect::<Vec<_>>()
        .join("\n");
    json!({ "description": description, "content": { "application/json": { "schema": error } } })
}
