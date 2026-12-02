use nom::{
    bytes::complete::tag,
    character::complete::digit1,
    combinator::{map_res, opt, recognize},
    sequence::preceded,
    IResult, Parser,
};

pub fn parse_usize(input: &str) -> IResult<&str, usize> {
    map_res(digit1, str::parse).parse(input)
}

pub fn parse_isize(input: &str) -> IResult<&str, isize> {
    map_res(recognize(preceded(opt(tag("-")), digit1)), str::parse).parse(input)
}
