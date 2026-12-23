use std::future::Future;
use std::io;
use std::time::{Duration, Instant};

use axum::body::Bytes;
use axum::extract::rejection::JsonRejection;
use axum::extract::{DefaultBodyLimit, MatchedPath, Path, Request, State};
use axum::http::{StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use rust_appendix_lab::data::{Limits, summarize};
use stock_store::{Imported, Store, StoreError};
use tokio::net::TcpListener;
use tower_http::timeout::TimeoutLayer;
use tower_http::trace::TraceLayer;

use crate::api::{ImportResult, Item, Items, Problem, Withdrawal};
use crate::metrics::Metrics;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Debug, Clone)]
struct AppState {
    store: Store,
    metrics: Metrics,
}

pub fn router(store: Store) -> Router {
    let state = AppState {
        store,
        metrics: Metrics::new(),
    };
    let body_limit = usize::try_from(Limits::default().total_bytes).unwrap_or(usize::MAX);
    let operations = Router::new()
        .route("/items", get(list_items))
        .route("/items/{name}/withdrawals", post(withdraw))
        .route("/imports/{key}", put(import));
    limited_and_measured(operations, &state)
        .route("/health", get(|| async { StatusCode::NO_CONTENT }))
        .route("/metrics", get(render_metrics))
        .with_state(state)
        .layer(DefaultBodyLimit::max(body_limit))
        .layer(TraceLayer::new_for_http())
}

fn limited_and_measured(routes: Router<AppState>, state: &AppState) -> Router<AppState> {
    routes
        .route_layer(TimeoutLayer::with_status_code(
            StatusCode::SERVICE_UNAVAILABLE,
            REQUEST_TIMEOUT,
        ))
        .route_layer(middleware::from_fn_with_state(state.clone(), measure))
}

pub async fn serve(
    listener: TcpListener,
    store: Store,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> io::Result<()> {
    if !listener.local_addr()?.ip().is_loopback() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "only loopback listeners are allowed",
        ));
    }
    axum::serve(listener, router(store))
        .with_graceful_shutdown(shutdown)
        .await
}

async fn list_items(State(state): State<AppState>) -> Result<Json<Items>, ApiError> {
    let items = state
        .store
        .items()
        .await?
        .into_iter()
        .map(|item| Item {
            name: item.name,
            quantity: item.quantity,
        })
        .collect();
    Ok(Json(Items { items }))
}

async fn withdraw(
    State(state): State<AppState>,
    Path(name): Path<String>,
    body: Result<Json<Withdrawal>, JsonRejection>,
) -> Result<Json<Item>, ApiError> {
    let Json(withdrawal) = body?;
    let quantity = state.store.withdraw(&name, withdrawal.amount).await?;
    Ok(Json(Item { name, quantity }))
}

async fn import(
    State(state): State<AppState>,
    Path(key): Path<String>,
    body: Bytes,
) -> Result<Json<ImportResult>, ApiError> {
    let totals = summarize(body.as_ref(), Limits::default())
        .map_err(|error| ApiError::invalid("invalid_inventory", error.to_string()))?;
    let result = state.store.import(&key, &totals).await?;
    tracing::info!(items = totals.len(), ?result, "inventory import");
    Ok(Json(ImportResult {
        applied: result == Imported::Applied,
    }))
}

async fn render_metrics(State(state): State<AppState>) -> Result<Response, ApiError> {
    let body = state.metrics.render().map_err(|error| {
        tracing::error!(%error, "metrics could not be rendered");
        ApiError::internal()
    })?;
    let content_type = "application/openmetrics-text; version=1.0.0; charset=utf-8";
    Ok(([(header::CONTENT_TYPE, content_type)], body).into_response())
}

async fn measure(
    State(state): State<AppState>,
    route: MatchedPath,
    request: Request,
    next: Next,
) -> Response {
    let method = request.method().clone();
    let start = Instant::now();
    let response = next.run(request).await;
    state.metrics.record(
        method.as_str(),
        route.as_str(),
        response.status().as_u16(),
        start.elapsed(),
    );
    response
}

#[derive(Debug)]
struct ApiError {
    status: StatusCode,
    problem: Problem,
}

impl ApiError {
    fn new(status: StatusCode, code: &str, message: String) -> Self {
        Self {
            status,
            problem: Problem {
                code: code.to_owned(),
                message,
            },
        }
    }

    fn invalid(code: &str, message: String) -> Self {
        Self::new(StatusCode::UNPROCESSABLE_ENTITY, code, message)
    }

    fn internal() -> Self {
        Self::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "internal",
            "the request could not be completed".to_owned(),
        )
    }
}

impl From<JsonRejection> for ApiError {
    fn from(rejection: JsonRejection) -> Self {
        Self::new(rejection.status(), "invalid_body", rejection.body_text())
    }
}

impl From<StoreError> for ApiError {
    fn from(error: StoreError) -> Self {
        let (status, code) = match &error {
            StoreError::UnknownItem { .. } => (StatusCode::NOT_FOUND, "unknown_item"),
            StoreError::Insufficient { .. } => (StatusCode::CONFLICT, "insufficient_stock"),
            StoreError::KeyReused { .. } => (StatusCode::CONFLICT, "import_key_reused"),
            StoreError::QuantityTooLarge { .. } => {
                (StatusCode::UNPROCESSABLE_ENTITY, "quantity_too_large")
            }
            StoreError::Corrupt { .. } | StoreError::Migration(_) | StoreError::Database(_) => {
                tracing::error!(?error, "store failure");
                return Self::internal();
            }
        };
        Self::new(status, code, error.to_string())
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, Json(self.problem)).into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use tower::ServiceExt;

    #[tokio::test]
    async fn expired_requests_are_measured() {
        let directory = tempfile::TempDir::new().unwrap();
        let store = Store::open(&directory.path().join("stock.db"))
            .await
            .unwrap();
        let state = AppState {
            store: store.clone(),
            metrics: Metrics::new(),
        };
        let routes = Router::new().route("/slow", get(std::future::pending::<()>));
        let app = limited_and_measured(routes, &state).with_state(state.clone());

        tokio::time::pause();
        let request = Request::builder().uri("/slow").body(Body::empty()).unwrap();
        let response = app.oneshot(request).await.unwrap();
        tokio::time::resume();

        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        let metrics = state.metrics.render().unwrap();
        assert!(metrics.contains(r#"route="/slow",status="503"} 1"#));
        store.close().await;
    }
}
