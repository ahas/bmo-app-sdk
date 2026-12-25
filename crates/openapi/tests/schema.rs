use bmo_app_openapi::generated;
use schemars::JsonSchema;
use schemars::generate::Contract;

#[derive(JsonSchema)]
struct Used {
    _name: String,
}

#[derive(JsonSchema)]
struct Holding {
    _one: Used,
}

#[test]
fn a_ref_root_is_wrapped_and_carries_only_the_definitions_it_uses() {
    let wrapped = generated(Contract::Deserialize, |generator| {
        generator.subschema_for::<Holding>()
    });

    assert_eq!(wrapped["type"], "object");
    assert_eq!(wrapped["allOf"][0]["$ref"], "#/$defs/Holding");
    let definitions: Vec<&String> = wrapped["$defs"]
        .as_object()
        .expect("definitions")
        .keys()
        .collect();
    assert_eq!(definitions, ["Holding", "Used"]);
}
