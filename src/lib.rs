//! Parse compact human durations such as `1h30m` into integer milliseconds.
//!
//! The parser is deliberately strict: it accepts a fixed set of unit
//! suffixes, rejects fractions, and reports duplicates instead of silently
//! summing them.

pub mod error;

use error::ParseError;

/// Milliseconds in one second.
pub const MS_PER_SEC: u64 = 1_000;

/// A supported duration unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    Week,
    Day,
    Hour,
    Minute,
    Second,
    Millisecond,
}

impl Unit {
    /// Short suffix used in both input and output.
    pub fn suffix(self) -> &'static str {
        match self {
            Unit::Week => "w",
            Unit::Day => "d",
            Unit::Hour => "h",
            Unit::Minute => "m",
            Unit::Second => "s",
            Unit::Millisecond => "ms",
        }
    }

    /// Size of the unit in milliseconds.
    pub fn millis(self) -> u64 {
        match self {
            Unit::Week => 604_800_000,
            Unit::Day => 86_400_000,
            Unit::Hour => 3_600_000,
            Unit::Minute => 60_000,
            Unit::Second => 1_000,
            Unit::Millisecond => 1,
        }
    }

    fn slot(self) -> usize {
        match self {
            Unit::Week => 0,
            Unit::Day => 1,
            Unit::Hour => 2,
            Unit::Minute => 3,
            Unit::Second => 4,
            Unit::Millisecond => 5,
        }
    }
}

/// Parse a duration string into milliseconds.
pub fn parse_millis(input: &str) -> Result<u64, ParseError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(ParseError::Empty);
    }

    let chars: Vec<char> = trimmed.chars().flat_map(char::to_lowercase).collect();
    let mut seen = [false; 6];
    let mut total: u64 = 0;
    let mut index = 0;

    while index < chars.len() {
        let current = chars[index];
        if current == '.' || current == ',' {
            return Err(ParseError::FractionNotAllowed);
        }
        if !current.is_ascii_digit() {
            return Err(ParseError::MissingNumber { unit: current });
        }

        let start = index;
        while index < chars.len() && chars[index].is_ascii_digit() {
            index += 1;
        }
        let digits: String = chars[start..index].iter().collect();
        let value: u64 = digits.parse().map_err(|_| ParseError::Overflow)?;

        let unit = match chars.get(index).copied() {
            None => Unit::Second,
            Some('w') => {
                index += 1;
                Unit::Week
            }
            Some('d') => {
                index += 1;
                Unit::Day
            }
            Some('h') => {
                index += 1;
                Unit::Hour
            }
            Some('m') if chars.get(index + 1) == Some(&'s') => {
                index += 2;
                Unit::Millisecond
            }
            Some('m') => {
                index += 1;
                Unit::Minute
            }
            Some('s') => {
                index += 1;
                Unit::Second
            }
            Some('.') | Some(',') => return Err(ParseError::FractionNotAllowed),
            Some(other) => return Err(ParseError::UnknownUnit(other)),
        };

        let slot = unit.slot();
        if seen[slot] {
            return Err(ParseError::DuplicateUnit(unit.suffix().to_string()));
        }
        seen[slot] = true;

        let chunk = value.checked_mul(unit.millis()).ok_or(ParseError::Overflow)?;
        total = total.checked_add(chunk).ok_or(ParseError::Overflow)?;
    }

    Ok(total)
}

/// Render milliseconds as a compact duration, largest unit first.
pub fn format_millis(total: u64) -> String {
    if total == 0 {
        return "0s".to_string();
    }

    const ORDER: [Unit; 6] = [
        Unit::Week,
        Unit::Day,
        Unit::Hour,
        Unit::Minute,
        Unit::Second,
        Unit::Millisecond,
    ];

    let mut remaining = total;
    let mut out = String::new();
    for unit in ORDER {
        let size = unit.millis();
        let count = remaining / size;
        if count > 0 {
            out.push_str(&count.to_string());
            out.push_str(unit.suffix());
            remaining -= count * size;
        }
    }
    out
}

/// Convert milliseconds into the requested unit.
pub fn to_unit(millis: u64, unit: Unit) -> f64 {
    millis as f64 / unit.millis() as f64
}
