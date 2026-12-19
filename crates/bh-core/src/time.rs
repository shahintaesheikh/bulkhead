//! Deterministic time and duration value types.
//!
//! `bh-core` never reads the clock itself; callers pass a [`Timestamp`] in.
//! That keeps classification and stall checks reproducible in tests.

use std::fmt;

use serde::{Deserialize, Serialize};

/// A Unix timestamp in whole seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Timestamp(u64);

impl Timestamp {
    /// Builds a timestamp from Unix seconds.
    pub const fn from_secs(secs: u64) -> Self {
        Self(secs)
    }

    /// Returns Unix seconds.
    pub const fn as_secs(self) -> u64 {
        self.0
    }
}

impl fmt::Display for Timestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A whole-seconds duration. Serialized as a plain integer in TOML.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Seconds(u64);

impl Seconds {
    /// Builds a duration from whole seconds.
    pub const fn from_secs(secs: u64) -> Self {
        Self(secs)
    }

    /// Returns the duration in whole seconds.
    pub const fn as_secs(self) -> u64 {
        self.0
    }

    /// Returns the duration in whole minutes, truncating any remaining seconds.
    pub const fn as_minutes(self) -> u64 {
        self.0 / 60
    }

    /// Returns the duration in whole hours, truncating any remainder.
    pub const fn as_hours(self) -> u64 {
        self.0 / 3600
    }
}

impl fmt::Display for Seconds {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}s", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seconds_convert_to_whole_minutes() {
        assert_eq!(Seconds::from_secs(3661).as_minutes(), 61);
    }

    #[test]
    fn as_hours_converts_whole_hours() {
        assert_eq!(Seconds::from_secs(7200).as_hours(), 2);
    }
}
