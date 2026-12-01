use aoc26::bench;

fn main() {
    bench("p1", part1, include_str!("../../inputs/d1.txt"));
    bench("p2", part2, include_str!("../../inputs/d1.txt"));
}

pub fn part1(input: &str) -> i64 {
    solve(input, |a, b| a > b, (0, 0))
}

pub fn part2(input: &str) -> i64 {
    solve(input, |a, b| a < b, (0, i32::MAX))
}

fn parse(input: &str) -> impl Iterator<Item = i32> + '_ {
    let input = input.as_bytes();

    let (chunks, rem) = input.as_chunks::<4>();
    debug_assert!(rem.is_empty());

    chunks
        .iter()
        .map(|[a, b, c, _]| (a - b'0') as i32 * 100 + (b - b'0') as i32 * 10 + (c - b'0') as i32)
}

fn solve(input: &str, comparator: impl Fn(i32, i32) -> bool, default: (i64, i32)) -> i64 {
    let mut freq: [i32; 1000] = [0; 1000];

    for num in parse(input) {
        freq[num as usize] += 1;
    }

    let mut k = [default; 3];

    for (num, &count) in freq.iter().enumerate().filter(|&(_, &count)| count > 0) {
        if let Some(pos) = k.iter().position(|&(_, c)| comparator(count, c)) {
            k[pos..].rotate_right(1);
            k[pos] = (num as i64, count);
        }
    }

    k.iter().map(|&(num, _)| i64::from(num)).product()
}
