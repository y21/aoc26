use std::{hint::black_box, time::Instant};

pub type HashMap<K, V> = std::collections::HashMap<K, V>;

pub fn bench(label: &str, v: impl Fn(&str) -> i64, input: &str) {
    let input = black_box(input);
    let instant = Instant::now();
    let count = 100000;
    for _ in 0..count {
        black_box(v(input));
    }
    let e = instant.elapsed() / count;
    println!("{}: {} ({:?})", label, v(input), e);
}
