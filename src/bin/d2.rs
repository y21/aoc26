use std::cmp::Ordering;

use aoc26::bench;

fn main() {
    bench("p1", part1, include_str!("../../inputs/d2.txt").trim());
    bench("p2", part2, include_str!("../../inputs/d2.txt").trim());
}

fn dist(from: i64, to: i64) -> i64 {
    match from.cmp(&to) {
        Ordering::Less => to - from,
        Ordering::Equal => 6,
        Ordering::Greater => 6 - from + to,
    }
}

fn part1(input: &str) -> i64 {
    let mut current = 0;
    let mut steps = 0;

    for c in input.bytes() {
        let v = match c {
            b'r' => 0,
            b'o' => 1,
            b'y' => 2,
            b'g' => 3,
            b'b' => 4,
            b'v' => 5,
            _ => unreachable!(),
        };
        steps += dist(current, v);
        current = v;
    }
    steps
}

fn part2(input: &str) -> i64 {
    let mut rs = 0;
    let mut os = 0;
    let mut ys = 0;
    let mut gs = 0;
    let mut bs = 0;
    let mut vs = 0;

    for c in input.bytes() {
        match c {
            b'r' => rs += 1,
            b'o' => os += 1,
            b'y' => ys += 1,
            b'g' => gs += 1,
            b'b' => bs += 1,
            b'v' => vs += 1,
            _ => unreachable!(),
        }
    }

    let mut count = rs * 6;
    let mut now = 0;
    for (i, c) in [(5, vs), (4, bs), (3, gs), (2, ys), (1, os)] {
        if c > 0 {
            count += dist(now, i) + (c - 1) * 6;
            now = i;
        }
    }
    count
}
