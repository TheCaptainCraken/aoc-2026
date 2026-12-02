//! Day 2: Fulminating Farmland
//! https://adventofcode.com/2026/day/2

use crate::Color::{Blue, Green, Orange, Red, Violet, Yellow};

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl From<char> for Color {
    fn from(value: char) -> Self {
        match value {
            'r' => Red,
            'o' => Orange,
            'y' => Yellow,
            'g' => Green,
            'b' => Blue,
            'v' => Violet,
            _ => panic!("NOT IMPLEMENTED!"),
        }
    }
}

impl Color {
    fn distance(&self, to: &Color) -> u64 {
        let (a, b) = (self.to_owned() as u64, to.to_owned() as u64);
        if b > a { b - a } else { 6 - a + b }
    }
}

const ORDER: [Color; 6] = [Red, Violet, Blue, Green, Yellow, Orange];

pub fn part_one(input: &str) -> Option<u64> {
    let (distance, _) = input
        .chars()
        .map(Color::from)
        .fold((0u64, Red), |(distance, from), to| {
            (distance + from.distance(&to), to)
        });

    Some(distance)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut counts = [0u64; 6];

    for c in input.chars() {
        counts[Color::from(c) as usize] += 1;
    }

    let (distance, _) = ORDER
        .iter()
        .filter(|&&c| counts[c as usize] > 0)
        .fold((0u64, Red), |(distance, from), &to| {
            // First step reaches `to`; every repeat after is a full lap of 6.
            let repeats = counts[to as usize] - 1;
            (distance + from.distance(&to) + repeats * 6, to)
        });

    Some(distance)
}

// ── Runner ───────────────────────────────────────────────────────────────────
// The same every day: `main` runs both parts on data/inputs/02.txt, and the
// tests check them on the example. The writeup's full listing stops here.

fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/data/inputs/02.txt");
    let input = std::fs::read_to_string(path).unwrap_or_default();
    if input.trim().is_empty() {
        eprintln!("No input: save https://adventofcode.com/2026/day/2/input to data/inputs/02.txt");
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
        assert_eq!(part_one(&example(1)), Some(16));
    }

    #[test]
    fn part_two_example() {
        assert_eq!(part_two(&example(2)), Some(25));
    }

    /// data/examples/02-2.txt for part two if it has its own example,
    /// otherwise data/examples/02.txt.
    fn example(part: u8) -> String {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/data/examples");
        std::fs::read_to_string(format!("{dir}/02-{part}.txt"))
            .or_else(|_| std::fs::read_to_string(format!("{dir}/02.txt")))
            .expect("save the example to data/examples/02.txt")
    }
}
