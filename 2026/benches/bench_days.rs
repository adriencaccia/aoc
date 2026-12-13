use criterion::{Criterion, criterion_group, criterion_main};
use paste::paste;
use std::hint::black_box;

macro_rules! benches_day {
    ($day_num:literal) => {
        paste! {
            use rust_2026::[<day $day_num>];

            pub fn [<bench_day $day_num>](c: &mut Criterion) {
                let mut group = c.benchmark_group(concat!("day", $day_num));
                let input = include_str!(concat!("../src/day", $day_num, "/input.txt"));
                group.bench_function("part1", |b| b.iter(|| [<day $day_num>]::part1(black_box(input))));
                group.bench_function("part2", |b| b.iter(|| [<day $day_num>]::part2(black_box(input))));
            }
        }
    };
}

macro_rules! benches_day_part1 {
    ($day_num:literal) => {
        paste! {
            use rust_2026::[<day $day_num>];

            pub fn [<bench_day $day_num>](c: &mut Criterion) {
                let mut group = c.benchmark_group(concat!("day", $day_num));
                let input = include_str!(concat!("../src/day", $day_num, "/input.txt"));
                group.bench_function("part1", |b| b.iter(|| [<day $day_num>]::part1(black_box(input))));
            }
        }
    };
}

macro_rules! benches {
    ($($day_num:literal),*) => {
        paste! {
            $(
                benches_day!($day_num);
            )*

            criterion_group!(benches, $([<bench_day $day_num>]),*);
        }
    };
}

macro_rules! benches_part1 {
    ($($day_num:literal),*) => {
        paste! {
            $(
                benches_day_part1!($day_num);
            )*

            criterion_group!(benches_part1, $([<bench_day $day_num>]),*);
        }
    };
}

benches!(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11);
// The last day's part 2 delivers everything, with no puzzle
benches_part1!(12);
criterion_main!(benches, benches_part1);
