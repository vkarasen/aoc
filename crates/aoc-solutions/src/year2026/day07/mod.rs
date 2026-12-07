//! Day 7 — locations' coordinates, solved as a linear system.
//!
//! Every instruction is a linear equation over the coordinates of the names it
//! mentions. x and y share the same coefficients and differ only in the
//! right-hand side, so one rule becomes one row carrying two right-hand sides.
//!
//! Parsing happens **once** in [`Parse::parse`]; each part then reduces the
//! connected component of its target to reduced row echelon form over exact
//! rationals. That matters because the instructions have no required reading
//! direction: `Y is d from X` also says `X is -d from Y`, and `Z is between X
//! and Y` says `X = 2Z - Y` as much as it says `Z = (X + Y) / 2`. Any
//! one-directional propagation therefore has to guess, and duly stalls on
//! rules whose only anchor lies "behind" one of their participants.
//! Eliminating the whole component at once needs no such guess, and cycles stop
//! being an error and become equations like any other.

use aoc_framework::prelude::*;

use num_rational::Ratio;
use std::collections::{HashMap, HashSet, VecDeque};
use winnow::ascii::{dec_uint, line_ending};
use winnow::combinator::{alt, opt, preceded, repeat, terminated};
use winnow::error::ContextError;
use winnow::token::{literal, one_of, take_while};
use winnow::Parser;

// `Solution` is the registry-facing contract. It does nothing but forward to the
// inherent methods below, so tests and part B can call those without importing
// the trait.
impl Solution for Day {
    fn part_a(&self) -> Result<Answer, AocError> {
        self.part_a()
    }

    fn part_b(&self) -> Option<Result<Answer, AocError>> {
        Some(self.part_b())
    }
}

/// One coordinate, kept exact: the elimination only leaves the rationals when
/// the matrix has been reduced, so no rounding can reach an answer.
type Coord = Ratio<i128>;

fn zero() -> Coord {
    Ratio::from_integer(0)
}

fn one() -> Coord {
    Ratio::from_integer(1)
}

/// One linear equation: a sparse left-hand side plus the two right-hand sides
/// (x and y), which share the coefficients.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Equation {
    /// `(name, coefficient)` pairs, one entry per distinct name, in insertion
    /// order. Never contains a zero coefficient.
    terms: Vec<(String, i128)>,
    /// `(x, y)` right-hand sides.
    rhs: (i128, i128),
}

impl Equation {
    /// Fold `terms` to one coefficient per name and drop the ones that cancel.
    ///
    /// A name can repeat — `A is +1,+0 from A` names `A` twice, and a
    /// degenerate `Z is between X and X` names `X` twice — and a repeated term
    /// cancels, leaving an equation like `0 = 1` that the system reports as
    /// inconsistent rather than silently dropping.
    fn new(terms: Vec<(String, i128)>, rhs_x: i128, rhs_y: i128) -> Equation {
        let mut folded: Vec<(String, i128)> = Vec::with_capacity(terms.len());
        for (name, coefficient) in terms {
            match folded
                .iter_mut()
                .find(|(known, _coefficient)| *known == name)
            {
                Some((_known, existing)) => *existing += coefficient,
                None => folded.push((name, coefficient)),
            }
        }
        folded.retain(|(_name, coefficient)| *coefficient != 0);
        Equation {
            terms: folded,
            rhs: (rhs_x, rhs_y),
        }
    }
}

/// The parsed model: the instruction set as a system of linear equations.
#[derive(Debug, PartialEq, Eq)]
pub struct Day {
    equations: Vec<Equation>,
}

impl Day {
    /// Resolve the `SHOVEL`'s coordinates and render them as `x,y`.
    ///
    /// # Errors
    ///
    /// Returns [`AocError::Parse`] when `SHOVEL` is undefined, when its
    /// component's equations are inconsistent, or when they do not pin it to a
    /// single point.
    fn part_a(&self) -> Result<Answer, AocError> {
        self.solve("SHOVEL")
    }

    /// Resolve the `X`'s coordinates and render them as `x,y`.
    ///
    /// # Errors
    ///
    /// Returns [`AocError::Parse`] when `X` is undefined, when its component's
    /// equations are inconsistent, or when they do not pin it to a single point.
    fn part_b(&self) -> Result<Answer, AocError> {
        self.solve("X")
    }

