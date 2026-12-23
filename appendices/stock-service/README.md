# Stock service

The HTTP service and client of Appendix K, built on [stock-store](../stock-store/README.md).
From the parent workspace, in two terminals:

```console
cargo run -p stock-service --bin stock-server --locked -- --database stock.db
cargo run -p stock-service --bin stock-client --locked -- import monday stock-store/fixtures/monday.csv
cargo test -p stock-service --locked
```

The server listens only on the loopback interface. It has no authentication,
authorization, TLS or per-client limits and must not be exposed to a network.
`RUST_LOG` controls the log level. The client retries imports, which carry a
key, and never retries withdrawals.

Code: MIT. Author: Francisco M. Olmedo Bueno. Developed with AI assistance.
