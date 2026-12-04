use aoc::{aoc, aoc_input};

/// Check if two barcode slices are equal.
fn is_equal(left: &[u8], right: &[u8]) -> bool {
    let n = left.len().min(right.len());

    for i in 0..n {
        let (x, y) = (left[i], right[i]);

        if x == b'?' || y == b'?' {
            continue;
        }
        if x != y {
            return false;
        }
    }

    true
}

/// Given `left` and `right` are equal, fill any `b'?'` with a color if available.
fn fill(left: &[u8], right: &[u8]) -> Vec<u8> {
    let mut out = vec![];
    let n = left.len().min(right.len());

    for i in 0..n {
        let (x, y) = (left[i], right[i]);

        let ch = match (x, y) {
            (b'?', b'?') => b'?',
            (_, b'?') => x,
            (b'?', _) => y,
            _ => x,
        };

        out.push(ch);
    }

    out
}

/// Reprint the barcode with the fewest instructions and return the number.
fn reprint(barcode: &[u8]) -> usize {
    let n = barcode.len();

    'outer: for i in 1..=n {
        let mut iter = barcode.chunks(i);
        let mut left = iter.next().unwrap().to_vec();

        for right in iter {
            if !is_equal(&left, right) {
                continue 'outer;
            }
            left = fill(&left, &right);
        }

        return i;
    }

    n
}

#[aoc(2026, 4)]
pub fn main() {
    let data = aoc_input!(2026, 4).unwrap();
    let barcodes = data.trim().lines().collect::<Vec<_>>();

    // Part I
    let total = barcodes
        .iter()
        .map(|barcode| reprint(barcode.as_bytes()))
        .sum::<usize>();
    println!("{total}");

    // Part II
    let giant = barcodes.concat();
    println!("{}", reprint(giant.as_bytes()));
}
