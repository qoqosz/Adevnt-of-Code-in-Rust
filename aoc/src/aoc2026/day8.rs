use aoc::aoc;

/// Reduce the index to equivalent, smaller one.
fn reduce_once(p: usize, i: usize) -> usize {
    let k = |p, n| p + n * (n + 1) / 2;
    let n = (8 * (i - p) + 1).isqrt() / 2;
    let n = n + usize::from(k(p, n) < i);

    n + k(p, n) - i
}

fn seed_index(p: usize, i: usize) -> usize {
    if i <= p {
        i
    } else {
        seed_index(p, reduce_once(p, i))
    }
}

/// Solve the puzzle's password.
fn password(seed: &str, start: usize, length: usize) -> String {
    let p = seed.len();
    let chars = seed.as_bytes();

    (0..length)
        .map(|i| {
            let idx = seed_index(p, start + i);
            chars[idx - 1] as char
        })
        .collect()
}

#[aoc(2026, 8)]
pub fn main() {
    let seed = "bvkfpthd";
    let start = 1392;
    let length = 16;

    // Part I
    println!("{}", password(seed, start, length));

    // Part II
    println!("{}", password(seed, 100_000_000_000_000 + start, length));
}