    /// Solve the system for `target` and render its coordinates as `x,y`.
    ///
    /// # Errors
    ///
    /// Returns [`AocError::Parse`] when `target` appears in no rule, when a row
    /// reduces to `0 = nonzero` (inconsistent), or when the reduced rows leave
    /// `target` free (underdetermined).
    fn solve(&self, target: &str) -> Result<Answer, AocError> {
        let (names, equations) = self.component(target)?;
        let vars = names.len();
        let index: HashMap<&str, usize> = names
            .iter()
            .enumerate()
            .map(|(column, name)| (name.as_str(), column))
            .collect();

        // One row per equation: `vars` coefficient columns, then the x and y
        // right-hand sides as their own columns.
        let mut rows: Vec<Vec<Coord>> = Vec::with_capacity(equations.len());
        for equation in &equations {
            let mut row = vec![zero(); vars + 2];
            for (name, coefficient) in &equation.terms {
                // Every name of a gathered equation was gathered with it, so the
                // column always exists.
                let column = index[name.as_str()];
                row[column] = Ratio::from_integer(*coefficient);
            }
            row[vars] = Ratio::from_integer(equation.rhs.0);
            row[vars + 1] = Ratio::from_integer(equation.rhs.1);
            rows.push(row);
        }

        reduce(&mut rows, vars);

        for row in &rows {
            let variables_vanish = row[..vars].iter().all(|coefficient| *coefficient == zero());
            if variables_vanish && (row[vars] != zero() || row[vars + 1] != zero()) {
                return Err(AocError::Parse(format!(
                    "the instructions for {target} are inconsistent"
                )));
            }
        }

        // In reduced row echelon form `target` is pinned exactly when some row
        // reads `[0 .. 1 .. 0 | vx | vy]`; its coefficient is 1 and every other
        // variable vanished from that row.
        let column = index[target];
        for row in &rows {
            let unit_row = row[column] == one()
                && row[..vars]
                    .iter()
                    .enumerate()
                    .all(|(other, coefficient)| other == column || *coefficient == zero());
            if unit_row {
                let (x, y) = (&row[vars], &row[vars + 1]);
                return Ok(Answer::new(format!("{x},{y}")));
            }
        }
        Err(AocError::Parse(format!(
            "the instructions do not pin {target} to a single point"
        )))
    }

    /// The names connected to `target` by the rules that mention them, plus
    /// every equation whose names are all in that set.
    ///
    /// Reachability is deliberately bidirectional: a rule links *all* the names
    /// it mentions, whichever side of it they sit on, so the component is the
    /// part of the instruction set that can constrain `target`. Nothing outside
    /// it can — that is what makes it safe to solve the component alone. (The
    /// part-A example relies on this: its `G`/`H` rules are a separate
    /// component and are never touched.)
    ///
    /// # Errors
    ///
    /// Returns [`AocError::Parse`] when no rule mentions `target`.
    fn component(&self, target: &str) -> Result<(Vec<String>, Vec<&Equation>), AocError> {
        let mut by_name: HashMap<&str, Vec<usize>> = HashMap::new();
        for (i, equation) in self.equations.iter().enumerate() {
            for (name, _coefficient) in &equation.terms {
                by_name.entry(name.as_str()).or_default().push(i);
            }
        }

        let mut seen_names: HashSet<&str> = HashSet::new();
        let mut seen_equations = vec![false; self.equations.len()];
        let mut gathered: Vec<&Equation> = Vec::new();
        let mut queue: VecDeque<&str> = VecDeque::new();
        queue.push_back(target);
        seen_names.insert(target);
        while let Some(name) = queue.pop_front() {
            let Some(equations) = by_name.get(name) else {
                continue;
            };
            for &i in equations {
                if seen_equations[i] {
                    continue;
                }
                seen_equations[i] = true;
                gathered.push(&self.equations[i]);
                for (other, _coefficient) in &self.equations[i].terms {
                    if seen_names.insert(other.as_str()) {
                        queue.push_back(other.as_str());
                    }
                }
            }
        }

        if gathered.is_empty() {
            return Err(AocError::Parse(format!(
                "no instructions for location {target}"
            )));
        }

        // Sorted so the column order — and any diagnostic — is independent of
        // hash iteration order.
        let mut names: Vec<String> = seen_names.into_iter().map(str::to_string).collect();
        names.sort_unstable();
        Ok((names, gathered))
    }
}

/// Reduce `rows` to reduced row echelon form in place, over the first `vars`
/// columns, treating the final two columns as right-hand sides.
///
/// Partial pivoting: the pivot for a column is the first row at or below the
/// cursor with a nonzero entry there, so a column with no such row is a free
/// variable and is skipped rather than causing a division by zero. Nonzero
/// entries below and *above* the pivot are cleared, which is what makes the
/// result reduced; the pivot row is normalised, so a pinned variable ends up as
/// a 1 in its own column and 0 everywhere else.
fn reduce(rows: &mut [Vec<Coord>], vars: usize) {
    let mut cursor = 0;
    for column in 0..vars {
        let Some(source) = (cursor..rows.len()).find(|&r| rows[r][column] != zero()) else {
            continue;
        };
        rows.swap(cursor, source);

        let pivot = rows[cursor][column];
        for cell in rows[cursor].iter_mut().skip(column) {
            *cell /= pivot;
        }

        let pivot_row = rows[cursor].clone();
        for (i, row) in rows.iter_mut().enumerate() {
            if i == cursor {
                continue;
            }
            let factor = row[column];
            if factor == zero() {
                continue;
            }
            // Zero entries in the pivot row contribute nothing; skipping them
            // keeps the sparse rows sparse instead of densifying every row.
            for (cell, pivot_cell) in row
                .iter_mut()
                .skip(column)
                .zip(pivot_row.iter().skip(column))
            {
                if *pivot_cell != zero() {
                    *cell -= factor * *pivot_cell;
                }
            }
        }
        cursor += 1;
    }
}

