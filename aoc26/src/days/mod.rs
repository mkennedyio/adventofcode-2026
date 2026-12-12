//! One module per day. Each exposes `part1` and `part2`, which take the puzzle
//! input as text and return the answer as text.

use crate::util::Result;

pub mod day01;
pub mod day02;
pub mod day03;
pub mod day04;
pub mod day05;
pub mod day06;
pub mod day07;
pub mod day08;
pub mod day09;
pub mod day10;
pub mod day11;
pub mod day12;

/// Signature shared by every puzzle solver.
pub type Solver = fn(&str) -> Result<String>;

/// Days that have solutions, in order.
pub const DAYS: std::ops::RangeInclusive<u8> = 1..=12;

/// The solver for a day and puzzle, if there is one.
pub fn solver(day: u8, puzzle: u8) -> Option<Solver> {
    let (part1, part2): (Solver, Solver) = match day {
        1 => (day01::part1, day01::part2),
        2 => (day02::part1, day02::part2),
        3 => (day03::part1, day03::part2),
        4 => (day04::part1, day04::part2),
        5 => (day05::part1, day05::part2),
        6 => (day06::part1, day06::part2),
        7 => (day07::part1, day07::part2),
        8 => (day08::part1, day08::part2),
        9 => (day09::part1, day09::part2),
        10 => (day10::part1, day10::part2),
        11 => (day11::part1, day11::part2),
        12 => (day12::part1, day12::part2),
        _ => return None,
    };
    match puzzle {
        1 => Some(part1),
        2 => Some(part2),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_day_has_both_puzzles() {
        for day in DAYS {
            assert!(solver(day, 1).is_some(), "day {day} puzzle 1");
            assert!(solver(day, 2).is_some(), "day {day} puzzle 2");
        }
    }

    #[test]
    fn rejects_unknown_days_and_puzzles() {
        assert!(solver(0, 1).is_none());
        assert!(solver(13, 1).is_none());
        assert!(solver(1, 3).is_none());
    }
}
