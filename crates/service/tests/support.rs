//! The stand-in server the tests call.

use axum::Router;

/// Serves the router on a loopback port of its own for as long as the test runs, and answers its address.
pub async fn stand(app: Router) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await });
    address
}
