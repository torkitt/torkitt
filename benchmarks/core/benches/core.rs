//! Benchmarks des primitives de `torkitt-core`.

#![allow(missing_docs)]

use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use torkitt_core::{Identifier, SchemaVersion};

fn identifier(c: &mut Criterion) {
    let mut g = c.benchmark_group("identifier");
    g.bench_function("parse_valid", |b| {
        b.iter(|| Identifier::new(black_box("analytics-service-v2")))
    });
    g.bench_function("parse_invalid", |b| {
        b.iter(|| Identifier::new(black_box("Analytics_Service")))
    });
    g.finish();
}

fn schema_version(c: &mut Criterion) {
    let mut g = c.benchmark_group("schema_version");
    g.bench_function("parse", |b| {
        b.iter(|| black_box("12.34.56").parse::<SchemaVersion>())
    });
    let required = SchemaVersion::new(1, 2, 0);
    let candidate = SchemaVersion::new(1, 4, 1);
    g.bench_function("is_compatible_with", |b| {
        b.iter(|| black_box(candidate).is_compatible_with(black_box(&required)))
    });
    g.finish();
}

criterion_group!(benches, identifier, schema_version);
criterion_main!(benches);
