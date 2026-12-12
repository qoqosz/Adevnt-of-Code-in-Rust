use aoc::{aoc, aoc_input};

#[derive(Debug)]
enum Condition {
    LessThan(i64),
    GreaterThan(i64),
}

impl Condition {
    fn holds(&self, acc: i64) -> bool {
        match *self {
            Self::LessThan(limit) => acc < limit,
            Self::GreaterThan(limit) => acc > limit,
        }
    }
}

impl From<&str> for Condition {
    fn from(value: &str) -> Self {
        let (op, limit) = value.split_once(' ').unwrap();
        let limit = limit.parse().unwrap();

        match op {
            "<" => Self::LessThan(limit),
            ">" => Self::GreaterThan(limit),
            _ => unreachable!(),
        }
    }
}

#[derive(Debug)]
enum Instruction {
    Add(i64),
    Subtract(i64),
    AddIf { x: i64, cond: Condition },
    SubtractIf { x: i64, cond: Condition },
}

impl Instruction {
    fn apply(&self, acc: i64) -> i64 {
        match *self {
            Self::Add(x) => acc + x,
            Self::Subtract(x) => x - acc,
            Self::AddIf { x, ref cond } if cond.holds(acc) => acc + x,
            Self::SubtractIf { x, ref cond } if cond.holds(acc) => x - acc,
            _ => acc,
        }
    }
}

impl From<&str> for Instruction {
    fn from(value: &str) -> Self {
        let (_, expr) = value.split_once(" = ").unwrap();
        let (expr, cond) = match expr.split_once(" if acc ") {
            Some((expr, cond)) => (expr, Some(Condition::from(cond))),
            None => (expr, None),
        };

        let (x, adds) = if let Some(amount) = expr.strip_prefix("acc + ") {
            (amount.parse().unwrap(), true)
        } else {
            (expr.strip_suffix(" - acc").unwrap().parse().unwrap(), false)
        };

        match (adds, cond) {
            (true, Some(cond)) => Self::AddIf { x, cond },
            (true, None) => Self::Add(x),
            (false, Some(cond)) => Self::SubtractIf { x, cond },
            (false, None) => Self::Subtract(x),
        }
    }
}

fn execute(item_number: i64, instructions: &[Instruction]) -> i64 {
    instructions
        .iter()
        .fold(item_number, |acc, instruction| instruction.apply(acc))
}

#[aoc(2026, 11)]
pub fn main() {
    let data = aoc_input!(2026, 11).unwrap();
    let instructions = data
        .trim()
        .lines()
        .map(Instruction::from)
        .collect::<Vec<_>>();

    // Part I
    println!("{}", execute(2026, &instructions));
}
