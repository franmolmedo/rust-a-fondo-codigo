# Stock performance examples

## AP-L-B001

```rust
use criterion::{Criterion, Throughput};
use rust_appendix_lab::data::{Limits, summarize};
use std::hint::black_box;

fn import(criterion: &mut Criterion) {
    let input = "cable,7\nadaptador,4\n".repeat(1_000);
    let mut group = criterion.benchmark_group("import");
    group.throughput(Throughput::Bytes(input.len() as u64));
    group.bench_function("baseline", |bencher| {
        bencher.iter(|| summarize(black_box(input.as_bytes()), Limits::default()));
    });
    group.finish();
}
```

## AP-L-B003

```rust
use rayon::prelude::*;

let quantities: Vec<u64> = (1..=100_000).collect();
let sequential: u64 = quantities.iter().sum();
let parallel: u64 = quantities.par_iter().sum();
assert_eq!(parallel, sequential);
```

## AP-L-B004

```rust
fn count(bytes: &[u8]) -> usize {
    #[cfg(target_arch = "x86_64")]
    if std::arch::is_x86_feature_detected!("avx2") {
        // SAFETY: AVX2 support was checked on the previous line.
        return unsafe { count_avx2(bytes) };
    }
    bytes.iter().filter(|&&byte| byte == b'\n').count()
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
fn count_avx2(bytes: &[u8]) -> usize {
    bytes.iter().filter(|&&byte| byte == b'\n').count()
}

assert_eq!(count(b"cable,7\nadaptador,4\n"), 2);
```

## AP-L-B005

```rust
#[cfg(target_arch = "x86_64")]
fn wide_multiply(left: u64, right: u64) -> (u64, u64) {
    let low;
    let high;
    // SAFETY: MUL reads the declared registers, writes RAX and RDX and
    // does not touch memory or the stack.
    unsafe {
        std::arch::asm!(
            "mul {right}",
            right = in(reg) right,
            inlateout("rax") left => low,
            lateout("rdx") high,
            options(pure, nomem, nostack),
        );
    }
    (low, high)
}

#[cfg(target_arch = "x86_64")]
{
    let expected = u128::from(u64::MAX) * 7;
    let (low, high) = wide_multiply(u64::MAX, 7);
    assert_eq!(low, expected as u64);
    assert_eq!(high, (expected >> 64) as u64);
}
```
