//! Which addresses a client reads the machine's certificates for. This target holds one test alone,
//! because it points the whole process at a certificate file that holds none.

use axum::routing::get;
use bmo_app_transport::client;

#[tokio::test]
async fn only_an_address_that_may_be_encrypted_reads_the_certificates() {
    let empty = std::env::temp_dir().join(format!("no-certificates-{}", std::process::id()));
    std::fs::write(&empty, "").unwrap();
    // SAFETY: this target's one test, so nothing else in this process reads the settings as they move.
    unsafe {
        std::env::set_var("SSL_CERT_FILE", &empty);
        std::env::remove_var("SSL_CERT_DIR");
        std::env::set_var("BMO_TRANSPORT", "tcp");
    }
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/road", listener.local_addr().unwrap());
    let road = axum::Router::new().route("/road", get(|| async { "answered" }));
    let serving = tokio::spawn(async move { axum::serve(listener, road).await });

    let said = client(&url)
        .expect("a plain address needs no certificate")
        .get(&url)
        .send()
        .await
        .expect("the unit answered")
        .text()
        .await
        .expect("the answer was read");

    assert_eq!(said, "answered");
    for plain in [
        "http://localhost:1/",
        "http://[::1]:1/",
        "http://192.168.0.9/",
    ] {
        assert!(client(plain).is_ok(), "{plain}");
    }
    for checked in [
        "https://127.0.0.1:1/",
        "http://example.com/",
        "http://8.8.8.8/",
    ] {
        assert!(client(checked).is_err(), "{checked}");
    }
    serving.abort();
    std::fs::remove_file(&empty).unwrap();
}
