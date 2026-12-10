use aoc::{aoc, aoc_input};
use rustc_hash::{FxHashMap, FxHashSet};
use std::collections::VecDeque;

type Pos = (i16, i16);
type Grid = FxHashMap<Pos, u8>;

fn parse(data: &str) -> Grid {
    data.trim()
        .lines()
        .enumerate()
        .flat_map(|(i, line)| {
            line.as_bytes()
                .iter()
                .enumerate()
                .map(move |(j, ch)| ((i as i16, j as i16), *ch))
        })
        .collect()
}

fn find_shelter(start: Pos, grid: &Grid) -> Option<usize> {
    let mut queue = VecDeque::new();
    queue.push_back((start, 0));
    let mut visited = FxHashSet::default();

    while let Some((p, dist)) = queue.pop_front() {
        if !visited.insert(p) {
            continue;
        }
        if grid[&p] == b'S' {
            return Some(dist);
        }
        if grid[&p] == b'#' {
            continue;
        }

        queue.push_back(((p.0 + 1, p.1), dist + 1));
        queue.push_back(((p.0 - 1, p.1), dist + 1));
        queue.push_back(((p.0, p.1 + 1), dist + 1));
        queue.push_back(((p.0, p.1 - 1), dist + 1));
    }

    None
}

fn find_shelter_vec(start: Vec<Pos>, grid: &Grid) -> Option<usize> {
    let mut queue = VecDeque::new();
    queue.push_back((start, 0));
    let mut visited = FxHashSet::default();

    while let Some((p, dist)) = queue.pop_front() {
        if !visited.insert(p.clone()) {
            continue;
        }
        if p.iter().all(|x| grid[x] == b'S') {
            return Some(dist);
        }

        // (+1, 0)
        let q = p
            .iter()
            .map(|x| {
                let y = (x.0 + 1, x.1);
                match grid[&y] {
                    b'#' => *x,
                    _ => y,
                }
            })
            .collect();
        queue.push_back((q, dist + 1));
        // (-1, 0)
        let q = p
            .iter()
            .map(|x| {
                let y = (x.0 - 1, x.1);
                match grid[&y] {
                    b'#' => *x,
                    _ => y,
                }
            })
            .collect();
        queue.push_back((q, dist + 1));
        // (0, +1)
        let q = p
            .iter()
            .map(|x| {
                let y = (x.0, x.1 + 1);
                match grid[&y] {
                    b'#' => *x,
                    _ => y,
                }
            })
            .collect();
        queue.push_back((q, dist + 1));
        // (0, -1)
        let q = p
            .iter()
            .map(|x| {
                let y = (x.0, x.1 - 1);
                match grid[&y] {
                    b'#' => *x,
                    _ => y,
                }
            })
            .collect();
        queue.push_back((q, dist + 1));
    }

    None
}

fn find_all(ch: u8, grid: &Grid) -> impl Iterator<Item = Pos> {
    grid.iter().filter(move |(_, v)| **v == ch).map(|(k, _)| *k)
}

#[aoc(2026, 10)]
pub fn main() {
    let data = aoc_input!(2026, 10).unwrap();
    let grids = data.split("\n\n").map(parse).collect::<Vec<_>>();

    // Part I
    let ans: usize = grids
        .iter()
        .map(|grid| {
            let robots = find_all(b'@', &grid);
            robots.flat_map(|r| find_shelter(r, &grid)).sum::<usize>()
        })
        .product();
    println!("{ans}");

    // Part II
    let ans: usize = grids
        .iter()
        .flat_map(|grid| {
            let robots = find_all(b'@', grid).collect::<Vec<_>>();
            find_shelter_vec(robots, grid)
        })
        .product();
    println!("{ans}");
}
