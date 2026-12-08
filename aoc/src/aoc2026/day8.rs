use aoc::aoc;

fn naive_password(seed: &str, start: usize, length: usize) -> String {
    let mut out = seed.to_owned();
    let mut n = 1;

    while out.len() < start - 1 + length {
        let chunk: String = out[n - 1..2 * n - 1].chars().rev().collect();
        out.push_str(&chunk);
        n += 1;
    }

    out[start - 1..start - 1 + length].to_string()
}

#[aoc(2026, 8)]
pub fn main() {
    let seed = "bvkfpthd";
    let start = 1392;
    let length = 16;
    // let seed = "abcde";
    // let start = 60;
    // let length = 8;

    // Part I
    println!("{}", naive_password(seed, start, length));
}
