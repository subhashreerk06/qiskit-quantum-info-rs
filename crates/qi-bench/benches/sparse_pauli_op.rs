#![allow(missing_docs)]
//! SparsePauliOp benchmarks.

use criterion::{criterion_group, criterion_main, Criterion};

use qi_core::{ComplexScalar64, Tolerance};
use qi_pauli::SparsePauliOp;
use qi_testkit::{deterministic_pauli_corpus, Seed};

fn make_duplicate_heavy_operator(terms: usize) -> SparsePauliOp {
    let corpus = deterministic_pauli_corpus(qi_core::NumQubits::new(24), terms / 4, Seed::new(101))
        .unwrap_or_default();
    let mut items = Vec::with_capacity(terms);
    for pauli in &corpus {
        let label = pauli.to_label();
        items.push((label.clone(), ComplexScalar64::new(1.0, 0.0)));
        items.push((label.clone(), ComplexScalar64::new(2.0, 0.0)));
        items.push((label.clone(), ComplexScalar64::new(-1.0, 0.0)));
        items.push((label, ComplexScalar64::new(0.5, 0.0)));
    }
    let refs = items
        .iter()
        .map(|(label, coeff)| (label.as_str(), *coeff))
        .collect::<Vec<_>>();
    match SparsePauliOp::from_list(&refs) {
        Ok(op) => op,
        Err(_) => match SparsePauliOp::new(
            qi_pauli::PackedPauliRows::new(
                qi_core::NumQubits::new(0),
                Vec::new(),
                Vec::new(),
                Vec::new(),
            )
            .unwrap_or_else(|error| panic!("empty packed Pauli rows construction failed: {error}")),
            Vec::new(),
        ) {
            Ok(op) => op,
            Err(error) => panic!("empty sparse Pauli operator construction failed: {error}"),
        },
    }
}

fn benchmark_simplify_duplicate_heavy(criterion: &mut Criterion) {
    let op = make_duplicate_heavy_operator(10_000);
    let tol = match Tolerance::new(1.0e-12, 1.0e-12) {
        Ok(tol) => tol,
        Err(error) => panic!("benchmark tolerance construction failed: {error}"),
    };
    criterion.bench_function("sparse_pauli_op_simplify_duplicate_heavy", |bencher| {
        bencher.iter(|| {
            let simplified = op.simplify(tol);
            assert!(simplified.is_ok());
        });
    });
}

fn benchmark_group_commuting(criterion: &mut Criterion) {
    let op = make_duplicate_heavy_operator(4_000);
    criterion.bench_function("sparse_pauli_op_group_commuting", |bencher| {
        bencher.iter(|| {
            let groups = op.group_commuting();
            assert!(groups.is_ok());
        });
    });
}

fn benchmark_large_numeric_container(criterion: &mut Criterion) {
    let op = make_duplicate_heavy_operator(100_000);
    criterion.bench_function("sparse_pauli_op_100k_term_len_scan", |bencher| {
        bencher.iter(|| {
            let mut acc = 0usize;
            for coeff in op.coeffs() {
                if coeff.re != 0.0 || coeff.im != 0.0 {
                    acc += 1;
                }
            }
            assert!(acc <= op.len());
        });
    });
}

fn benchmark_dense_conversion_guarded(criterion: &mut Criterion) {
    let op = SparsePauliOp::from_list(&[
        ("XX", ComplexScalar64::new(1.0, 0.0)),
        ("ZZ", ComplexScalar64::new(1.0, 0.0)),
        ("-iYY", ComplexScalar64::new(0.5, 0.0)),
    ])
    .unwrap_or_else(|error| panic!("small sparse Pauli operator construction failed: {error}"));
    criterion.bench_function("sparse_pauli_op_to_matrix_small", |bencher| {
        bencher.iter(|| {
            let matrix = op.to_matrix();
            assert!(matrix.is_ok());
        });
    });
}

criterion_group!(
    benches,
    benchmark_simplify_duplicate_heavy,
    benchmark_group_commuting,
    benchmark_large_numeric_container,
    benchmark_dense_conversion_guarded
);
criterion_main!(benches);
