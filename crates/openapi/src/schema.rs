//! The schemas a tool lists and a document carries.

use schemars::Schema;
use schemars::generate::{Contract, SchemaGenerator, SchemaSettings};
use serde_json::{Map, Value};

/// A generator of JSON Schema 2020-12 under `contract`, its definitions kept at `definitions_path`.
pub fn generator(definitions_path: &'static str, contract: Contract) -> SchemaGenerator {
    SchemaSettings::draft2020_12()
        .with(|settings| {
            settings.contract = contract;
            settings.definitions_path = definitions_path.into();
            settings.meta_schema = None;
        })
        .into_generator()
}

/// The schema `make` writes with a generator of its own, standing alone.
pub fn generated(
    contract: Contract,
    make: impl FnOnce(&mut SchemaGenerator) -> Schema,
) -> Map<String, Value> {
    let mut generator = generator("/$defs", contract);
    let schema = make(&mut generator);
    let definitions = generator.take_definitions(true);
    standing_alone(schema, &definitions)
}

/// A schema made to stand on its own: an object at its root, with `definitions` beside it.
pub fn standing_alone(schema: Schema, definitions: &Map<String, Value>) -> Map<String, Value> {
    let mut object = match schema.to_value() {
        Value::Object(object) if object.contains_key("$ref") => {
            let mut wrapped = Map::new();
            wrapped.insert("allOf".into(), Value::Array(vec![Value::Object(object)]));
            wrapped.insert("type".into(), "object".into());
            wrapped
        }
        Value::Object(object) => object,
        _ => Map::from_iter([("type".to_owned(), Value::from("object"))]),
    };
    if !definitions.is_empty() {
        object.insert("$defs".into(), Value::Object(definitions.clone()));
    }
    object
}
