use criterion::{BenchmarkId, BatchSize, Criterion, black_box, criterion_group, criterion_main};
use flaky_vec::FlakyVec;

const SIZES: &[usize] = &[100, 1_000, 10_000];

trait BenchElem: Clone + 'static {
    fn from_index(i: usize) -> Self;
    fn as_u64(&self) -> u64;
}

impl BenchElem for u8 {
    fn from_index(i: usize) -> Self { i as u8 }
    fn as_u64(&self) -> u64 { *self as u64 }
}

impl BenchElem for u64 {
    fn from_index(i: usize) -> Self { i as u64 }
    fn as_u64(&self) -> u64 { *self }
}

impl BenchElem for [u8; 256] {
    fn from_index(i: usize) -> Self {
        let mut a = [0u8; 256];
        a[0] = i as u8;
        a
    }
    fn as_u64(&self) -> u64 { self[0] as u64 }
}

fn make_flaky<T: BenchElem>(n: usize) -> FlakyVec<T> {
    (0..n).map(T::from_index).collect()
}

fn make_vec<T: BenchElem>(n: usize) -> Vec<T> {
    (0..n).map(T::from_index).collect()
}

// ==================== Core benchmarks (u8) ====================

fn iteration(c: &mut Criterion) {
    let mut group = c.benchmark_group("iteration");
    for &size in SIZES {
        let flaky = make_flaky::<u8>(size);
        let vec = make_vec::<u8>(size);
        group.bench_with_input(BenchmarkId::new("FlakyVec", size), &size, |b, _| {
            b.iter(|| -> u64 { black_box(&flaky).iter().map(|&x| x as u64).sum() })
        });
        group.bench_with_input(BenchmarkId::new("Vec", size), &size, |b, _| {
            b.iter(|| -> u64 { black_box(&vec).iter().map(|&x| x as u64).sum() })
        });
    }
    group.finish();
}

fn iteration_linear(c: &mut Criterion) {
    let mut group = c.benchmark_group("iteration_linear");
    for &size in SIZES {
        let flaky = make_flaky::<u8>(size);
        let vec = make_vec::<u8>(size);
        group.bench_with_input(BenchmarkId::new("FlakyVec", size), &size, |b, &n| {
            b.iter(|| -> u64 {
                let fv = black_box(&flaky);
                (0..n).map(|i| fv[i] as u64).sum()
            })
        });
        group.bench_with_input(BenchmarkId::new("Vec", size), &size, |b, &n| {
            b.iter(|| -> u64 {
                let v = black_box(&vec);
                (0..n).map(|i| v[i] as u64).sum()
            })
        });
    }
    group.finish();
}

fn insert_front(c: &mut Criterion) {
    let mut group = c.benchmark_group("insert_front");
    for &size in SIZES {
        group.bench_with_input(BenchmarkId::new("FlakyVec", size), &size, |b, &n| {
            b.iter_batched(
                || make_flaky::<u8>(n),
                |mut fv| { fv.insert(0, black_box(42)); fv },
                BatchSize::SmallInput,
            )
        });
        group.bench_with_input(BenchmarkId::new("Vec", size), &size, |b, &n| {
            b.iter_batched(
                || make_vec::<u8>(n),
                |mut v| { v.insert(0, black_box(42)); v },
                BatchSize::SmallInput,
            )
        });
    }
    group.finish();
}

fn insert_middle(c: &mut Criterion) {
    let mut group = c.benchmark_group("insert_middle");
    for &size in SIZES {
        group.bench_with_input(BenchmarkId::new("FlakyVec", size), &size, |b, &n| {
            b.iter_batched(
                || make_flaky::<u8>(n),
                |mut fv| { fv.insert(n / 2, black_box(42)); fv },
                BatchSize::SmallInput,
            )
        });
        group.bench_with_input(BenchmarkId::new("Vec", size), &size, |b, &n| {
            b.iter_batched(
                || make_vec::<u8>(n),
                |mut v| { v.insert(n / 2, black_box(42)); v },
                BatchSize::SmallInput,
            )
        });
    }
    group.finish();
}

