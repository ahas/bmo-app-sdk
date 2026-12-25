use axum::http::{HeaderMap, HeaderValue, header};
use bmo_app_service::{Credential, credential};

fn called(authorization: Option<&'static str>, service: &str, console: &str) -> Option<Credential> {
    let mut headers = HeaderMap::new();
    if let Some(value) = authorization {
        headers.insert(header::AUTHORIZATION, HeaderValue::from_static(value));
    }
    credential(&headers, service, console)
}

#[test]
fn a_call_with_no_bearer_or_an_empty_one_has_no_credential() {
    for authorization in [None, Some("Bearer "), Some("Bearer    "), Some("Basic s")] {
        assert_eq!(called(authorization, "s", "c"), None, "{authorization:?}");
        assert_eq!(called(authorization, "", ""), None, "{authorization:?}");
    }
}

#[test]
fn the_service_token_is_tried_first_and_an_empty_token_matches_nothing() {
    assert_eq!(
        called(Some("Bearer s"), "s", "c"),
        Some(Credential::Service)
    );
    assert_eq!(
        called(Some("Bearer c"), "s", "c"),
        Some(Credential::Console)
    );
    assert_eq!(
        called(Some("Bearer t"), "t", "t"),
        Some(Credential::Service)
    );
    assert_eq!(
        called(Some("Bearer k"), "", ""),
        Some(Credential::Key("k".to_owned()))
    );
}
