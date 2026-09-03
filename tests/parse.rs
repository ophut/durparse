use durparse::error::ParseError;
use durparse::{format_millis, parse_millis, to_unit, Unit};

#[test]
fn parses_compound_duration() {
    assert_eq!(parse_millis("1h30m").unwrap(), 5_400_000);
}

#[test]
fn parses_units_in_any_order() {
    assert_eq!(parse_millis("30m1h").unwrap(), 5_400_000);
}

#[test]
fn bare_number_is_seconds() {
    assert_eq!(parse_millis("90").unwrap(), 90_000);
}

#[test]
fn milliseconds_are_distinct_from_minutes() {
    assert_eq!(parse_millis("500ms").unwrap(), 500);
    assert_eq!(parse_millis("500m").unwrap(), 30_000_000);
}

#[test]
fn ignores_case_and_surrounding_space() {
    assert_eq!(parse_millis(" 1H30M ").unwrap(), 5_400_000);
}

#[test]
fn rejects_duplicate_units() {
    assert_eq!(
        parse_millis("1h2h"),
        Err(ParseError::DuplicateUnit("h".to_string()))
    );
}

#[test]
fn rejects_unknown_units() {
    assert_eq!(parse_millis("5x"), Err(ParseError::UnknownUnit('x')));
}

#[test]
fn rejects_empty_input() {
    assert_eq!(parse_millis("   "), Err(ParseError::Empty));
}

#[test]
fn rejects_fractions() {
    assert_eq!(parse_millis("1.5h"), Err(ParseError::FractionNotAllowed));
}

#[test]
fn rejects_overflow() {
    assert_eq!(
        parse_millis("99999999999999999999w"),
        Err(ParseError::Overflow)
    );
}

#[test]
fn formats_back_to_compact_form() {
    assert_eq!(format_millis(5_400_000), "1h30m");
    assert_eq!(format_millis(0), "0s");
    assert_eq!(format_millis(90_500), "1m30s500ms");
}

#[test]
fn converts_to_target_unit() {
    assert_eq!(to_unit(5_400_000, Unit::Minute), 90.0);
    assert_eq!(to_unit(5_400_000, Unit::Hour), 1.5);
}
