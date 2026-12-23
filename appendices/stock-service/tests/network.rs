use std::net::Ipv4Addr;
use std::num::NonZeroU64;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{post, put};
use axum::{Json, Router};
use reqwest::Url;
use stock_service::api::{ImportResult, Item};
use stock_service::client::{ClientError, StockClient};
use stock_service::server::serve;
use stock_store::Store;
use tempfile::TempDir;
use tokio::net::TcpListener;
use tokio::sync::oneshot;

async fn local_listener() -> (TcpListener, StockClient) {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    (
        listener,
        StockClient::new(Url::parse(&url).unwrap()).unwrap(),
    )
}

#[tokio::test]
async fn client_and_server_agree_until_shutdown() {
    let directory = TempDir::new().unwrap();
    let store = Store::open(&directory.path().join("stock.db"))
        .await
        .unwrap();
    let (listener, client) = local_listener().await;
    let (stop, stopped) = oneshot::channel::<()>();
    let server = tokio::spawn(serve(listener, store.clone(), async {
        let _ = stopped.await;
    }));

    let name = "tornillo 3/4 ñ";
    let result = client.import("lunes 1", &format!("{name},7\n")).await;
    assert_eq!(result.unwrap(), ImportResult { applied: true });
    let left = client.withdraw(name, NonZeroU64::MIN).await.unwrap();
    assert_eq!(
        left,
        Item {
            name: name.into(),
            quantity: 6
        }
    );
    assert_eq!(client.items().await.unwrap(), [left]);
    let error = client.withdraw("cable", NonZeroU64::MIN).await.unwrap_err();
    assert!(matches!(
        error,
        ClientError::Rejected { status: StatusCode::NOT_FOUND, problem } if problem.code == "unknown_item"
    ));

    stop.send(()).unwrap();
    server.await.unwrap().unwrap();
    assert!(client.items().await.is_err());
    store.close().await;
}

async fn unavailable_once(State(calls): State<Arc<AtomicU32>>) -> Response {
    if calls.fetch_add(1, Ordering::Relaxed) == 0 {
        StatusCode::SERVICE_UNAVAILABLE.into_response()
    } else {
        Json(ImportResult { applied: false }).into_response()
    }
}

#[tokio::test]
async fn only_imports_are_retried() {
    let calls = Arc::new(AtomicU32::new(0));
    let app = Router::new()
        .route("/imports/{key}", put(unavailable_once))
        .route("/items/{name}/withdrawals", post(unavailable_once))
        .with_state(calls.clone());
    let (listener, client) = local_listener().await;
    let server = tokio::spawn(axum::serve(listener, app).into_future());

    client.import("monday", "cable,1\n").await.unwrap();
    assert_eq!(calls.swap(0, Ordering::Relaxed), 2);
    let error = client.withdraw("cable", NonZeroU64::MIN).await.unwrap_err();
    assert!(matches!(error, ClientError::UnexpectedStatus(_)));
    assert_eq!(calls.load(Ordering::Relaxed), 1);
    server.abort();
}
