use std::collections::HashSet;
use std::error::Error;

const MAX_PRESSES: usize = 3;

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

/// Every distinct value reachable from 0 with 1 to `max_presses` presses.
fn reachable(buttons: &[Button], max_presses: usize) -> Option<HashSet<u64>> {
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

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args().nth(1).unwrap_or_else(|| "input.txt".into());
    let buttons = parse_buttons(&std::fs::read_to_string(&path)?)?;
    let values = reachable(&buttons, MAX_PRESSES).ok_or("value overflowed u64")?;
    let sum = values
        .iter()
        .try_fold(0u64, |a, &v| a.checked_add(v))
        .ok_or("sum overflowed u64")?;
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

    #[test]
    fn includes_shorter_sequences() {
        let buttons = parse_buttons("[5]").unwrap();
        assert_eq!(reachable(&buttons, 3).unwrap(), HashSet::from([5, 55, 555]));
    }

    #[test]
    fn rejects_bad_input() {
        for text in ["5", "[/0]", "[x]", "[->1]"] {
            assert!(parse_buttons(text).is_err(), "{text}");
        }
    }
}
