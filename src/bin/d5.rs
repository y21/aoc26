use std::collections::HashSet;

use aoc26::bench;

fn main() {
    bench("p1", part1, include_str!("../../inputs/d5.txt").trim());
    bench("p2", part2, include_str!("../../inputs/d5.txt").trim());
}

#[derive(Debug, Copy, Clone)]
enum Button {
    Number(i64),
    Mul(i64),
    Div(i64),
    Replace(i64, i64),
    Octal,
    Bksp,
}

impl Button {
    pub fn apply(self, num: i64) -> i64 {
        match self {
            Button::Number(n) => {
                if num == 0 {
                    n
                } else {
                    //    48
                    //    923
                    // => 48923
                    // lhs * (10^(digits_of_rhs)) + rhs => 48 * (10^(3)) + 923 = 48923

                    num * i64::pow(10, n.ilog10() + 1) + n
                }
            }
            Button::Mul(rhs) => num * rhs,
            Button::Div(rhs) => num / rhs,
            Button::Replace(from, to) => {
                let mut num = num;
                let mut tenths = 0;
                let mut new = 0;
                loop {
                    let digit = num % 10;
                    let digit = if digit == from { to } else { digit };
                    new = digit * 10i64.pow(tenths) + new;

                    tenths += 1;
                    num /= 10;
                    if num == 0 {
                        break;
                    }
                }

                new
            }
            Button::Octal => {
                let mut num = num;
                let mut new = 0;
                let mut tenths = 0;
                loop {
                    new = new + (num % 8) * 10i64.pow(tenths);
                    num /= 8;
                    tenths += 1;
                    if num == 0 {
                        break;
                    }
                }

                new
            }
            Button::Bksp => num / 10,
        }
    }
}

fn parse(input: &str) -> Vec<Button> {
    input
        .split(' ')
        .map(|btn| {
            let btn = btn.strip_prefix("[").unwrap().strip_suffix("]").unwrap();

            if let Some(mul) = btn.strip_prefix("*") {
                Button::Mul(mul.parse().unwrap())
            } else if let Some(div) = btn.strip_prefix("/") {
                Button::Div(div.parse().unwrap())
            } else if btn == "oct" {
                Button::Octal
            } else if btn == "bksp" {
                Button::Bksp
            } else if let Some((from, to)) = btn.split_once("->") {
                Button::Replace(from.parse().unwrap(), to.parse().unwrap())
            } else {
                Button::Number(btn.parse().unwrap())
            }
        })
        .collect::<Vec<_>>()
}

fn part1(input: &str) -> i64 {
    fn rec(results: &mut HashSet<i64>, num: i64, presses: i64, buttons: &[Button]) {
        results.insert(num);

        if presses < 3 {
            for button in buttons {
                let num_with_btn = button.apply(num);
                rec(results, num_with_btn, presses + 1, buttons);
            }
        }
    }

    let buttons = parse(input);

    let mut res = HashSet::default();
    rec(&mut res, 0, 0, &buttons);

    res.iter().copied().sum::<i64>()
}

fn part2(input: &str) -> i64 {
    fn rec(results: &mut HashSet<i64>, num: i64, buttons: &[Button]) {
        if num > 9999 {
            return;
        }

        if !results.insert(num) {
            return;
        }

        for button in buttons {
            let num_with_btn = button.apply(num);
            rec(results, num_with_btn, buttons);
        }
    }

    let buttons = parse(input);
    let mut results = HashSet::new();
    rec(&mut results, 0, &buttons);
    results.iter().copied().sum::<i64>()
}
