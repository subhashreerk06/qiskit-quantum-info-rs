#![allow(missing_docs)]
//! Pauli kernel benchmarks.

use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion};

use qi_core::{Compose, NumQubits};
use qi_pauli::{PackedPauliRows, Pauli};
use qi_testkit::{deterministic_pauli_corpus, Seed};

fn benchmark_parse_from_label(criterion: &mut Criterion) {
    let labels = ["XYZXYZXYZXYZ", "-iYYYYYYYYYYYY", "iIXYZIXYZIXYZ"];

    let mut group = criterion.benchmark_group("pauli_parse_from_label");
    for label in labels {
        group.bench_with_input(
            BenchmarkId::from_parameter(label),
            label,
            |bencher, label| {
                bencher.iter(|| {
                    let parsed = Pauli::from_label(label);
                    assert!(parsed.is_ok());
                });
            },
        );
    }
    group.finish();
}

fn benchmark_commutation_checks(criterion: &mut Criterion) {
    let corpus =
        deterministic_pauli_corpus(NumQubits::new(64), 128, Seed::new(17)).unwrap_or_default();
    let mut group = criterion.benchmark_group("pauli_commutation");
    group.bench_function("random_corpus_pairs", |bencher| {
        bencher.iter(|| {
            let mut commutes = 0usize;
            for pair in corpus.chunks(2) {
                if let [left, right] = pair {
                    if left.commutes_with(right).unwrap_or(false) {
                        commutes += 1;
                    }
                }
            }
            assert!(commutes <= corpus.len());
        });
    });
    group.finish();
}

fn benchmark_compose_on_corpus(criterion: &mut Criterion) {
    let corpus =
        deterministic_pauli_corpus(NumQubits::new(48), 64, Seed::new(23)).unwrap_or_default();
    let mut group = criterion.benchmark_group("pauli_compose");
    group.bench_function("full_width", |bencher| {
        bencher.iter(|| {
            let mut produced = 0usize;
            for pair in corpus.chunks(2) {
                if let [left, right] = pair {
                    let result = left.compose(right, None);
                    assert!(result.is_ok());
                    produced += 1;
                }
            }
            assert!(produced <= corpus.len());
        });
    });
    group.finish();
}

fn benchmark_packed_row_traversal(criterion: &mut Criterion) {
    let corpus =
        deterministic_pauli_corpus(NumQubits::new(96), 256, Seed::new(31)).unwrap_or_default();
    let rows = PackedPauliRows::from_paulis(&corpus).unwrap_or_else(|_| {
        PackedPauliRows::new(NumQubits::new(0), Vec::new(), Vec::new(), Vec::new())
            .unwrap_or_else(|_| unreachable!())
    });

    let mut group = criterion.benchmark_group("packed_pauli_rows");
    group.bench_function("row_major_traversal", |bencher| {
        bencher.iter(|| {
            let mut parity = 0u8;
            for row in rows.iter_rows() {
                parity ^= row.phase().value();
                parity ^= (row
                    .z_words()
                    .iter()
                    .map(|value| value.count_ones())
                    .sum::<u32>()
                    & 1) as u8;
            }
            assert!(parity < 8);
        });
    });
    group.finish();
}

criterion_group!(
    benches,
    benchmark_parse_from_label,
    benchmark_commutation_checks,
    benchmark_compose_on_corpus,
    benchmark_packed_row_traversal
);
criterion_main!(benches);
