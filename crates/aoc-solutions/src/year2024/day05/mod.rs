use aoc_framework::prelude::*;

use aoc_core::parse::parse_usize;

use nom::{
    bytes::complete::tag,
    character::complete::newline,
    combinator::map_res,
    error::Error,
    multi::separated_list1,
    sequence::{separated_pair, terminated},
    Finish, IResult, Parser,
};

use itertools::Itertools;

impl Solution for Day {
    fn part_a(&self) -> Result<Answer, AocError> {
        Ok(self.part_a().into())
    }

    fn part_b(&self) -> Option<Result<Answer, AocError>> {
        Some(Ok(self.part_b().into()))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Day {
    rules: Vec<PageOrderRule>,
    updates: Vec<Update>,
}

fn in_correct_order(update: &Update, rules: &[PageOrderRule]) -> bool {
    !update
        .0
        .iter()
        .combinations(2)
        .map(|x| PageOrderRule {
            first: *x[1],
            second: *x[0],
        })
        .any(|rule| rules.contains(&rule))
}

fn first_violating_idc(update: &Update, rules: &[PageOrderRule]) -> Option<(usize, usize)> {
    for rule in update.0.iter().combinations(2).map(|x| PageOrderRule {
        first: *x[1],
        second: *x[0],
    }) {
        if rules.contains(&rule) {
            let left = update.0.iter().position(|&r| r == rule.first).unwrap();
            let right = update.0.iter().position(|&r| r == rule.second).unwrap();
            return Some((left, right));
        }
    }
    None
}

fn corrected_order(update: &Update, rules: &[PageOrderRule]) -> Update {
    let relevant_rules: Vec<PageOrderRule> = rules
        .iter()
        .filter(|r| update.0.contains(&r.first) && update.0.contains(&r.second))
        .cloned()
        .collect();
    //dbg!(&update, &relevant_rules);
    let mut retval = update.clone();
    while let Some((i1, i2)) = first_violating_idc(&retval, &relevant_rules) {
        retval.0.swap(i1, i2);
    }
    retval
}

impl Day {
    #[cfg(test)]
    fn correctly_ordered(&self) -> impl Iterator<Item = bool> + '_ {
        self.updates
            .iter()
            .map(|u| in_correct_order(u, &self.rules))
    }

    fn correct(&self) -> impl Iterator<Item = Update> + '_ {
        self.updates.iter().filter_map(|u| {
            if !in_correct_order(u, &self.rules) {
                return Some(corrected_order(u, &self.rules));
            }
            None
        })
    }

    fn part_a(&self) -> usize {
        self.updates
            .iter()
            .filter_map(|u| {
                if in_correct_order(u, &self.rules) {
                    return Some(u.0[u.0.len() / 2]);
                }
                None
            })
            .sum()
    }

    fn part_b(&self) -> usize {
        self.correct().map(|u| u.0[u.0.len() / 2]).sum()
    }
}

impl Parse for Day {
    fn parse<R: BufRead>(mut reader: R) -> Result<Day, AocError> {
        // Streaming is deferred: slurp the input, then reuse the existing
        // `&str` parser over the buffer.
        let mut input = String::new();
        reader.read_to_string(&mut input)?;
        let s = input.as_str();
        match parse_day(s).finish() {
            Ok(("", parsed)) => Ok(parsed),
            Ok((rest, parsed)) => Err(AocError::Parse(format!(
                "Successful parsed {parsed:?}, but input was not fully consumed! ({rest:?})"
            ))),
            Err(Error { input, code }) => {
                Err(AocError::Parse(format!("input: {input}, code: {code:?}")))
            }
        }
    }
}

fn parse_day(input: &str) -> IResult<&str, Day> {
    map_res(
        separated_pair(
            terminated(separated_list1(newline, parse_page_order_rule), newline),
            newline,
            terminated(separated_list1(newline, parse_update), newline),
        ),
        |(rules, updates)| -> Result<Day, AocError> { Ok(Day { rules, updates }) },
    )
    .parse(input)
}

#[derive(Debug, PartialEq, Eq, Clone)]
struct PageOrderRule {
    first: usize,
    second: usize,
}

fn parse_page_order_rule(input: &str) -> IResult<&str, PageOrderRule> {
    map_res(
        separated_pair(parse_usize, tag("|"), parse_usize),
        |(first, second)| -> Result<PageOrderRule, AocError> {
            Ok(PageOrderRule { first, second })
        },
    )
    .parse(input)
}

