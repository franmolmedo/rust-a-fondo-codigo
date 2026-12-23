#![doc = include_str!("../doctests.md")]

use std::collections::BTreeMap;
use std::num::NonZeroU64;
use std::path::Path;
use std::time::Duration;

use rust_appendix_lab::data::write_report;
use sqlx::migrate::{MigrateError, Migrator};
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePool, SqlitePoolOptions};
use thiserror::Error;

static MIGRATIONS: Migrator = sqlx::migrate!();

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub name: String,
    pub quantity: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Imported {
    Applied,
    AlreadyApplied,
}

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("item {name} does not exist")]
    UnknownItem { name: String },
    #[error("only {available} units of {name} are available")]
    Insufficient { name: String, available: u64 },
    #[error("the total for {name} is too large to store")]
    QuantityTooLarge { name: String },
    #[error("import key {key} was already used with different data")]
    KeyReused { key: String },
    #[error("the database contains an invalid quantity for {name}")]
    Corrupt { name: String },
    #[error("database migration failed")]
    Migration(#[from] MigrateError),
    #[error("database operation failed")]
    Database(#[from] sqlx::Error),
}

#[derive(Debug, Clone)]
pub struct Store {
    pool: SqlitePool,
}

impl Store {
    pub async fn open(path: &Path) -> Result<Self, StoreError> {
        let options = SqliteConnectOptions::new()
            .filename(path)
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal)
            .busy_timeout(Duration::from_secs(5));
        let pool = SqlitePoolOptions::new()
            .max_connections(4)
            .acquire_timeout(Duration::from_secs(5))
            .connect_with(options)
            .await?;
        MIGRATIONS.run(&pool).await?;
        Ok(Self { pool })
    }

    pub async fn close(&self) {
        self.pool.close().await;
    }

    pub async fn import(
        &self,
        key: &str,
        totals: &BTreeMap<String, u64>,
    ) -> Result<Imported, StoreError> {
        let report = canonical_report(totals);
        let mut transaction = self.pool.begin().await?;
        let inserted = sqlx::query(
            "INSERT INTO imports (key, report) VALUES (?1, ?2) ON CONFLICT (key) DO NOTHING",
        )
        .bind(key)
        .bind(&report)
        .execute(&mut *transaction)
        .await?;
        if inserted.rows_affected() == 0 {
            let previous: String = sqlx::query_scalar("SELECT report FROM imports WHERE key = ?1")
                .bind(key)
                .fetch_one(&mut *transaction)
                .await?;
            return if previous == report {
                Ok(Imported::AlreadyApplied)
            } else {
                Err(StoreError::KeyReused { key: key.into() })
            };
        }
        for (name, &quantity) in totals {
            let too_large = || StoreError::QuantityTooLarge { name: name.clone() };
            let quantity = i64::try_from(quantity).map_err(|_| too_large())?;
            let written = sqlx::query(
                "INSERT INTO items (name, quantity) VALUES (?1, ?2)
                 ON CONFLICT (name) DO UPDATE SET quantity = quantity + excluded.quantity
                 WHERE quantity <= 9223372036854775807 - excluded.quantity",
            )
            .bind(name)
            .bind(quantity)
            .execute(&mut *transaction)
            .await?;
            if written.rows_affected() == 0 {
                return Err(too_large());
            }
        }
        transaction.commit().await?;
        Ok(Imported::Applied)
    }

    pub async fn withdraw(&self, name: &str, amount: NonZeroU64) -> Result<u64, StoreError> {
        let mut transaction = self.pool.begin().await?;
        if let Ok(amount) = i64::try_from(amount.get()) {
            let remaining: Option<i64> = sqlx::query_scalar(
                "UPDATE items SET quantity = quantity - ?1
                 WHERE name = ?2 AND quantity >= ?1
                 RETURNING quantity",
            )
            .bind(amount)
            .bind(name)
            .fetch_optional(&mut *transaction)
            .await?;
            if let Some(remaining) = remaining {
                let remaining = to_quantity(name, remaining)?;
                transaction.commit().await?;
                return Ok(remaining);
            }
        }
        let available: Option<i64> =
            sqlx::query_scalar("SELECT quantity FROM items WHERE name = ?1")
                .bind(name)
                .fetch_optional(&mut *transaction)
                .await?;
        match available {
            None => Err(StoreError::UnknownItem { name: name.into() }),
            Some(available) => Err(StoreError::Insufficient {
                name: name.into(),
                available: to_quantity(name, available)?,
            }),
        }
    }

    pub async fn items(&self) -> Result<Vec<Item>, StoreError> {
        let rows: Vec<(String, i64)> =
            sqlx::query_as("SELECT name, quantity FROM items ORDER BY name")
                .fetch_all(&self.pool)
                .await?;
        rows.into_iter()
            .map(|(name, quantity)| {
                let quantity = to_quantity(&name, quantity)?;
                Ok(Item { name, quantity })
            })
            .collect()
    }
}

fn to_quantity(name: &str, value: i64) -> Result<u64, StoreError> {
    u64::try_from(value).map_err(|_| StoreError::Corrupt { name: name.into() })
}

fn canonical_report(totals: &BTreeMap<String, u64>) -> String {
    let mut bytes = Vec::new();
    write_report(&mut bytes, totals).expect("writing to a Vec cannot fail");
    String::from_utf8(bytes).expect("names are UTF-8")
}
