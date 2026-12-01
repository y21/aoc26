use aoc26::HashMap;

fn main() {
    println!("Part 1: {}", part1(include_str!("../../inputs/d1.txt")));
    println!("Part 2: {}", part2(include_str!("../../inputs/d1.txt")));
}

fn part1(input: &str) -> i64 {
    solve(input, |a, b| a > b, (0, 0))
}

fn part2(input: &str) -> i64 {
    solve(input, |a, b| a < b, (0, i32::MAX))
}

fn solve(input: &str, comparator: impl Fn(i32, i32) -> bool, default: (i64, i32)) -> i64 {
    let nums = input
        .trim()
        .lines()
        .map(|line| line.parse::<i64>().unwrap());

    let mut counts: HashMap<i64, i32> = HashMap::new();

    for num in nums {
        *counts.entry(num).or_default() += 1;
    }

    let mut k = [default; 3];

    for (num, count) in counts {
        if let Some(pos) = k.iter().position(|&(_, c)| comparator(count, c)) {
            k[pos..].rotate_right(1);
            k[pos] = (num, count);
        }
    }

    k.iter().map(|&(num, _)| i64::from(num)).product()
}