impl Parse for Day {
    fn parse<R: BufRead>(mut reader: R) -> Result<Day, AocError> {
        // Streaming is deferred: slurp the input, then reuse the existing
        // `&str` parser over the buffer.
        let mut input = String::new();
        reader.read_to_string(&mut input)?;
        parse_day(input.as_str()).map_err(AocError::Parse)
    }
}

// A location name is one or more capital letters.
fn parse_name<'i>(input: &mut &'i str) -> Result<&'i str, ContextError> {
    take_while(1.., |c: char| c.is_ascii_uppercase()).parse_next(input)
}

// A signed integer. `dec_int` is not used: its ABNF is `"0" / [+-]digit_1_9
// *digit`, so it rejects the signed zeros (`+0`, `-0`) the instructions use
// (`G is +0,-0 from H`). Peeling the sign off by hand keeps them accepted.
fn parse_int(input: &mut &str) -> Result<i128, ContextError> {
    let negative = opt(one_of(['+', '-'])).parse_next(input)? == Some('-');
    let magnitude = dec_uint::<_, u64, ContextError>.parse_next(input)?;
    let magnitude = i128::from(magnitude);
    Ok(if negative { -magnitude } else { magnitude })
}

// A signed coordinate pair, `x,y`.
fn parse_signed_pair(input: &mut &str) -> Result<(i128, i128), ContextError> {
    (parse_int, literal(","), parse_int)
        .map(|(x, _comma, y)| (x, y))
        .parse_next(input)
}

// The three right-hand sides. Their leading tokens are disjoint (`at `,
// `between `, a digit or sign), so `alt` cannot tear an offset in half.
enum Rhs {
    At { x: i128, y: i128 },
    Offset { from: String, dx: i128, dy: i128 },
    Between { a: String, b: String },
}

fn parse_rhs(input: &mut &str) -> Result<Rhs, ContextError> {
    alt((
        preceded(literal("at "), parse_signed_pair).map(|(x, y)| Rhs::At { x, y }),
        preceded(
            literal("between "),
            (parse_name, literal(" and "), parse_name),
        )
        .map(|(a, _and, b)| Rhs::Between {
            a: a.to_string(),
            b: b.to_string(),
        }),
        (parse_signed_pair, literal(" from "), parse_name).map(|((dx, dy), _from, from)| {
            Rhs::Offset {
                from: from.to_string(),
                dx,
                dy,
            }
        }),
    ))
    .parse_next(input)
}

// One instruction as one equation, in any of the three shapes:
// `<NAME> is at <x>,<y>`             -> NAME_x = x ; NAME_y = y
// `<NAME> is <dx>,<dy> from <NAME>`  -> NAME_x - from_x = dx ; likewise y
// `<NAME> is between <NAME> and <NAME>` -> 2*NAME_x - a_x - b_x = 0 ; likewise y
fn parse_equation(input: &mut &str) -> Result<Equation, ContextError> {
    let (name, _is, rhs) = (parse_name, literal(" is "), parse_rhs).parse_next(input)?;
    let (terms, (rhs_x, rhs_y)) = match rhs {
        Rhs::At { x, y } => (vec![(name.to_string(), 1)], (x, y)),
        Rhs::Offset { from, dx, dy } => (vec![(name.to_string(), 1), (from, -1)], (dx, dy)),
        Rhs::Between { a, b } => (vec![(name.to_string(), 2), (a, -1), (b, -1)], (0, 0)),
    };
    Ok(Equation::new(terms, rhs_x, rhs_y))
}

// One instruction per line, in any order. Order is irrelevant because the
// instructions become a system, not a definition list: a rule may name
// locations defined later, or never defined on the left at all.
fn parse_day(input: &str) -> Result<Day, String> {
    let equations: Vec<Equation> = repeat(1.., terminated(parse_equation, opt(line_ending)))
        .parse(input)
        .map_err(|e| e.to_string())?;
    Ok(Day { equations })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[fixture]
    fn example() -> &'static str {
        "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
"
    }

    #[rstest]
    fn test_part_a(example: &'static str) {
        let day = Day::parse(reader(example)).unwrap();
        // `G`/`H` are a separate component and cannot affect this.
        assert_eq!(day.part_a().unwrap(), "10185,13797");
    }

    // The part-A example has no `X`, so part B gets its own synthetic input:
    // `B` sits 4 to the right of `A`, so their midpoint `X` is at 12,20.
    #[fixture]
    fn example_b() -> &'static str {
        "\
A is at 10,20
B is +4,+0 from A
X is between A and B
"
    }

    #[rstest]
    fn test_part_b(example_b: &'static str) {
        let day = Day::parse(reader(example_b)).unwrap();
        assert_eq!(day.part_b().unwrap(), "12,20");
    }
}

aoc_framework::register!(2026, 7, Day);
