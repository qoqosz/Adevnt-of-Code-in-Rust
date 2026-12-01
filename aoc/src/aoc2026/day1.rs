use aoc::{aoc, aoc_input, counter::Counter};
use itertools::Itertools;

#[aoc(2026, 1)]
pub fn main() {
    let data = aoc_input!(2026, 1).unwrap();
    let counter: Counter<i32> = data.lines().flat_map(|x| x.parse::<i32>()).collect();
    let freq = counter.iter().sorted_by_key(|x| x.1).map(|x| x.0);

    // Part I
    let most_common: i32 = freq.clone().rev().take(3).product();
    println!("{most_common}");

    // Part II
    let least_common: i32 = freq.take(3).product();
    println!("{least_common}");
}
