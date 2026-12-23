use std::num::NonZeroU64;
use std::time::Duration;

use reqwest::{Client, RequestBuilder, StatusCode, Url};
use serde::de::DeserializeOwned;
use thiserror::Error;

use crate::api::{ImportResult, Item, Items, Problem, Withdrawal};

const IMPORT_ATTEMPTS: u32 = 3;

#[derive(Debug, Error)]
pub enum ClientError {
    #[error("the base URL cannot contain paths")]
    InvalidBase,
    #[error("the service answered {status}: {}", problem.message)]
    Rejected {
        status: StatusCode,
        problem: Problem,
    },
    #[error("the service answered {0} without a recognizable error")]
    UnexpectedStatus(StatusCode),
    #[error("the request could not be completed")]
    Transport(#[from] reqwest::Error),
}

impl ClientError {
    fn is_temporary(&self) -> bool {
        match self {
            Self::Transport(error) => error.is_connect() || error.is_timeout(),
            Self::UnexpectedStatus(status) => *status == StatusCode::SERVICE_UNAVAILABLE,
            Self::InvalidBase | Self::Rejected { .. } => false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct StockClient {
    http: Client,
    base: Url,
}

impl StockClient {
    pub fn new(base: Url) -> Result<Self, ClientError> {
        let http = Client::builder()
            .connect_timeout(Duration::from_secs(2))
            .timeout(Duration::from_secs(15))
            .build()?;
        Ok(Self { http, base })
    }

    pub async fn items(&self) -> Result<Vec<Item>, ClientError> {
        let items: Items = send(self.http.get(self.url(&["items"])?)).await?;
        Ok(items.items)
    }

    pub async fn withdraw(&self, name: &str, amount: NonZeroU64) -> Result<Item, ClientError> {
        let url = self.url(&["items", name, "withdrawals"])?;
        send(self.http.post(url).json(&Withdrawal { amount })).await
    }

    pub async fn import(&self, key: &str, inventory: &str) -> Result<ImportResult, ClientError> {
        let url = self.url(&["imports", key])?;
        let mut attempt = 1;
        loop {
            let request = self.http.put(url.clone()).body(inventory.to_owned());
            match send(request).await {
                Err(error) if error.is_temporary() && attempt < IMPORT_ATTEMPTS => {
                    tracing::warn!(attempt, %error, "retrying the import");
                    tokio::time::sleep(Duration::from_millis(100 << attempt)).await;
                    attempt += 1;
                }
                result => return result,
            }
        }
    }

    fn url(&self, segments: &[&str]) -> Result<Url, ClientError> {
        let mut url = self.base.clone();
        url.path_segments_mut()
            .map_err(|()| ClientError::InvalidBase)?
            .clear()
            .extend(segments);
        Ok(url)
    }
}

async fn send<T: DeserializeOwned>(request: RequestBuilder) -> Result<T, ClientError> {
    let response = request.send().await?;
    let status = response.status();
    if status.is_success() {
        return Ok(response.json().await?);
    }
    match response.json().await {
        Ok(problem) => Err(ClientError::Rejected { status, problem }),
        Err(_) => Err(ClientError::UnexpectedStatus(status)),
    }
}
