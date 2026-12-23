# Stock service examples

## AP-K-B002

```rust
use std::num::NonZeroU64;

use axum::body::Body;
use axum::extract::Path;
use axum::http::{Request, StatusCode};
use axum::routing::post;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use tower::ServiceExt;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Withdrawal {
    amount: NonZeroU64,
}

#[derive(Serialize)]
struct Item {
    name: String,
    quantity: u64,
}

async fn withdraw(
    Path(name): Path<String>,
    Json(withdrawal): Json<Withdrawal>,
) -> Result<Json<Item>, StatusCode> {
    let quantity = 7_u64
        .checked_sub(withdrawal.amount.get())
        .ok_or(StatusCode::CONFLICT)?;
    Ok(Json(Item { name, quantity }))
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let app = Router::new().route("/items/{name}/withdrawals", post(withdraw));
    for (body, expected) in [
        (r#"{"amount":4}"#, StatusCode::OK),
        (r#"{"amount":8}"#, StatusCode::CONFLICT),
        (r#"{"amount":0}"#, StatusCode::UNPROCESSABLE_ENTITY),
        ("{", StatusCode::BAD_REQUEST),
    ] {
        let request = Request::post("/items/cable/withdrawals")
            .header("content-type", "application/json")
            .body(Body::from(body))
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), expected);
    }
}
```

## AP-K-B007

```rust
fn record_import(items: usize, applied: bool) {
    tracing::info!(items, applied, "inventory import");
}

record_import(2, true);
```
