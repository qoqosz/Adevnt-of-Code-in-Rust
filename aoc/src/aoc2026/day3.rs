use aoc::{aoc, aoc_input};
use rustc_hash::FxHashSet;

#[aoc(2026, 3)]
pub fn main() {
    let data = aoc_input!(2026, 3).unwrap();
    let points = data
        .trim()
        .lines()
        .enumerate()
        .flat_map(|(i, line)| {
            line.chars().enumerate().filter_map(move |(j, ch)| {
                if ch == '#' {
                    Some((j as i32, i as i32))
                } else {
                    None
                }
            })
        })
        .collect::<FxHashSet<_>>();

    // Part I
    let mut n_squares = 0;

    for &(x0, y0) in &points {
        // (x0, y0) --- (x1, y0)
        //     |            |
        //     |            |
        //     |            |
        // (x0, y1) --- (x1, y1)
        for &(x1, y1) in &points {
            if x1 <= x0 || y1 <= y0 {
                continue;
            }
            if x1 - x0 != y1 - y0 {
                continue;
            }
            if points.contains(&(x1, y0)) && points.contains(&(x0, y1)) {
                n_squares += 1;
            }
        }
    }

    println!("{n_squares}");

    // Part II
    // Idea:
    // - take (x0, y0)
    // - take another (x1, y1) such that: x1 != x0 and y1 != y0
    // - calculate: (dx, dy) = (x1 - x0, y1 - y0)
    // - check other points:
    //   * (x0 + dy, y0 - dx)
    //   * (x0 + dx + dy, y0 - dx + dy)
    // - divide by 4
    let mut n_squares = 0;

    for &(x0, y0) in &points {
        for &(x1, y1) in &points {
            let (dx, dy) = (x1 - x0, y1 - y0);

            if (dx, dy) != (0, 0)
                && points.contains(&(x0 + dy, y0 - dx))
                && points.contains(&(x0 + dx + dy, y0 - dx + dy))
            {
                n_squares += 1;
            }
        }
    }

    println!("{}", n_squares / 4);
}
