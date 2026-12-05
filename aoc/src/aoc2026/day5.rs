use aoc::aoc;
use itertools::Itertools;
use rustc_hash::FxHashSet;
use std::{collections::VecDeque, iter::repeat_n};

#[derive(Debug, PartialEq, Eq, Hash)]
enum Ops {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Octal,
    Backspace,
}

impl Ops {
    fn op(&self, x: u64) -> u64 {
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
    let input = vec![
        Ops::Multiply(5),
        Ops::Octal,
        Ops::Append(7),
        Ops::Replace(0, 9),
        Ops::Backspace,
        Ops::Append(8),
        Ops::Replace(1, 9),
        Ops::Divide(3),
        Ops::Multiply(6),
    ];

    // Part I
    let mut reachable = FxHashSet::default();
    for combo in (1..=3).flat_map(|k| repeat_n(input.iter(), k).multi_cartesian_product()) {
        let x = combo.iter().fold(0, |x, op| op.op(x));
        reachable.insert(x);
    }

    println!("{}", reachable.iter().sum::<u64>());

    // Part II
    let mut reachable = FxHashSet::default();
    let mut queue = VecDeque::from_iter([0]);

    while let Some(x) = queue.pop_front() {
        if !reachable.insert(x) {
            continue;
        }

        for op in &input {
            let y = op.op(x);
            if y > 9999 {
                queue.push_back(x);
            } else {
                queue.push_back(y);
            }
        }
    }

    println!("{}", reachable.iter().sum::<u64>());
}
