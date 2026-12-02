use nom::{
    bytes::complete::tag,
    character::complete::digit1,
    combinator::{map_res, opt, recognize},
    sequence::preceded,
    IResult, Parser,
};

/// Parses a run of ASCII digits into a `usize`.
///
/// # Errors
///
/// Fails as a nom parser (`Err::Error`/`Err::Failure`) when the input does not
/// start with a digit, or when the digit run does not fit in a `usize`.
pub fn parse_usize(input: &str) -> IResult<&str, usize> {
    map_res(digit1, str::parse).parse(input)
}

/// Parses an optionally negative run of ASCII digits into an `isize`.
///
/// # Errors
///
/// Fails as a nom parser when the input is not an integer, or when the value
/// does not fit in an `isize`.
pub fn parse_isize(input: &str) -> IResult<&str, isize> {
    map_res(recognize(preceded(opt(tag("-")), digit1)), str::parse).parse(input)
}
