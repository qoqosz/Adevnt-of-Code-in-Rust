use aoc::aoc;
use itertools::Itertools;
use rustc_hash::FxHashSet;
use std::{collections::VecDeque, iter::repeat_n};

enum Op {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Octal,
    Backspace,
}

impl Op {
    fn apply(&self, x: u64) -> u64 {
        match self {
            Self::Append(y) => 10 * x + y,
            Self::Multiply(y) => x * y,
            Self::Divide(y) => x / y,
            Self::Replace(y, z) => x
                .to_string()
                .replace(&y.to_string(), &z.to_string())
                .parse()
                .unwrap(),
            Self::Octal => format!("{x:o}").parse().unwrap(),
            Self::Backspace => x / 10,
        }
    }
}

#[aoc(2026, 5)]
pub fn main() {
    let input = [
        Op::Multiply(5),
        Op::Octal,
        Op::Append(7),
        Op::Replace(0, 9),
        Op::Backspace,
        Op::Append(8),
        Op::Replace(1, 9),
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
