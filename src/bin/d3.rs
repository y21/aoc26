use std::collections::HashSet;

use aoc26::bench;

fn main() {
    bench("p1", part1, include_str!("../../inputs/d3.txt").trim());
    bench("p2", part2, include_str!("../../inputs/d3.txt").trim());
}
fn part1(input: &str) -> i64 {
    let mut coords = HashSet::new();
    let mut squares_found = 0;

    for (li, line) in input.lines().enumerate() {
        for (i, c) in line.bytes().enumerate() {
            for (i2, c2) in (i + 1..).zip(line[i + 1..].bytes()) {
                if c == b'#' && c2 == b'#' {
                    coords.insert((li, i, i2));
                    if let Some(expected_li) = usize::checked_sub(li, i2 - i) {
                        if coords.contains(&(expected_li, i, i2)) {
                            squares_found += 1;
                        }
                    }
                }
            }
        }
    }

    squares_found
}

fn part2(input: &str) -> i64 {
    let mut points = HashSet::new();
    let mut squares = 0;

    for (y, line) in input.lines().enumerate() {
        for (x, c) in line.bytes().enumerate() {
            if c == b'#' {
                for &(y2, x2) in &points {
                    debug_assert!(y2 <= y);

                    let yd = y2 as isize - y as isize;
                    let xd = x2 as isize - x as isize;

                    let ry = -xd;
                    let rx = yd;
                    let exists1 =
                        points.contains(&(y.wrapping_add_signed(ry), x.wrapping_add_signed(rx)));
                    let exists2 =
                        points.contains(&(y2.wrapping_add_signed(ry), x2.wrapping_add_signed(rx)));
                    if exists1 && exists2 {
                        squares += 1;
                    }
                }

                points.insert((y, x));
            }
        }
    }

    squares
}
