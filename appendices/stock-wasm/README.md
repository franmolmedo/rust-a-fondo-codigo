# Stock WebAssembly

The browser and Node.js adapter of Appendix M. The `wasm-bindgen` command must
have the same version as the library. From the parent workspace:

```console
rustup target add wasm32-unknown-unknown --toolchain 1.95.0
cargo install wasm-bindgen-cli --version 0.2.130 --locked
cargo build -p stock-wasm --release --target wasm32-unknown-unknown --locked
wasm-bindgen target/wasm32-unknown-unknown/release/stock_wasm.wasm --target nodejs --out-dir stock-wasm/pkg/node
wasm-bindgen target/wasm32-unknown-unknown/release/stock_wasm.wasm --target web --out-dir stock-wasm/pkg/web
node --test stock-wasm/tests/inventory.test.cjs
python -m http.server 8000 --bind 127.0.0.1 --directory stock-wasm
```

Open `http://127.0.0.1:8000/web/` for the example page. `pkg/` is generated.

Code: MIT. Author: Francisco M. Olmedo Bueno. Developed with AI assistance.
