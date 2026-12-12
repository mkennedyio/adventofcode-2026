//! Day 5: a calculator with unusual buttons, starting from 0.
//! Puzzle 1 lists the values reachable in at most 3 presses; puzzle 2 allows
//! any number of presses on a 4-digit display.

use crate::util::Result;
use std::collections::HashSet;

const MAX_PRESSES: usize = 3;
/// Largest number the 4-digit display can show.
const DISPLAY_MAX: u64 = 9999;

#[derive(Debug)]
enum Button {
    Digits(String),
    Multiply(u64),
    Divide(u64),
    Replace(String, String),
    Octal,
    Backspace,
}

impl Button {
    fn parse(label: &str) -> std::result::Result<Button, String> {
        let bad = || format!("unknown button [{label}]");
        let digits = |s: &str| {
            if !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) {
                Ok(s.to_string())
            } else {
                Err(bad())
            }
        };
        let number = |s: &str| digits(s)?.parse::<u64>().map_err(|_| bad());

        Ok(if label == "oct" {
            Button::Octal
        } else if label == "bksp" {
            Button::Backspace
        } else if let Some(n) = label.strip_prefix('*') {
            Button::Multiply(number(n)?)
        } else if let Some(n) = label.strip_prefix('/') {
            match number(n)? {
                0 => return Err(bad()),
                n => Button::Divide(n),
            }
        } else if let Some((from, to)) = label.split_once("->") {
            Button::Replace(digits(from)?, digits(to)?)
        } else {
            Button::Digits(digits(label)?)
        })
    }

    /// The value after pressing this button, or None if it overflows u64.
    fn press(&self, value: u64) -> Option<u64> {
        match self {
            // "0" followed by digits parses to just the digits.
            Button::Digits(d) => format!("{value}{d}").parse().ok(),
            Button::Multiply(n) => value.checked_mul(*n),
            // Integer division: the remainder is dropped.
            Button::Divide(n) => value.checked_div(*n),
            // Applies to the displayed number, so a lone 0 is replaceable.
            Button::Replace(from, to) => value.to_string().replace(from, to).parse().ok(),
            // Write the value in base 8, then read those digits as decimal.
            Button::Octal => format!("{value:o}").parse().ok(),
            Button::Backspace => Some(value / 10),
        }
    }
}

fn parse_buttons(text: &str) -> Result<Vec<Button>> {
    text.split_whitespace()
        .map(|token| {
            let label = token
                .strip_prefix('[')
                .and_then(|t| t.strip_suffix(']'))
                .ok_or_else(|| format!("expected [button], got {token}"))?;
            Ok(Button::parse(label)?)
        })
        .collect()
}

/// Every distinct value reachable from 0 with 1 to `max_presses` presses.
fn reachable_in(buttons: &[Button], max_presses: usize) -> Option<HashSet<u64>> {
    let mut all = HashSet::new();
    let mut current = HashSet::from([0]);
    // De-duplicating at each step avoids repeating identical branches.
    for _ in 0..max_presses {
        let mut next = HashSet::new();
        for &value in &current {
            for button in buttons {
                next.insert(button.press(value)?);
            }
        }
        all.extend(&next);
        current = next;
    }
    Some(all)
}

/// Every number that can be displayed after one or more presses, starting at 0.
///
/// A button's effect depends only on the displayed number, so each number is
/// expanded once. A press that would not fit the display has no effect.
fn reachable_on_display(buttons: &[Button]) -> HashSet<u64> {
    let mut seen = HashSet::new();
    let mut pending = vec![0];
    while let Some(value) = pending.pop() {
        for button in buttons {
            // None means the result overflowed u64, so it cannot fit either.
            if let Some(next) = button.press(value)
                && next <= DISPLAY_MAX
                && seen.insert(next)
            {
                pending.push(next);
            }
        }
    }
    seen
}

pub fn part1(input: &str) -> Result<String> {
    let buttons = parse_buttons(input)?;
    let values = reachable_in(&buttons, MAX_PRESSES).ok_or("value overflowed u64")?;
    let sum = values
        .iter()
        .try_fold(0u64, |a, &v| a.checked_add(v))
        .ok_or("sum overflowed u64")?;
    Ok(format!("unique values: {}\nsum: {sum}", values.len()))
}

pub fn part2(input: &str) -> Result<String> {
    let values = reachable_on_display(&parse_buttons(input)?);
    let sum: u64 = values.iter().sum();
    Ok(format!("unique values: {}\nsum: {sum}", values.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(label: &str, value: u64) -> u64 {
        Button::parse(label).unwrap().press(value).unwrap()
    }

    #[test]
    fn each_button() {
        assert_eq!(press("5", 0), 5);
        assert_eq!(press("5", 5), 55);
        assert_eq!(press("*7", 5), 35);
        assert_eq!(press("/2", 5), 2);
        assert_eq!(press("1->9", 1213), 9293);
        assert_eq!(press("0->8", 0), 8);
        assert_eq!(press("oct", 64), 100);
        assert_eq!(press("bksp", 123), 12);
        assert_eq!(press("bksp", 7), 0);
    }

    #[test]
    fn includes_shorter_sequences() {
        let buttons = parse_buttons("[5]").unwrap();
        assert_eq!(reachable_in(&buttons, 3).unwrap(), HashSet::from([5, 55, 555]));
    }

    fn on_display(text: &str) -> HashSet<u64> {
        reachable_on_display(&parse_buttons(text).unwrap())
    }

    #[test]
    fn stops_at_four_digits() {
        assert_eq!(on_display("[5]"), HashSet::from([5, 55, 555, 5555]));
        assert_eq!(on_display("[9999]"), HashSet::from([9999]));
        assert_eq!(on_display("[10000]"), HashSet::new());
    }

    #[test]
    fn terminates_on_cycles() {
        assert_eq!(on_display("[5] [bksp]"), HashSet::from([0, 5, 55, 555, 5555]));
    }

    #[test]
    fn rejects_bad_input() {
        for text in ["5", "[/0]", "[x]", "[->1]"] {
            assert!(parse_buttons(text).is_err(), "{text}");
        }
    }
}
