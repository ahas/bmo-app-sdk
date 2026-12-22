//! The health checks against a service that answers, and against no service at all.

use axum::Json;
use axum::Router;
use axum::routing::get;
use bmo_app_service::{health_check, site_check};

use crate::support;

/// A service answering 200 at `/api/health` and at the root: its health address.
async fn standing() -> String {
    let app = Router::new()
        .route(
            "/api/health",
            get(|| async { Json(serde_json::json!({ "ok": true })) }),
        )
        .route("/", get(|| async { "the root page" }));
    format!("{}/api/health", support::stand(app).await)
}

#[tokio::test]
async fn the_check_passes_where_the_health_route_answers() {
    let url = standing().await;
    health_check(&url).await.expect("the health answers");
}

#[tokio::test]
async fn the_site_check_passes_where_health_and_the_root_answer() {
    let url = standing().await;
    site_check(&url)
        .await
        .expect("the site answers at both addresses");
}

#[tokio::test]
async fn a_check_fails_where_nothing_listens() {
    // The discard port, outside the range handed to a listener that asks for port 0.
    let error = health_check("http://127.0.0.1:9/api/health")
        .await
        .expect_err("nothing answers on the discard port");
    assert!(!error.to_string().is_empty(), "the failure names its cause");
}

#[tokio::test]
async fn the_site_check_fails_where_the_root_page_fails() {
    let app = Router::new()
        .route("/api/health", get(|| async { "up" }))
        .route(
            "/",
            get(|| async { axum::http::StatusCode::INTERNAL_SERVER_ERROR }),
        );
    let url = format!("{}/api/health", support::stand(app).await);
    health_check(&url).await.expect("the health answers");
    assert!(site_check(&url).await.is_err());
}
