use aoc::{aoc, aoc_input};
use itertools::Itertools;

static PATTERN: &str = "roygbv";

struct Position<'a> {
    pattern: &'a str,
    pos: usize,
    len: usize,
}

impl<'a> Position<'a> {
    fn new(pattern: &'a str) -> Self {
        Self {
            pattern,
            pos: 0,
            len: pattern.len(),
        }
    }

    fn char(&self) -> char {
        self.pattern.as_bytes()[self.pos % self.len] as char
    }
}

impl<'a> Iterator for Position<'a> {
    type Item = char;

    fn next(&mut self) -> Option<Self::Item> {
        self.pos += 1;
        let item = self.char();
        Some(item)
    }
}

fn travel(program: &str) -> usize {
    let mut walker = Position::new(PATTERN);

    for ch in program.chars() {
        while walker.next().unwrap() != ch {}
    }

    walker.pos
}

fn order(ch: &char) -> u8 {
    match *ch {
        'r' => 6,
        'v' => 5,
        'b' => 4,
        'g' => 3,
        'y' => 2,
        'o' => 1,
        _ => 0,
    }
}

#[aoc(2026, 2)]
pub fn main() {
    let data = aoc_input!(2026, 2).unwrap();
    let program = data.trim();

    // Part I
    let dist = travel(program);
    println!("{dist}");

    // Part II
    let program: String = program
        .chars()
        .sorted_unstable_by(|x, y| order(y).cmp(&order(x)))
        .collect();
    let dist = travel(&program);
    println!("{dist}");
}
