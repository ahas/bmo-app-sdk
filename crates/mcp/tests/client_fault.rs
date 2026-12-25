use std::fmt;

use bmo_app_client::{CallError, ServiceCode};
use bmo_app_mcp::ToolFailure;
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Debug, Serialize, Deserialize)]
struct Code(String);

impl fmt::Display for Code {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(&self.0)
    }
}

impl ServiceCode for Code {
    const SERVICE: &'static str = "the sample service";
}

fn content(status: u16, body: &str) -> serde_json::Value {
    ToolFailure::Client(CallError::<Code>::not_answered(status, body.to_owned())).content()
}

#[test]
fn a_call_error_is_told_with_what_the_service_answered() {
    assert_eq!(
        content(409, r#"{"code":"taken","error":"the name is taken"}"#),
        json!({ "status": 409, "code": "taken", "error": "the name is taken" })
    );
    assert_eq!(
        content(502, "no"),
        json!({ "status": 502, "error": "the sample service answered 502 unreadably: no" })
    );
}
