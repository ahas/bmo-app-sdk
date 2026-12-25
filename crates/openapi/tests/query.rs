//! Query parameters read off a query object's schema, null dropped.

use bmo_app_openapi::narrowed_query;
use schemars::json_schema;

#[test]
fn a_nullable_type_and_a_nullable_reference_are_written_without_null() {
    let parameters = narrowed_query(json_schema!({
        "type": "object",
        "required": ["kind"],
        "properties": {
            "kind": { "anyOf": [{ "$ref": "#/components/schemas/Kind" }, { "type": "null" }] },
            "name": { "type": ["string", "null"], "description": "Its name" },
        },
    }));

    let written: serde_json::Value = parameters.into();
    assert_eq!(
        written,
        serde_json::json!([
            {
                "name": "kind",
                "in": "query",
                "required": true,
                "schema": { "$ref": "#/components/schemas/Kind" },
            },
            {
                "name": "name",
                "in": "query",
                "required": false,
                "description": "Its name",
                "schema": { "type": "string" },
            },
        ])
    );
}
