use aoc::{aoc, aoc_input};
use rustc_hash::FxHashMap;

#[derive(Debug)]
enum Instruction {
    At { x: i32, y: i32 },
    From { dx: i32, dy: i32, from: String },
    Between(String, String),
}

impl From<&str> for Instruction {
    fn from(value: &str) -> Self {
        let words: Vec<&str> = value.split_whitespace().collect();

        if value.contains("is at") {
            let (x, y) = words[3].split_once(',').unwrap();
            let x: i32 = x.parse().unwrap();
            let y: i32 = y.parse().unwrap();
            return Self::At { x, y };
        }
        if value.contains("is between") {
            return Self::Between(words[3].to_string(), words[5].to_string());
        }
        if value.contains("from") {
            let (dx, dy) = words[2].split_once(',').unwrap();
            let (dx, dy): (i32, i32) = (dx.parse().unwrap(), dy.parse().unwrap());
            return Self::From {
                dx,
                dy,
                from: words[4].to_string(),
            };
        }
        unreachable!();
    }
}

fn find(location: &str, instructions: &FxHashMap<String, Instruction>) -> (i32, i32) {
    fn inner(
        location: &String,
        instructions: &FxHashMap<String, Instruction>,
        cache: &mut FxHashMap<String, (i32, i32)>,
    ) -> (i32, i32) {
        if let Some(pos) = cache.get(location) {
            return *pos;
        }

        let pos = match instructions.get(location) {
            Some(Instruction::At { x, y }) => (*x, *y),
            Some(Instruction::From { dx, dy, from }) => {
                let pos = inner(from, instructions, cache);
                (pos.0 + dx, pos.1 + dy)
            }
            Some(Instruction::Between(a, b)) => {
                let pos_a = inner(a, instructions, cache);
                let pos_b = inner(b, instructions, cache);
                ((pos_a.0 + pos_b.0) / 2, (pos_a.1 + pos_b.1) / 2)
            }
            None => {
                println!("Unknown location: {}", location);
                panic!();
            }
        };

        cache.insert(location.clone(), pos);
        pos
    }

    let mut cache = FxHashMap::default();
    let location = location.to_string();

    inner(&location, instructions, &mut cache)
}

#[aoc(2026, 7)]
pub fn main() {
    let data = aoc_input!(2026, 7).unwrap();
    let instructions = data
        .trim()
        .lines()
        .map(|line| {
            let (key, _) = line.split_once(' ').unwrap();
            let instruction = Instruction::from(line);
            (key.to_string(), instruction)
        })
        .collect::<FxHashMap<_, _>>();

    // Part I
    let pos = find("SHOVEL", &instructions);
    println!("{},{}", pos.0, pos.1);
}
