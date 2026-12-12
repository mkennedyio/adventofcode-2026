//! Advent of Code 2026: every puzzle behind one entry point.
//!
//! * `util`: helpers shared between days (grids, fractions, parsing, hashing).
//! * `days`: one module per day with `part1` and `part2`.
//! * `cli`: argument parsing for the `aoc26` binary.

pub mod cli;
pub mod days;
pub mod util;

use util::Result;

/// Runs one puzzle on the given input text and returns its answer.
pub fn run(day: u8, puzzle: u8, input: &str) -> Result<String> {
    match days::solver(day, puzzle) {
        Some(solve) => solve(input),
        None => Err(format!("no solution for day {day} puzzle {puzzle}").into()),
    }
}
