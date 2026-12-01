//! Day 1: Dusty Shed
//! https://adventofcode.com/2026/day/1

use std::cmp::Reverse;

pub fn part_one(input: &str) -> Option<u64> {
    let mut counts = [0u64; 1000];

    for line in input.lines() {
        counts[line.parse::<usize>().unwrap()] += 1;
    }

    let mut ids: Vec<u64> = (0..1000).collect();

    ids.sort_by_key(|&id| Reverse(counts[id as usize]));

    Some(ids[..3].iter().product())
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut counts = [0u64; 1000];

    for line in input.lines() {
        counts[line.parse::<usize>().unwrap()] += 1;
    }

    let mut ids: Vec<u64> = (0..1000).filter(|&id| counts[id as usize] > 0).collect();

    ids.sort_by_key(|&id| counts[id as usize]);

    Some(ids[..3].iter().product())
}

// ── Runner ───────────────────────────────────────────────────────────────────
// The same every day: `main` runs both parts on data/inputs/01.txt, and the
// tests check them on the example. The writeup's full listing stops here.

fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/data/inputs/01.txt");
    let input = std::fs::read_to_string(path).unwrap_or_default();
    if input.trim().is_empty() {
        eprintln!("No input: save https://adventofcode.com/2026/day/1/input to data/inputs/01.txt");
        std::process::exit(1);
    }

    let start = std::time::Instant::now();
    let one = part_one(&input);
    report(1, start.elapsed(), one);

    let start = std::time::Instant::now();
    let two = part_two(&input);
    report(2, start.elapsed(), two);
}

/// Prints `part 1 (2314131 ns): 12345`, the line `cargo solve` reads.
fn report(part: u8, time: std::time::Duration, answer: Option<impl std::fmt::Display>) {
    match answer {
        Some(answer) => println!("part {part} ({} ns): {answer}", time.as_nanos()),
        None => println!("part {part} ({} ns)", time.as_nanos()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Swap each `None` for `Some(<the answer the puzzle gives for the example>)`.

    #[test]
    fn part_one_example() {
        assert_eq!(part_one(&example(1)), Some(186276));
    }

    #[test]
    fn part_two_example() {
        assert_eq!(part_two(&example(2)), Some(193050));
    }

    /// data/examples/01-2.txt for part two if it has its own example,
    /// otherwise data/examples/01.txt.
    fn example(part: u8) -> String {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/data/examples");
        std::fs::read_to_string(format!("{dir}/01-{part}.txt"))
            .or_else(|_| std::fs::read_to_string(format!("{dir}/01.txt")))
            .expect("save the example to data/examples/01.txt")
    }
}
