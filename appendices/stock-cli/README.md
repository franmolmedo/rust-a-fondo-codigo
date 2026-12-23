# Stock CLI

The companion program for Appendix I. It adds subcommands, TOML settings, JSON
output and contextual errors to the inventory library used in Appendix F.
Run these commands from the parent workspace:

```console
cargo run -p stock-cli --locked -- summary stock-cli/fixtures/inventory.csv
cargo run -p stock-cli --locked -- low stock-cli/fixtures/inventory.csv --below 5
cargo run -p stock-cli --locked -- check stock-cli/fixtures/invalid.csv stock-cli/fixtures/inventory.csv
cargo test -p stock-cli --locked
```

The input format is the one documented in the [inventory CLI](../inventory-cli/README.md).
Use `-` as the input path to read standard input.

Settings come from the file named by `--config` or `STOCK_CONFIG`; the option
wins if both are present. Command options override the file, and the file
overrides the defaults. Unknown keys are rejected. See
[the example](fixtures/stock.toml).

Exit status 0 means success, 1 means a configuration, input or output failure,
and 2 means an incorrect invocation. A pipe closed by the reader counts as
success. `low` returns 0 whether or not it finds items.

`package.py` does not include this program.

Code: MIT. Author: Francisco M. Olmedo Bueno. Developed with AI assistance.
