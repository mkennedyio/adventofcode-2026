//! The six-colour track `roygbv` used by several early puzzles.

pub const TRACK: &str = "roygbv";

/// Position of a colour on the track, or None if it is not one.
pub fn index(c: char) -> Option<usize> {
    TRACK.find(c)
}

/// True for the bytes of `roygbv`.
pub fn is_color(b: u8) -> bool {
    TRACK.as_bytes().contains(&b)
}
