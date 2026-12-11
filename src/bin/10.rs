//! Day 10: Icy Expanse
//! https://adventofcode.com/2026/day/10

use std::collections::VecDeque;

use crate::Tile::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Crystal,
    Path,
    Shelter,
}

#[derive(Debug, Clone, Copy)]
struct Position {
    x: usize,
    y: usize,
}

impl Position {
    fn new(x: usize, y: usize) -> Self {
        Position { x, y }
    }
}

#[derive(Debug, Clone, Copy)]
struct Square {
    tile: Tile,
    position: Position,
}

#[derive(Debug, Clone)]
struct Map {
    tiles: Vec<Vec<Square>>,
    size: (usize, usize),
    robots: Vec<Position>,
}

fn parse_input(input: &str) -> Vec<Map> {
    let mut maps: Vec<Map> = Vec::new();

    for input_map in input.split("\n\n") {
        let mut map = Map {
            tiles: Vec::new(),
            size: (0, 0),
            robots: Vec::new(),
        };
        for (y, line) in input_map.lines().enumerate() {
            let mut row = Vec::new();

            for (x, c) in line.chars().enumerate() {
                let pos = Position::new(x, y);
                row.push(Square {
                    tile: match c {
                        '.' => Path,
                        'S' => Shelter,
                        '#' => Crystal,
                        '@' => {
                            map.robots.push(pos);
                            Path
                        }
                        _ => panic!("Tile not found"),
                    },
                    position: pos,
                });

                map.size.0 += 1;
            }

            map.tiles.push(row);
            map.size.1 += 1;
        }
        maps.push(map);
    }

    maps
}

fn solve_map(map: &Map) -> u64 {
    map.robots.iter().map(|r| solve_robot(map, r)).sum()
}

fn solve_robot(map: &Map, start: &Position) -> u64 {
    let mut to_explore: VecDeque<(Position, u64)> = VecDeque::from([(*start, 0)]);
    let mut explored = vec![vec![false; map.tiles[0].len()]; map.tiles.len()];
    explored[start.y][start.x] = true;

    while let Some((exploring, steps)) = to_explore.pop_front() {
        if map.tiles[exploring.y][exploring.x].tile == Shelter {
            return steps;
        }

        let neighbours = [
            Position::new(exploring.x + 1, exploring.y),
            Position::new(exploring.x - 1, exploring.y),
            Position::new(exploring.x, exploring.y + 1),
            Position::new(exploring.x, exploring.y - 1),
        ];
        for next in neighbours {
            if map.tiles[next.y][next.x].tile != Crystal && !explored[next.y][next.x] {
                explored[next.y][next.x] = true;
                to_explore.push_back((next, steps + 1));
            }
        }
    }

    panic!("robot at {start:?} can't reach a shelter")
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(
        parse_input(input)
            .iter()
            .fold(1, |acc, map| acc * solve_map(map)),
    )
}

pub fn part_two(_input: &str) -> Option<u64> {
    None
}

// ── Runner ───────────────────────────────────────────────────────────────────
// The same every day: `main` runs both parts on data/inputs/10.txt, and the
// tests check them on the example. The writeup's full listing stops here.

fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/data/inputs/10.txt");
    let input = std::fs::read_to_string(path).unwrap_or_default();
    if input.trim().is_empty() {
        eprintln!(
            "No input: save https://adventofcode.com/2026/day/10/input to data/inputs/10.txt"
        );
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
        assert_eq!(part_one(&example(1)), Some(48384));
    }

    #[test]
    fn part_two_example() {
        assert_eq!(part_two(&example(2)), None);
    }

    /// data/examples/10-2.txt for part two if it has its own example,
    /// otherwise data/examples/10.txt.
    fn example(part: u8) -> String {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/data/examples");
        std::fs::read_to_string(format!("{dir}/10-{part}.txt"))
            .or_else(|_| std::fs::read_to_string(format!("{dir}/10.txt")))
            .expect("save the example to data/examples/10.txt")
    }
}
