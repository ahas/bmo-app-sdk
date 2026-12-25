//! The parts of a harness plugin's document.

use std::fmt::Display;

use schemars::generate::SchemaGenerator;
use schemars::{JsonSchema, Schema};
use serde_json::{Value, json};

use crate::path_parameter_of;

/// An answer in the error shape with one of these codes, all answered with one status.
pub fn answered<Code: Copy + Display, Meaning: Display>(
    error: &Schema,
    codes: &[Code],
    meaning: impl Fn(Code) -> Meaning,
) -> Value {
    let said = |code: Code| format!("`{code}`: {}", meaning(code));
    let description = match codes {
        [code] => said(*code),
        _ => codes
            .iter()
            .map(|&code| format!("- {}", said(code)))
            .collect::<Vec<_>>()
            .join("\n"),
    };
    json!({
        "description": description,
        "content": { "application/json": { "schema": error } },
    })
}

/// What one route takes and how it may fail.
pub struct Inputs<Code> {
    /// The path and query parameters, as OpenAPI parameter objects.
    pub parameters: Vec<Value>,
    pub body: Option<Schema>,
    pub can_fail: bool,
    pub refuses: Vec<Code>,
}

impl<Code> Default for Inputs<Code> {
    fn default() -> Self {
        Self {
            parameters: Vec::new(),
            body: None,
            can_fail: true,
            refuses: Vec::new(),
        }
    }
}

/// Declaring the inputs of a service's own route type.
pub trait Declares<Code: Clone>: Sized {
    fn inputs(&mut self) -> &mut Inputs<Code>;

    /// A path parameter of type `T`, written `{name}` in the path.
    fn at<T: JsonSchema>(
        mut self,
        generator: &mut SchemaGenerator,
        name: &str,
        description: &str,
    ) -> Self {
        let parameter = path_parameter_of::<T>(generator, name, description);
        self.inputs().parameters.push(parameter);
        self
    }

    /// The query parameters, one for each field of the query's type.
    fn query<Q: JsonSchema>(mut self, generator: &mut SchemaGenerator) -> Self {
        let schema = generator.root_schema_for::<Q>();
        let required: Vec<&str> = schema
            .get("required")
            .and_then(Value::as_array)
            .map(|names| names.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        let properties = schema
            .get("properties")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();

        for (name, mut property) in properties {
            let description = property
                .as_object_mut()
                .and_then(|fields| fields.remove("description"));
            // A query parameter is sent or left out, never sent as null.
            if let Some(Value::Array(types)) = property.get_mut("type") {
                types.retain(|one| one != "null");
                if let [only] = types.as_slice() {
                    property["type"] = only.clone();
                }
            }
            let mut parameter = json!({
                "name": name,
                "in": "query",
                "required": required.contains(&name.as_str()),
                "schema": property,
            });
            if let Some(description) = description {
                parameter["description"] = description;
            }
            self.inputs().parameters.push(parameter);
        }
        self
    }

    fn body<B: JsonSchema>(mut self, generator: &mut SchemaGenerator) -> Self {
        self.inputs().body = Some(generator.subschema_for::<B>());
        self
    }

    fn never_fails(mut self) -> Self {
        self.inputs().can_fail = false;
        self
    }

    fn refuses(mut self, codes: &[Code]) -> Self {
        self.inputs().refuses.extend_from_slice(codes);
        self
    }
}
