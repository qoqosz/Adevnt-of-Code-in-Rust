use aoc::{aoc, aoc_input};
use itertools::Itertools;
use std::cmp::Reverse;

static PATTERN: &str = "roygbv";

/// Robot's position on a waypoints pattern path.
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

    /// Get current waypoint.
    fn char(&self) -> char {
        self.pattern.as_bytes()[self.pos % self.len] as char
    }
}

impl<'a> Iterator for Position<'a> {
    type Item = char;

    /// Next waypoint on a path.
    fn next(&mut self) -> Option<Self::Item> {
        self.pos += 1;
        Some(self.char())
    }
}

/// Move robot through program.
fn travel(program: &str) -> usize {
    let mut walker = Position::new(PATTERN);

    for ch in program.chars() {
        while walker.next().unwrap() != ch {}
    }

    walker.pos
}

/// `char` weights for program ordering in part II.
fn order(ch: char) -> u8 {
    match PATTERN.find(ch) {
        Some(0) => PATTERN.len() as u8,
        Some(x) => x as u8,
        _ => unreachable!(),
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
        .sorted_unstable_by_key(|&ch| Reverse(order(ch)))
        .collect();
    let dist = travel(&program);
    println!("{dist}");
}
