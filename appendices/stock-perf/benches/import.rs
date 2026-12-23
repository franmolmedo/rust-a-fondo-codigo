use std::hint::black_box;

use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use rust_appendix_lab::data::Limits;
use stock_perf::sample::inventory;
use stock_perf::{lines, totals};

const LIMITS: Limits = Limits {
    line_bytes: 256,
    total_bytes: 1 << 30,
    distinct_items: 100_000,
};

fn imports(criterion: &mut Criterion) {
    let mut group = criterion.benchmark_group("import");
    group.sample_size(20);
    for records in [100, 10_000, 1_000_000] {
        let input = inventory(records, 1_000);
        group.throughput(Throughput::Bytes(input.len() as u64));
        group.bench_with_input(BenchmarkId::new("baseline", records), &input, |b, input| {
            b.iter(|| totals::baseline(black_box(input), LIMITS));
        });
        group.bench_with_input(BenchmarkId::new("borrowed", records), &input, |b, input| {
            b.iter(|| totals::borrowed(black_box(input), LIMITS));
        });
        group.bench_with_input(BenchmarkId::new("parallel", records), &input, |b, input| {
            b.iter(|| totals::parallel(black_box(input), LIMITS));
        });
    }
    group.finish();
}

fn line_counts(criterion: &mut Criterion) {
    let input = inventory(100_000, 1_000);
    let bytes = input.as_bytes();
    let mut group = criterion.benchmark_group("lines");
    group.throughput(Throughput::Bytes(bytes.len() as u64));
    group.bench_function("scalar", |b| b.iter(|| lines::scalar(black_box(bytes))));
    group.bench_function("library", |b| b.iter(|| lines::library(black_box(bytes))));
    group.bench_function("detected", |b| b.iter(|| lines::detected(black_box(bytes))));
    group.finish();
}

criterion_group!(benches, imports, line_counts);
criterion_main!(benches);
