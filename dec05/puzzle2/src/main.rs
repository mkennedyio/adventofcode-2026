use std::collections::HashSet;
use std::error::Error;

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
    fn parse(label: &str) -> Result<Button, String> {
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

fn parse_buttons(text: &str) -> Result<Vec<Button>, String> {
    text.split_whitespace()
        .map(|token| {
            token
                .strip_prefix('[')
                .and_then(|t| t.strip_suffix(']'))
                .ok_or_else(|| format!("expected [button], got {token}"))
                .and_then(Button::parse)
        })
        .collect()
}

/// Every number that can be displayed after one or more presses, starting at 0.
///
/// A button's effect depends only on the displayed number, so each number is
/// expanded once. A press that would not fit the display has no effect.
fn reachable(buttons: &[Button]) -> HashSet<u64> {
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

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args().nth(1).unwrap_or_else(|| "input.txt".into());
    let buttons = parse_buttons(&std::fs::read_to_string(&path)?)?;
    let values = reachable(&buttons);
    let sum: u64 = values.iter().sum();
    println!("unique values: {}", values.len());
    println!("sum: {sum}");
    Ok(())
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

    fn reach(text: &str) -> HashSet<u64> {
        reachable(&parse_buttons(text).unwrap())
    }

    #[test]
    fn stops_at_four_digits() {
        assert_eq!(reach("[5]"), HashSet::from([5, 55, 555, 5555]));
        assert_eq!(reach("[9999]"), HashSet::from([9999]));
        assert_eq!(reach("[10000]"), HashSet::new());
    }

    #[test]
    fn terminates_on_cycles() {
        assert_eq!(reach("[5] [bksp]"), HashSet::from([0, 5, 55, 555, 5555]));
    }

    #[test]
    fn rejects_bad_input() {
        for text in ["5", "[/0]", "[x]", "[->1]"] {
            assert!(parse_buttons(text).is_err(), "{text}");
        }
    }
}