fn remove_front(c: &mut Criterion) {
    let mut group = c.benchmark_group("remove_front");
    for &size in SIZES {
        group.bench_with_input(BenchmarkId::new("FlakyVec", size), &size, |b, &n| {
            b.iter_batched(
                || make_flaky::<u8>(n),
                |mut fv| { fv.remove(0); fv },
                BatchSize::SmallInput,
            )
        });
        group.bench_with_input(BenchmarkId::new("Vec", size), &size, |b, &n| {
            b.iter_batched(
                || make_vec::<u8>(n),
                |mut v| { v.remove(0); v },
                BatchSize::SmallInput,
            )
        });
    }
    group.finish();
}

fn remove_middle(c: &mut Criterion) {
    let mut group = c.benchmark_group("remove_middle");
    for &size in SIZES {
        group.bench_with_input(BenchmarkId::new("FlakyVec", size), &size, |b, &n| {
            b.iter_batched(
                || make_flaky::<u8>(n),
                |mut fv| { fv.remove(n / 2); fv },
                BatchSize::SmallInput,
            )
        });
        group.bench_with_input(BenchmarkId::new("Vec", size), &size, |b, &n| {
            b.iter_batched(
                || make_vec::<u8>(n),
                |mut v| { v.remove(n / 2); v },
                BatchSize::SmallInput,
            )
        });
    }
    group.finish();
}

fn push_back(c: &mut Criterion) {
    let mut group = c.benchmark_group("push_back");
    for &size in SIZES {
        group.bench_with_input(BenchmarkId::new("FlakyVec", size), &size, |b, &n| {
            b.iter_batched(
                || make_flaky::<u8>(n),
                |mut fv| { fv.push(black_box(42)); fv },
                BatchSize::SmallInput,
            )
        });
        group.bench_with_input(BenchmarkId::new("Vec", size), &size, |b, &n| {
            b.iter_batched(
                || make_vec::<u8>(n),
                |mut v| { v.push(black_box(42)); v },
                BatchSize::SmallInput,
            )
        });
    }
    group.finish();
}

// ==================== Element size benchmarks ====================
// Iteration + insert_front across element sizes to show how memmove
// cost and cache pressure scale with element width.

macro_rules! typed_benches {
    ($iter_fn:ident, $iter_group:expr,
     $ins_fn:ident, $ins_group:expr,
     $ty:ty, $val:expr) => {
        fn $iter_fn(c: &mut Criterion) {
            let mut group = c.benchmark_group($iter_group);
            for &size in SIZES {
                let flaky = make_flaky::<$ty>(size);
                let vec = make_vec::<$ty>(size);
                group.bench_with_input(BenchmarkId::new("FlakyVec", size), &size, |b, _| {
                    b.iter(|| -> u64 { black_box(&flaky).iter().map(|x| x.as_u64()).sum() })
                });
                group.bench_with_input(BenchmarkId::new("Vec", size), &size, |b, _| {
                    b.iter(|| -> u64 { black_box(&vec).iter().map(|x| x.as_u64()).sum() })
                });
            }
            group.finish();
        }

        fn $ins_fn(c: &mut Criterion) {
            let mut group = c.benchmark_group($ins_group);
            for &size in SIZES {
                group.bench_with_input(BenchmarkId::new("FlakyVec", size), &size, |b, &n| {
                    b.iter_batched(
                        || make_flaky::<$ty>(n),
                        |mut fv| { fv.insert(0, black_box($val)); fv },
                        BatchSize::SmallInput,
                    )
                });
                group.bench_with_input(BenchmarkId::new("Vec", size), &size, |b, &n| {
                    b.iter_batched(
                        || make_vec::<$ty>(n),
                        |mut v| { v.insert(0, black_box($val)); v },
                        BatchSize::SmallInput,
                    )
                });
            }
            group.finish();
        }
    }
}

typed_benches!(
    iteration_u64, "iteration_u64",
    insert_front_u64, "insert_front_u64",
    u64, 42u64
);

typed_benches!(
    iteration_256b, "iteration_256b",
    insert_front_256b, "insert_front_256b",
    [u8; 256], [42u8; 256]
);

criterion_group!(
    benches,
    iteration, iteration_linear,
    insert_front, insert_middle, remove_front, remove_middle, push_back,
    iteration_u64, insert_front_u64,
    iteration_256b, insert_front_256b,
);
criterion_main!(benches);
