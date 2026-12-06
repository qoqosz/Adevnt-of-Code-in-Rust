use aoc::{aoc, aoc_input};
use rustc_hash::{FxHashMap, FxHashSet};

#[derive(Debug)]
struct Graph {
    nodes: FxHashSet<i16>,
    adj: FxHashMap<i16, FxHashSet<i16>>,
}

impl Graph {
    fn new() -> Self {
        Self {
            nodes: FxHashSet::default(),
            adj: FxHashMap::default(),
        }
    }

    fn add(&mut self, u: i16, v: i16) {
        self.nodes.insert(u);
        self.nodes.insert(v);
        self.adj.entry(u).or_insert(FxHashSet::default()).insert(v);
        self.adj.entry(v).or_insert(FxHashSet::default()).insert(u);
    }

    fn add_line<I>(&mut self, u: i16, vs: I)
    where
        I: IntoIterator<Item = i16>,
    {
        for v in vs {
            self.add(u, v)
        }
    }

    fn remove(&mut self, u: &i16) {
        self.nodes.remove(u);
        self.adj.remove(u);

        for (_, vs) in self.adj.iter_mut() {
            vs.remove(u);
        }
    }

    fn degree(&self, u: &i16) -> Option<usize> {
        self.adj.get(u).map(|x| x.len())
    }

    fn border_nodes(&self) -> Vec<i16> {
        self.nodes
            .iter()
            .filter_map(|u| match self.degree(u) {
                Some(4) => None,
                _ => Some(*u),
            })
            .collect()
    }

    fn dist(&self, u: &i16, v: &i16) -> Option<usize> {
        let mut seen = FxHashSet::default();
        let mut queue = FxHashSet::from_iter([*u]);
        let mut n = 1;

        while !queue.is_empty() {
            let mut next_queue = FxHashSet::default();

            for q in &queue {
                if !seen.insert(*q) {
                    continue;
                }

                let adj = self.adj[q].clone();

                for p in adj {
                    next_queue.insert(p);
                }
            }

            if next_queue.contains(v) {
                return Some(n);
            }

            queue = next_queue;
            n += 1;
        }

        None
    }

    fn dist_map(&self, u: &i16) -> FxHashMap<i16, i16> {
        let mut seen = FxHashSet::default();
        let mut dist = FxHashMap::default();
        let mut queue = FxHashSet::from_iter([*u]);
        let mut n = 0;

        while !queue.is_empty() {
            let mut next_queue = FxHashSet::default();

            for q in &queue {
                if !seen.insert(*q) {
                    continue;
                }
                dist.insert(*q, n);

                let adj = self.adj[q].clone();

                for p in adj {
                    next_queue.insert(p);
                }
            }

            queue = next_queue;
            n += 1;
        }

        dist
    }
}

impl<S: AsRef<str>> From<S> for Graph {
    fn from(value: S) -> Self {
        let mut g = Self::new();

        let iter = value.as_ref().lines().map(|line| {
            let (left, right) = line.split_once('-').unwrap();
            let left: i16 = left.parse().unwrap();
            let right: FxHashSet<i16> = right.split(',').flat_map(|x| x.parse()).collect();
            (left, right)
        });

        for (u, vs) in iter {
            g.add_line(u, vs);
        }

        g
    }
}

#[aoc(2026, 6)]
pub fn main() {
    let data = aoc_input!(2026, 6).unwrap();
    let mut graph = Graph::from(&data);

    // Part I
    while graph.nodes.len() > 1 {
        for u in &graph.border_nodes() {
            graph.remove(u);
        }
    }

    println!("{}", graph.nodes.iter().next().unwrap());

    // Part II
    let graph = Graph::from(&data);
    let corners: Vec<i16> = graph
        .nodes
        .iter()
        .filter(|n| graph.degree(n) == Some(2))
        .copied()
        .collect();
    // Choose 2 corners on one side
    let c0 = corners[0];
    let c1 = corners[1..]
        .iter()
        .map(|n| (*n, graph.dist(&c0, n).unwrap()))
        .min_by_key(|(_, d)| *d)
        .unwrap()
        .0;
    // Build 2 distance maps from each corner
    let d0 = graph.dist_map(&c0);
    let d1 = graph.dist_map(&c1);
    // Grid size - 1
    let w = graph.dist(&c0, &c1).unwrap() as i16;

    let mut coords = graph
        .nodes
        .iter()
        .map(|n| {
            // d0[n] = x + y
            // d1[n] = (w - x) + y
            // x = (d0[n] - d1[n] + w) / 2
            // y = d0[n] - x
            let (d0_n, d1_n) = (d0[n], d1[n]);
            let x = (d0_n - d1_n + w) / 2;
            let y = d0_n - x;
            (*n, (x, y))
        })
        .collect::<FxHashMap<_, _>>();

    // Center coords at light 1
    let (x1, y1) = coords[&1];
    for (_, (x, y)) in coords.iter_mut() {
        *x = *x - x1;
        *y = *y - y1;
    }

    // Relative coordinates of points 2 and 3 from 1
    let rel_2 = (29 - 47, 59 - 30);
    let rel_3 = (56 - 47, 35 - 30);

    // There are 8 possible orientations of the grid
    fn f(i: i16, p: (i16, i16)) -> (i16, i16) {
        let (x, y) = p;
        match i {
            0 => (x, y),
            1 => (-x, y),
            2 => (x, -y),
            3 => (-x, -y),
            4 => (y, x),
            5 => (-y, x),
            6 => (y, -x),
            7 => (-y, -x),
            _ => unreachable!(),
        }
    }

    let (p2, p3) = (coords[&2], coords[&3]);

    // Find the right orientation
    for i in 0..8 {
        if f(i, p2) == rel_2 && f(i, p3) == rel_3 {
            let (x, y) = f(i, coords[&2026]);

            println!("{},{}", 47 + x, 30 + y);
            break;
        }
    }
}
