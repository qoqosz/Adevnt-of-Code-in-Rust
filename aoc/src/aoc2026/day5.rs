use aoc::aoc;
use itertools::Itertools;
use rustc_hash::FxHashSet;
use std::{collections::VecDeque, iter::repeat_n};

enum Op {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace { from: u64, to: u64 },
    Octal,
    Backspace,
}

impl Op {
    fn apply(&self, n: u64) -> u64 {
        match self {
            Self::Append(d) => 10 * n + d,
            Self::Multiply(m) => n * m,
            Self::Divide(d) => n / d,
            Self::Replace { from, to } => n
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .unwrap(),
            Self::Octal => format!("{n:o}").parse().unwrap(),
            Self::Backspace => n / 10,
        }
    }
}

#[aoc(2026, 5)]
pub fn main() {
    let input = [
        Op::Multiply(5),
        Op::Octal,
        Op::Append(7),
        Op::Replace { from: 0, to: 9 },
        Op::Backspace,
        Op::Append(8),
        Op::Replace { from: 1, to: 9 },
        Op::Divide(3),
        Op::Multiply(6),
    ];

    // Part I
    let total = (1..=3)
        .flat_map(|k| repeat_n(input.iter(), k).multi_cartesian_product())
        .map(|comb| comb.iter().fold(0, |x, op| op.apply(x)))
        .unique()
        .sum::<u64>();

    println!("{}", total);

    // Part II
    let mut visited = FxHashSet::default();
    let mut queue = VecDeque::from_iter([0]);

    while let Some(x) = queue.pop_front() {
        if !visited.insert(x) {
            continue;
        }

        for op in &input {
            let y = op.apply(x);
            if y < 10000 {
                queue.push_back(y);
            }
        }
    }

    println!("{}", visited.iter().sum::<u64>());
}
