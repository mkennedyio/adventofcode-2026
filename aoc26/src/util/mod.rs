//! Helpers shared between the days.

pub mod colors;
pub mod fraction;
pub mod grid;
pub mod hash;
pub mod parse;

/// Result type used by every solver: errors are plain messages.
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