#[derive(Debug, PartialEq, Eq, Clone)]
struct Update(Vec<usize>);

fn parse_update(input: &str) -> IResult<&str, Update> {
    map_res(
        separated_list1(tag(","), parse_usize),
        |v| -> Result<Update, AocError> { Ok(Update(v)) },
    )
    .parse(input)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[fixture]
    fn example() -> &'static str {
        "\
        47|53\n\
        97|13\n\
        97|61\n\
        97|47\n\
        75|29\n\
        61|13\n\
        75|53\n\
        29|13\n\
        97|29\n\
        53|29\n\
        61|53\n\
        97|53\n\
        61|29\n\
        47|13\n\
        75|47\n\
        97|75\n\
        47|61\n\
        75|61\n\
        47|29\n\
        75|13\n\
        53|13\n\
        \n\
        75,47,61,53,29\n\
        97,61,53,29,13\n\
        75,29,13\n\
        75,97,47,61,53\n\
        61,13,29\n\
        97,13,75,29,47\n\
        "
    }

    #[fixture]
    fn example_parsed() -> Day {
        Day {
            rules: [
                PageOrderRule {
                    first: 47,
                    second: 53,
                },
                PageOrderRule {
                    first: 97,
                    second: 13,
                },
                PageOrderRule {
                    first: 97,
                    second: 61,
                },
                PageOrderRule {
                    first: 97,
                    second: 47,
                },
                PageOrderRule {
                    first: 75,
                    second: 29,
                },
                PageOrderRule {
                    first: 61,
                    second: 13,
                },
                PageOrderRule {
                    first: 75,
                    second: 53,
                },
                PageOrderRule {
                    first: 29,
                    second: 13,
                },
                PageOrderRule {
                    first: 97,
                    second: 29,
                },
                PageOrderRule {
                    first: 53,
                    second: 29,
                },
                PageOrderRule {
                    first: 61,
                    second: 53,
                },
                PageOrderRule {
                    first: 97,
                    second: 53,
                },
                PageOrderRule {
                    first: 61,
                    second: 29,
                },
                PageOrderRule {
                    first: 47,
                    second: 13,
                },
                PageOrderRule {
                    first: 75,
                    second: 47,
                },
                PageOrderRule {
                    first: 97,
                    second: 75,
                },
                PageOrderRule {
                    first: 47,
                    second: 61,
                },
                PageOrderRule {
                    first: 75,
                    second: 61,
                },
                PageOrderRule {
                    first: 47,
                    second: 29,
                },
                PageOrderRule {
                    first: 75,
                    second: 13,
                },
                PageOrderRule {
                    first: 53,
                    second: 13,
                },
            ]
            .into(),
            updates: [
                Update([75, 47, 61, 53, 29].into()),
                Update([97, 61, 53, 29, 13].into()),
                Update([75, 29, 13].into()),
                Update([75, 97, 47, 61, 53].into()),
                Update([61, 13, 29].into()),
                Update([97, 13, 75, 29, 47].into()),
            ]
            .into(),
        }
    }

    #[rstest]
    fn parse_example_a(example: &'static str, example_parsed: Day) {
        let result: Day = Day::parse(reader(example)).unwrap();
        assert_eq!(result, example_parsed);
    }

    #[rstest]
    fn test_correct_orders(example_parsed: Day) {
        let orders: Vec<bool> = example_parsed.correctly_ordered().collect();
        assert_eq!(orders, [true, true, true, false, false, false]);
    }

    #[rstest]
    fn test_part_a(example_parsed: Day) {
        assert_eq!(example_parsed.part_a(), 143);
    }

    #[rstest]
    fn test_correct(example_parsed: Day) {
        let corrected: Vec<Update> = example_parsed.correct().collect();
        assert_eq!(
            corrected,
            [
                Update([97, 75, 47, 61, 53].into()),
                Update([61, 29, 13].into()),
                Update([97, 75, 47, 29, 13].into()),
            ]
        );
    }
    #[rstest]
    fn test_part_b(example_parsed: Day) {
        assert_eq!(example_parsed.part_b(), 123);
    }
}

aoc_framework::register!(2024, 5, Day);
