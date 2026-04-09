#![allow(missing_docs)]
//! Smoke benchmarks for repository-wide benchmark plumbing.

use criterion::{criterion_group, criterion_main, Criterion};
use qi_bench::BenchmarkCase;

fn benchmark_total_dimension(criterion: &mut Criterion) {
    criterion.bench_function("subsystem_dims_total_dimension", |bencher| {
        bencher.iter(|| {
            let case = BenchmarkCase::smoke();
            let total = case.as_ref().map(|value| value.dims().total_dimension());
            assert!(matches!(total, Ok(Ok(16))));
        });
    });
}

criterion_group!(benches, benchmark_total_dimension);
criterion_main!(benches);
