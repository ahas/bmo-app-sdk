use std::fmt;

use bmo_app_mcp::{About, ClientFault, McpTool, Server, ToolFailure};
use schemars::generate::{Contract, SchemaGenerator};
use schemars::{JsonSchema, Schema};
use serde_json::{Value, json};

#[derive(JsonSchema)]
struct Part {
    _name: String,
}

#[derive(JsonSchema)]
struct Asked {
    _part: Part,
}

#[derive(JsonSchema)]
struct Other {
    _name: String,
}

#[derive(JsonSchema)]
struct Answered {
    _other: Other,
}

struct Sample;

impl McpTool for Sample {
    type Client = ();

    fn name(&self) -> &'static str {
        "sample"
    }

    fn description(&self) -> &'static str {
        "A sample."
    }

    fn input(&self, generator: &mut SchemaGenerator) -> Schema {
        Asked::json_schema(generator)
    }

    fn output(&self, generator: &mut SchemaGenerator) -> Schema {
        generator.subschema_for::<Answered>()
    }

    async fn call(&self, (): &(), arguments: Value) -> Result<Value, Value> {
        Ok(arguments)
    }
}

// Fails unless the schema's `$defs` are exactly the ones its body refers to, directly or through each other.
fn assert_only_used_definitions(schema: &Value) {
    let empty = serde_json::Map::new();
    let definitions = schema["$defs"].as_object().unwrap_or(&empty);
    let mut body = schema.clone();
    body.as_object_mut().expect("an object").remove("$defs");
    let mut reached: Vec<String> = Vec::new();
    let mut pending = vec![body];
    while let Some(value) = pending.pop() {
        match value {
            Value::Object(object) => {
                if let Some(Value::String(reference)) = object.get("$ref") {
                    let name = reference
                        .strip_prefix("#/$defs/")
                        .expect("a definition of the schema");
                    if !reached.iter().any(|known| known == name) {
                        reached.push(name.to_owned());
                        pending.push(definitions.get(name).expect("defined").clone());
                    }
                }
                pending.extend(object.into_iter().map(|(_, value)| value));
            }
            Value::Array(values) => pending.extend(values),
            _ => {}
        }
    }
    reached.sort();
    assert_eq!(
        definitions.keys().collect::<Vec<_>>(),
        reached.iter().collect::<Vec<_>>()
    );
}

#[test]
fn every_listed_schema_carries_exactly_the_definitions_it_uses() {
    let about = About {
        name: "bmo-sample",
        version: "0",
        instructions: "Start here.",
        input: || Contract::Deserialize,
        output: || Contract::Serialize,
        missing: |name| format!("There is no tool {name}."),
    };

    let listed = Server::new(about, (), vec![Sample]).listed();

    let input = Value::Object(listed[0].input_schema.as_ref().clone());
    let output = listed[0].output_schema.as_ref().expect("an output schema");
    let output = Value::Object(output.as_ref().clone());
    assert_only_used_definitions(&input);
    assert_only_used_definitions(&output);
    assert_eq!(input["$defs"].as_object().expect("definitions").len(), 1);
    assert_eq!(output["$defs"].as_object().expect("definitions").len(), 2);
}

struct Fault(Option<u16>, bool);

impl fmt::Display for Fault {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("said")
    }
}

impl ClientFault for Fault {
    fn answered(&self) -> Option<(u16, Option<(Value, &str)>)> {
        let status = self.0?;
        Some((status, self.1.then(|| (json!("no-such"), "Nothing there."))))
    }
}

#[test]
fn a_failure_tells_what_the_service_answered() {
    let told = |failure: ToolFailure<Fault>| failure.content();

    assert_eq!(
        told(ToolFailure::Client(Fault(Some(404), true))),
        json!({ "status": 404, "code": "no-such", "error": "Nothing there." })
    );
    assert_eq!(
        told(ToolFailure::Client(Fault(Some(502), false))),
        json!({ "status": 502, "error": "said" })
    );
    assert_eq!(
        told(ToolFailure::Client(Fault(None, false))),
        json!({ "error": "said" })
    );
    assert_eq!(
        told(ToolFailure::Arguments("shape".to_owned())),
        json!({ "code": "bad-request", "error": "shape" })
    );
}
