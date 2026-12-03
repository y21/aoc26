use std::{
    hint::black_box,
    time::{Duration, Instant},
};

pub type HashMap<K, V> = std::collections::HashMap<K, V>;

pub fn bench(label: &str, v: impl Fn(&str) -> i64, input: &str) {
    let input = black_box(input);

    let count = {
        let i = Instant::now();
        black_box(v(input));
        let e = i.elapsed();
        if e <= const { Duration::from_micros(10) } {
            300000
        } else if e <= const { Duration::from_micros(100) } {
            30000
        } else if e <= const { Duration::from_millis(10) } {
            3000
        } else {
            1
        }
    };

    let instant = Instant::now();
    for _ in 0..count {
        black_box(v(input));
    }
    let e = instant.elapsed() / count;
    println!("{}: {} ({:?} @ {count}x)", label, v(input), e);
}
