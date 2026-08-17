# Executable solutions

[English](README.md) | [Español](README.es.md) | [日本語](README.ja.md) | [简体中文](README.zh-CN.md)

This crate contains reference implementations for the exercises, fourteen
katas, and nine projects in *Rust a fondo*.

Each implementation carries a stable marker such as:

```rust
// SOLUTION: C24-E06
```

The full prompt, discussion, and alternatives remain in the book. This
repository provides code that readers can compile, run, and modify.

## Module map

| File | Chapters |
|---|---:|
| `fundamentals.rs` | 1–10 |
| `functional.rs` | 11–14 |
| `abstraction.rs` | 15–20 |
| `memory.rs` | 21–24 |
| `organization.rs` | 25–29, 49–51, and 53–55 |
| `concurrency.rs` | 30–32 |
| `async_rust.rs` | 33–43 |
| `unsafe_low_level.rs` | 44–48 |
| `compiler.rs` | 52 |
| `katas.rs` | 56 |
| `projects.rs` | 57 |
| `mastery.rs` | 58 |

## Running the tests

From the repository root:

```bash
cargo test -p course-solutions --locked
cargo test -p course-solutions --all-features --locked
cargo clippy -p course-solutions --all-targets --all-features --locked -- -D warnings
```

To find or run a specific solution:

```bash
rg "SOLUTION: C35-E04" solutions/src
cargo test -p course-solutions c35
```

Open-ended solutions represent one reasoned alternative, not the only valid
architecture.
