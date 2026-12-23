# Stock store examples

## AP-J-B004

```rust
use sqlx::sqlite::SqlitePool;

async fn quantity(pool: &SqlitePool, name: &str) -> sqlx::Result<Option<i64>> {
    sqlx::query_scalar("SELECT quantity FROM items WHERE name = ?1")
        .bind(name)
        .fetch_optional(pool)
        .await
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> sqlx::Result<()> {
    let pool = SqlitePool::connect("sqlite::memory:").await?;
    sqlx::query("CREATE TABLE items (name TEXT PRIMARY KEY, quantity INTEGER NOT NULL) STRICT")
        .execute(&pool)
        .await?;
    sqlx::query("INSERT INTO items VALUES (?1, ?2)")
        .bind("cable")
        .bind(7)
        .execute(&pool)
        .await?;

    assert_eq!(quantity(&pool, "cable").await?, Some(7));
    assert_eq!(quantity(&pool, "' OR 1 = 1 --").await?, None);
    Ok(())
}
```

## AP-J-B005

```rust,compile_fail
let name = String::from("cable");
let sql = format!("SELECT quantity FROM items WHERE name = '{name}'");
let query = sqlx::query::<sqlx::Sqlite>(&sql);
```

## AP-J-B006

```rust
let quantity: u64 = 9_223_372_036_854_775_808;
assert!(i64::try_from(quantity).is_err());

let stored: i64 = 7;
assert_eq!(u64::try_from(stored), Ok(7));
```
