use aoc::{aoc, aoc_input, counter::Counter};
use itertools::Itertools;

#[aoc(2026, 1)]
pub fn main() {
    let data = aoc_input!(2026, 1).unwrap();
    let counter: Counter<i32> = data.lines().flat_map(|x| x.parse::<i32>()).collect();
    let freq = counter.iter().sorted_by_key(|(_, n)| *n).map(|(id, _)| *id);

    // Part I
    let top3_product: i32 = freq.clone().rev().take(3).product();
    println!("{top3_product}");

    // Part II
    let bottom3_product: i32 = freq.take(3).product();
    println!("{bottom3_product}");
}
