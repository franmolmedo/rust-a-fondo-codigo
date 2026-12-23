# Stock performance

The experiments of Appendix L: three versions of the inventory import and
three ways to count lines. From the parent workspace:

```console
cargo test -p stock-perf --locked
cargo bench -p stock-perf --bench import --locked
```

The tests require every version to return the same totals or the same error as
the original. Benchmark results depend on the machine; alternate variants
before comparing them.

Code: MIT. Author: Francisco M. Olmedo Bueno. Developed with AI assistance.
