//! Error type returned by the duration parser.

use std::fmt;

/// Reasons a duration string can be rejected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// The input was empty after trimming.
    Empty,
    /// A unit suffix appeared without a leading number.
    MissingNumber { unit: char },
    /// The suffix is not one of `w`, `d`, `h`, `m`, `s`, or `ms`.
    UnknownUnit(char),
    /// The same unit was given more than once.
    DuplicateUnit(String),
    /// Fractions such as `1.5h` are not accepted.
    FractionNotAllowed,
    /// The value does not fit in a `u64` number of milliseconds.
    Overflow,
}

impl fmt::Display for ParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Empty => formatter.write_str("input is empty"),
            ParseError::MissingNumber { unit } => {
                write!(formatter, "missing number before unit '{unit}'")
            }
            ParseError::UnknownUnit(unit) => write!(formatter, "unknown unit '{unit}'"),
            ParseError::DuplicateUnit(unit) => {
                write!(formatter, "unit '{unit}' appears more than once")
            }
            ParseError::FractionNotAllowed => {
                formatter.write_str("fractions are not supported; use milliseconds")
            }
            ParseError::Overflow => formatter.write_str("duration exceeds the supported range"),
        }
    }
}

impl std::error::Error for ParseError {}
