//! Small text-parsing helpers.

/// Lines that are not blank.
pub fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines().filter(|l| !l.trim().is_empty())
}

/// Parses `x,y` (each part may carry a sign, such as `+10,-4`).
pub fn pair(s: &str) -> Option<(i64, i64)> {
    let (x, y) = s.split_once(',')?;
    Some((x.parse().ok()?, y.parse().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairs() {
        assert_eq!(pair("3,4"), Some((3, 4)));
        assert_eq!(pair("+10,-4"), Some((10, -4)));
        assert_eq!(pair("3"), None);
        assert_eq!(pair("a,4"), None);
    }

    #[test]
    fn skips_blank_lines() {
        assert_eq!(lines("a\n\n  \nb\n").collect::<Vec<_>>(), vec!["a", "b"]);
    }
}
