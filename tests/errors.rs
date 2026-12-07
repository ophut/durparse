use durparse::error::ParseError;

#[test]
fn empty_message() {
    assert_eq!(ParseError::Empty.to_string(), "input is empty");
}

#[test]
fn missing_number_message() {
    assert_eq!(
        ParseError::MissingNumber { unit: 'h' }.to_string(),
        "missing number before unit 'h'"
    );
}

#[test]
fn unknown_unit_message() {
    assert_eq!(ParseError::UnknownUnit('x').to_string(), "unknown unit 'x'");
}

#[test]
fn duplicate_unit_message() {
    assert_eq!(
        ParseError::DuplicateUnit("h".to_string()).to_string(),
        "unit 'h' appears more than once"
    );
}

#[test]
fn fraction_message() {
    assert_eq!(
        ParseError::FractionNotAllowed.to_string(),
        "fractions are not supported; use milliseconds"
    );
}

#[test]
fn overflow_message() {
    assert_eq!(
        ParseError::Overflow.to_string(),
        "duration exceeds the supported range"
    );
}
