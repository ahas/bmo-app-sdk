//! The pure readings of a record's lines that every reader makes alike.

use crate::json::Json;

fn text_field<'a>(value: &'a Json, name: &str) -> Option<&'a str> {
    value.get(name).and_then(Json::as_str)
}

/// A tool's answer as the text it reads as.
pub fn flatten(content: Option<&Json>) -> String {
    match content {
        None | Some(Json::Null) => String::new(),
        Some(Json::String(text)) => text.clone(),
        Some(Json::Array(parts)) => parts
            .iter()
            .map(|part| flatten(Some(part)))
            .collect::<Vec<_>>()
            .join("\n"),
        Some(block @ Json::Object(_)) => block
            .get("text")
            .and_then(Json::as_str)
            .map_or_else(|| block.stringify(), str::to_owned),
        Some(other) => other.stringify(),
    }
}

/// How a call ended, off its answer's block and the structured result beside it: `failed`, `succeeded`,
/// `running`, or `unverified` where neither says.
pub fn result_state(block: &Json, result: Option<&Json>) -> &'static str {
    match block.get("is_error").and_then(Json::as_bool) {
        Some(true) => return "failed",
        Some(false) => return "succeeded",
        None => {}
    }

    let Some(structured) = result.filter(|result| result.is_object()) else {
        return "unverified";
    };
    let status = text_field(structured, "status")
        .unwrap_or_default()
        .to_lowercase();
    let flag = |name: &str| structured.get(name).and_then(Json::as_bool);

    if flag("is_error") == Some(true)
        || flag("isError") == Some(true)
        || flag("success") == Some(false)
        || structured.get("error").is_some()
        || ["failed", "error", "errored", "cancelled"].contains(&status.as_str())
    {
        return "failed";
    }

    let kind = text_field(structured, "type")
        .unwrap_or_default()
        .to_lowercase();
    let applied = structured
        .get("structuredPatch")
        .and_then(Json::as_array)
        .is_some()
        || (text_field(structured, "filePath").is_some()
            && ["create", "update", "delete", "write"].contains(&kind.as_str()));

    if flag("success") == Some(true)
        || applied
        || ["completed", "succeeded", "success"].contains(&status.as_str())
    {
        return "succeeded";
    }

    if status == "running" || status == "async_launched" {
        "running"
    } else {
        "unverified"
    }
}

/// What one line of a thread's rollout is, where it is one of the round's own response items.
pub fn rollout_item(record: &Json) -> Option<&Json> {
    (text_field(record, "type") == Some("response_item"))
        .then(|| record.get("payload"))
        .flatten()
        .filter(|item| item.is_object())
}

/// What a tool call of the rollout was handed.
pub fn rollout_input(item: &Json) -> Json {
    match (text_field(item, "arguments"), text_field(item, "input")) {
        (Some(arguments), _) => {
            Json::parse(arguments).unwrap_or_else(|| Json::String(arguments.to_owned()))
        }
        (None, Some(input)) => Json::String(input.to_owned()),
        (None, None) => Json::Object(vec![]),
    }
}
