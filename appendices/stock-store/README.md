# Stock store

The SQLite inventory of Appendix J: a library plus the `stock-db` program.
SQLite is compiled from its C sources, so a C compiler is required.
From the parent workspace:

```console
cargo run -p stock-store --locked -- --database stock.db import monday stock-store/fixtures/monday.csv
cargo run -p stock-store --locked -- --database stock.db withdraw cable 4
cargo run -p stock-store --locked -- --database stock.db list
cargo test -p stock-store --locked
```

- An import is atomic and runs once per key. Reusing a key with other data is
  an error.
- A withdrawal checks and updates the quantity in one statement.
- Quantities above `i64::MAX` are rejected because SQLite integers are signed.
- `migrations/` is embedded in the program. Never edit a migration that has
  already been applied anywhere; add another one.

Code: MIT. Author: Francisco M. Olmedo Bueno. Developed with AI assistance.
