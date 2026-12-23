use std::collections::BTreeMap;
use std::num::NonZeroU64;

use stock_store::{Imported, Item, Store, StoreError};
use tempfile::TempDir;

fn totals(entries: &[(&str, u64)]) -> BTreeMap<String, u64> {
    entries
        .iter()
        .map(|&(name, quantity)| (name.to_owned(), quantity))
        .collect()
}

fn units(amount: u64) -> NonZeroU64 {
    NonZeroU64::new(amount).unwrap()
}

fn item(name: &str, quantity: u64) -> Item {
    Item {
        name: name.into(),
        quantity,
    }
}

async fn open() -> (TempDir, Store) {
    let directory = TempDir::new().unwrap();
    let store = Store::open(&directory.path().join("stock.db"))
        .await
        .unwrap();
    (directory, store)
}

#[tokio::test]
async fn data_and_migrations_survive_reopening() {
    let (directory, store) = open().await;
    store
        .import("monday", &totals(&[("cable", 7)]))
        .await
        .unwrap();
    store.close().await;
    let store = Store::open(&directory.path().join("stock.db"))
        .await
        .unwrap();
    assert_eq!(store.items().await.unwrap(), [item("cable", 7)]);
    store.close().await;
}

#[tokio::test]
async fn repeating_an_import_changes_nothing() {
    let (_directory, store) = open().await;
    let monday = totals(&[("cable", 7)]);
    assert_eq!(
        store.import("monday", &monday).await.unwrap(),
        Imported::Applied
    );
    assert_eq!(
        store.import("monday", &monday).await.unwrap(),
        Imported::AlreadyApplied
    );
    assert!(matches!(
        store.import("monday", &totals(&[("cable", 8)])).await,
        Err(StoreError::KeyReused { .. })
    ));
    store.import("tuesday", &monday).await.unwrap();
    assert_eq!(store.items().await.unwrap(), [item("cable", 14)]);
    store.close().await;
}

#[tokio::test]
async fn a_failed_import_leaves_no_partial_changes() {
    let (_directory, store) = open().await;
    let maximum = i64::MAX.unsigned_abs();
    store
        .import("first", &totals(&[("tornillo", maximum)]))
        .await
        .unwrap();
    let error = store
        .import("second", &totals(&[("cable", 3), ("tornillo", 1)]))
        .await
        .unwrap_err();
    assert!(matches!(error, StoreError::QuantityTooLarge { name } if name == "tornillo"));
    assert_eq!(store.items().await.unwrap(), [item("tornillo", maximum)]);
    assert_eq!(
        store
            .import("second", &totals(&[("cable", 3)]))
            .await
            .unwrap(),
        Imported::Applied
    );
    store.close().await;
}

#[tokio::test]
async fn withdrawals_explain_why_they_fail() {
    let (_directory, store) = open().await;
    store
        .import("monday", &totals(&[("cable", 7)]))
        .await
        .unwrap();
    assert_eq!(store.withdraw("cable", units(5)).await.unwrap(), 2);
    assert!(matches!(
        store.withdraw("cable", units(3)).await,
        Err(StoreError::Insufficient { available: 2, .. })
    ));
    assert!(matches!(
        store.withdraw("cable", units(u64::MAX)).await,
        Err(StoreError::Insufficient { available: 2, .. })
    ));
    assert!(matches!(
        store.withdraw("tuerca", units(1)).await,
        Err(StoreError::UnknownItem { .. })
    ));
    store.close().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn concurrent_withdrawals_never_oversell() {
    let (_directory, store) = open().await;
    store
        .import("monday", &totals(&[("cable", 10)]))
        .await
        .unwrap();
    let mut tasks = tokio::task::JoinSet::new();
    for _ in 0..25 {
        let store = store.clone();
        tasks.spawn(async move { store.withdraw("cable", units(1)).await });
    }
    let mut accepted = 0;
    while let Some(result) = tasks.join_next().await {
        match result.unwrap() {
            Ok(_) => accepted += 1,
            Err(StoreError::Insufficient { available: 0, .. }) => {}
            Err(error) => panic!("{error:?}"),
        }
    }
    assert_eq!(accepted, 10);
    assert_eq!(store.items().await.unwrap(), [item("cable", 0)]);
    store.close().await;
}

#[tokio::test]
async fn names_are_data_and_not_sql() {
    let (_directory, store) = open().await;
    let hostile = "x'); DROP TABLE items; --";
    store
        .import("monday", &totals(&[(hostile, 1)]))
        .await
        .unwrap();
    assert_eq!(store.items().await.unwrap(), [item(hostile, 1)]);
    store.close().await;
}
