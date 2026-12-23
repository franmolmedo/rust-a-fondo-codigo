use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use stock_service::server::router;
use stock_store::Store;
use tempfile::TempDir;
use tower::ServiceExt;

async fn app() -> (TempDir, Store, Router) {
    let directory = TempDir::new().unwrap();
    let store = Store::open(&directory.path().join("stock.db"))
        .await
        .unwrap();
    (directory, store.clone(), router(store))
}

async fn call(app: &Router, method: &str, uri: &str, body: impl Into<Body>) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .body(body.into())
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let value = serde_json::from_slice(&bytes)
        .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned()));
    (status, value)
}

#[tokio::test]
async fn imports_and_withdrawals_use_the_store() {
    let (_directory, store, app) = app().await;
    let first = call(&app, "PUT", "/imports/monday", "cable,7\n").await;
    assert_eq!(first, (StatusCode::OK, json!({ "applied": true })));
    let repeated = call(&app, "PUT", "/imports/monday", "cable,7\n").await;
    assert_eq!(repeated, (StatusCode::OK, json!({ "applied": false })));

    let path = "/items/cable/withdrawals";
    let withdrawn = call(&app, "POST", path, r#"{"amount":5}"#).await;
    assert_eq!(
        withdrawn,
        (StatusCode::OK, json!({ "name": "cable", "quantity": 2 }))
    );
    let (status, problem) = call(&app, "POST", path, r#"{"amount":5}"#).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(problem["code"], "insufficient_stock");
    store.close().await;
}

#[tokio::test]
async fn invalid_requests_are_distinguished() {
    let (_directory, store, app) = app().await;
    let path = "/items/cable/withdrawals";
    let oversized = "x".repeat(1_048_577);
    for (method, uri, body, expected) in [
        (
            "PUT",
            "/imports/a",
            "cable",
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (
            "POST",
            path,
            r#"{"amount":0}"#,
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        ("POST", path, "{", StatusCode::BAD_REQUEST),
        ("POST", path, r#"{"amount":1}"#, StatusCode::NOT_FOUND),
        (
            "PUT",
            "/imports/a",
            &oversized,
            StatusCode::PAYLOAD_TOO_LARGE,
        ),
        ("GET", "/unknown", "", StatusCode::NOT_FOUND),
    ] {
        let (status, _) = call(&app, method, uri, body.to_owned()).await;
        assert_eq!(status, expected, "{method} {uri}");
    }
    store.close().await;
}

#[tokio::test]
async fn internal_details_stay_out_of_the_response() {
    let (_directory, store, app) = app().await;
    store.close().await;
    let (status, problem) = call(&app, "GET", "/items", "").await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        problem,
        json!({ "code": "internal", "message": "the request could not be completed" })
    );
}

#[tokio::test]
async fn metrics_group_requests_by_route() {
    let (_directory, store, app) = app().await;
    for name in ["cable", "tuerca"] {
        let path = format!("/items/{name}/withdrawals");
        call(&app, "POST", &path, r#"{"amount":1}"#).await;
    }
    let (_, metrics) = call(&app, "GET", "/metrics", "").await;
    let expected =
        r#"http_requests_total{method="POST",route="/items/{name}/withdrawals",status="404"} 2"#;
    let metrics = metrics.as_str().unwrap();
    assert!(metrics.contains(expected), "{metrics}");
    assert!(!metrics.contains("tuerca"));
    store.close().await;
}
