//! Day 9 — Peaceful Parlor.
//!
//! The input is a grid of mixed tiles: `#` obstructions, six known trace shapes
//! that each join exactly two of their four orthogonal neighbours, and `.`
//! damaged tiles whose original shape has to be deduced. A `.` tile is *forced*
//! when exactly two of its neighbours reach back toward it (or when only two
//! directions remain possible), so deduction propagates outward from the known
//! traces until no further tile can be pinned down.
//!
//! Both parts deduce over a clone of the parsed table: `part_a` scores the
//! deduction fixpoint directly, and `part_b` uses the same fixpoint as the
//! starting point of its search. The parsed model itself is never mutated, so
//! every part sees the pristine grid.
//!
//! Part two adds the single-loop fact: the completed grid is one circuit, so a
//! candidate shape that would close a loop while leaving tiles outside it is
//! illegal. A union-find over the assigned tiles turns that into a cheap local
//! rule, replacing the whole-grid *component* scan that would otherwise follow
//! every guess. It removes only that scan, not the deduction seeding: the
//! propagation queue is still seeded by walking every `.` tile of the grid.

use aoc_framework::prelude::*;

use aoc_core::table::{into_shape, parse_char_table, shift, CharTable, TableDir, TableIdx};

use std::collections::VecDeque;

/// `up`, `down`, `left`, `right`, in that order, as `(column, row)` deltas.
fn dirs() -> [TableDir; 4] {
    [
        TableDir::new(0, -1),
        TableDir::new(0, 1),
        TableDir::new(-1, 0),
        TableDir::new(1, 0),
    ]
}

/// The two directions a known trace shape connects along.
fn shape_dirs(c: char) -> Option<[TableDir; 2]> {
    let [up, down, left, right] = dirs();
    Some(match c {
        '|' => [up, down],
        '-' => [left, right],
        'F' => [down, right],
        '7' => [down, left],
        'L' => [up, right],
        'J' => [up, left],
        _ => return None,
    })
}

/// The trace shape joining exactly the two given directions, in either order.
fn shape_for(a: TableDir, b: TableDir) -> Option<char> {
    let [up, down, left, right] = dirs();
    let shapes = [
        ('|', up, down),
        ('-', left, right),
        ('F', down, right),
        ('7', down, left),
        ('L', up, right),
        ('J', up, left),
    ];
    shapes
        .into_iter()
        .find(|&(_, p, q)| (a == p && b == q) || (a == q && b == p))
        .map(|(c, _, _)| c)
}

/// The multiplicative base of a tile's weight; `None` for non-trace tiles.
fn base(c: char) -> Option<usize> {
    Some(match c {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => return None,
    })
}

impl Solution for Day {
    fn part_a(&self) -> Result<Answer, AocError> {
        Ok(self.part_a().into())
    }

    fn part_b(&self) -> Option<Result<Answer, AocError>> {
        Some(self.part_b().map(Into::into))
    }
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Day {
    table: CharTable,
}

/// The summed weight of every non-`#` tile of a completed table.
fn score(table: &CharTable) -> usize {
    let mut total = 0;
    for ((row, col), &c) in table.indexed_iter() {
        if let Some(base) = base(c) {
            total += base * (1 + row + 1000 * col);
        }
    }
    total
}

impl Day {
    fn part_a(&self) -> usize {
        score(&self.deduce())
    }

    /// The total print time of the first consistent single-loop completion.
    ///
    /// The search returns the first completion it finds and does not verify
    /// that this completion is unique.
    ///
    /// # Errors
    ///
    /// Returns an error if no single-loop completion exists.
    fn part_b(&self) -> Result<usize, AocError> {
        let table = search(self.deduce())
            .ok_or_else(|| AocError::Parse("no single-loop completion found".into()))?;
        Ok(score(&table))
    }

    /// Fills in every deducible `.` tile and returns the completed table.
    fn deduce(&self) -> CharTable {
        let mut table = self.table.clone();
        let mut queue: VecDeque<TableIdx> = table
            .indexed_iter()
            .filter(|(_, c)| **c == '.')
            .map(|((row, col), _)| TableIdx::new(col, row))
            .collect();

        while let Some(pos) = queue.pop_front() {
            if table.get(into_shape(pos)) != Some(&'.') {
                continue;
            }
            if let Some(c) = deduce_tile(&table, pos) {
                let shape = into_shape(pos);
                table[shape] = c;
                for d in dirs() {
                    let neighbour = shift(pos, d);
                    if table.get(into_shape(neighbour)) == Some(&'.') {
                        queue.push_back(neighbour);
                    }
                }
            }
        }

        table
    }
}

/// Classifies a `.` tile's neighbourhood: the directions whose neighbour is a
/// trace pointing back at it (`reaching`) and every direction not ruled out
/// (`possible`, a superset of `reaching`).
fn classify(table: &CharTable, pos: TableIdx) -> (Vec<TableDir>, Vec<TableDir>) {
    let mut reaching: Vec<TableDir> = Vec::new();
    let mut possible: Vec<TableDir> = Vec::new();

    for d in dirs() {
        match table.get(into_shape(shift(pos, d))) {
            // Out of bounds, an obstruction, or a trace that turns away.
            None | Some('#') => {}
            Some('.') => possible.push(d),
            Some(&c) => {
                if shape_dirs(c).is_some_and(|dirs| dirs.contains(&-d)) {
                    reaching.push(d);
                    possible.push(d);
                }
            }
        }
    }

    (reaching, possible)
}

/// Deduces the shape of the `.` tile at `pos`, if it is forced.
fn deduce_tile(table: &CharTable, pos: TableIdx) -> Option<char> {
    let (reaching, possible) = classify(table, pos);

    if reaching.len() == 2 {
        shape_for(reaching[0], reaching[1])
    } else if possible.len() == 2 {
        shape_for(possible[0], possible[1])
    } else {
        None
    }
}

/// `true` when `pos` holds a known trace shape.
fn assigned(c: char) -> bool {
    c != '#' && c != '.'
}

/// The tile at `pos`, or `None` when out of bounds.
fn at(table: &CharTable, pos: TableIdx) -> Option<char> {
    let (rows, cols) = table.dim();
    if pos.y >= rows || pos.x >= cols {
        return None;
    }
    table
        .as_slice()
        .and_then(|tiles| tiles.get(pos.y * cols + pos.x))
        .copied()
}

/// `true` when `pos`'s neighbour in direction `d` is an assigned trace that
/// connects back toward `pos`.
fn solid(table: &CharTable, pos: TableIdx, d: TableDir) -> bool {
    at(table, shift(pos, d))
        .is_some_and(|c| assigned(c) && shape_dirs(c).is_some_and(|dirs| dirs.contains(&-d)))
}

/// Disjoint-set forest over the grid's tiles, tracking component sizes.
#[derive(Clone)]
struct Dsu {
    parent: Vec<usize>,
    size: Vec<usize>,
    width: usize,
}

impl Dsu {
    /// One singleton component per tile, then every assigned tile is unioned
    /// with each of its solid neighbours.
    fn build(table: &CharTable) -> Dsu {
        let (rows, cols) = table.dim();
        let mut dsu = Dsu {
            parent: (0..rows * cols).collect(),
            size: vec![1; rows * cols],
            width: cols,
        };

        for ((row, col), &c) in table.indexed_iter() {
            // A trace only links along its own two directions, so those are the
            // only ones worth resolving.
            let Some(links) = shape_dirs(c) else {
                continue;
            };
            let pos = TableIdx::new(col, row);
            let here = dsu.index(pos);
            for d in links {
                if solid(table, pos, d) {
                    let there = dsu.index(shift(pos, d));
                    dsu.union(here, there);
                }
            }
        }

        dsu
    }

    /// The flat slot of `pos`.
    fn index(&self, pos: TableIdx) -> usize {
        pos.y * self.width + pos.x
    }

    /// The representative of `slot`, compressing the path on the way up.
    fn find(&mut self, slot: usize) -> usize {
        let mut root = slot;
        while self.parent[root] != root {
            root = self.parent[root];
        }
        let mut walk = slot;
        while self.parent[walk] != root {
            let next = self.parent[walk];
            self.parent[walk] = root;
            walk = next;
        }
        root
    }

    /// Joins the components of two slots, smaller into larger.
    fn union(&mut self, a: usize, b: usize) {
        let (a, b) = (self.find(a), self.find(b));
        if a == b {
            return;
        }
        let (big, small) = if self.size[a] < self.size[b] {
            (b, a)
        } else {
            (a, b)
        };
        self.parent[small] = big;
        self.size[big] += self.size[small];
    }

    /// The number of tiles in `slot`'s component.
    fn component_size(&mut self, slot: usize) -> usize {
        let root = self.find(slot);
        self.size[root]
    }
}

/// `true` when giving `pos` the shape joining `a` and `b` would close a loop
/// that still leaves tiles outside it.
///
/// `a` and `b` must both be *reaching* directions (the caller reads that off the
/// neighbour mask), which is what makes them solid.
fn closes_premature_loop(
    dsu: &mut Dsu,
    pos: TableIdx,
    a: TableDir,
    b: TableDir,
    total: usize,
) -> bool {
    let n1 = dsu.index(shift(pos, a));
    let n2 = dsu.index(shift(pos, b));
    let same = dsu.find(n1) == dsu.find(n2);
    same && dsu.component_size(n1) + 1 < total
}

/// The six trace shapes, indexed for [`shape_bit`].
const SHAPE_CHARS: [char; 6] = ['|', '-', 'F', '7', 'L', 'J'];

/// The bit of a trace shape in a candidate mask, `0` for a non-trace.
fn shape_bit(c: char) -> u8 {
    SHAPE_CHARS
        .iter()
        .position(|&s| s == c)
        .map_or(0, |i| 1 << i)
}

/// [`classify`] without the allocations: bit `i` of the returned pair refers to
/// `dirs()[i]`.
fn neighbour_masks(table: &CharTable, pos: TableIdx) -> (u8, u8) {
    let mut reaching = 0u8;
    let mut possible = 0u8;
    for (i, d) in dirs().into_iter().enumerate() {
        match at(table, shift(pos, d)) {
            // Out of bounds, an obstruction, or a trace that turns away.
            None | Some('#') => {}
            Some('.') => possible |= 1 << i,
            Some(c) => {
                if shape_dirs(c).is_some_and(|dirs| dirs.contains(&-d)) {
                    reaching |= 1 << i;
                    possible |= 1 << i;
                }
            }
        }
    }
    (reaching, possible)
}

/// The mask of shapes the `.` tile at `pos` may take without contradicting a
/// neighbour or closing a premature loop.
fn candidate_mask(table: &CharTable, dsu: &mut Dsu, pos: TableIdx, total: usize) -> u8 {
    let (reaching, possible) = neighbour_masks(table, pos);
    let dirs = dirs();
    let mut mask = 0u8;

    for i in 0..dirs.len() {
        let a = 1u8 << i;
        if possible & a == 0 {
            continue;
        }
        for j in (i + 1)..dirs.len() {
            let b = 1u8 << j;
            if possible & b == 0 || reaching & !(a | b) != 0 {
                continue;
            }
            if let Some(c) = shape_for(dirs[i], dirs[j]) {
                if reaching & a != 0
                    && reaching & b != 0
                    && closes_premature_loop(dsu, pos, dirs[i], dirs[j], total)
                {
                    continue;
                }
                mask |= shape_bit(c);
            }
        }
    }

    mask
}

/// Every shape the `.` tile at `pos` may take without contradicting a neighbour
/// or closing a premature loop.
fn legal_shapes(table: &CharTable, dsu: &mut Dsu, pos: TableIdx, total: usize) -> Vec<char> {
    let (reaching, possible) = neighbour_masks(table, pos);
    let dirs = dirs();
    let mut out: Vec<char> = Vec::new();

    for i in 0..dirs.len() {
        let a = 1u8 << i;
        if possible & a == 0 {
            continue;
        }
        for j in (i + 1)..dirs.len() {
            let b = 1u8 << j;
            if possible & b == 0 || reaching & !(a | b) != 0 {
                continue;
            }
            if let Some(c) = shape_for(dirs[i], dirs[j]) {
                if reaching & a != 0
                    && reaching & b != 0
                    && closes_premature_loop(dsu, pos, dirs[i], dirs[j], total)
                {
                    continue;
                }
                if !out.contains(&c) {
                    out.push(c);
                }
            }
        }
    }

    out
}

/// What deduction can say about the `.` tile at a given position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Force {
    /// The tile's neighbourhood already contradicts itself.
    Contradiction,
    /// Exactly one candidate shape survives.
    Forced(char),
    /// Two or more candidates survive, so the tile stays ambiguous.
    Undecided,
}

/// Classifies the `.` tile at `pos` under the current neighbourhood settings.
fn forced_shape(table: &CharTable, dsu: &mut Dsu, pos: TableIdx, total: usize) -> Force {
    let (reaching, possible) = neighbour_masks(table, pos);
    if reaching.count_ones() > 2 || possible.count_ones() < 2 {
        return Force::Contradiction;
    }
    let mask = candidate_mask(table, dsu, pos, total);
    match mask.count_ones() {
        0 => Force::Contradiction,
        1 => match SHAPE_CHARS
            .iter()
            .copied()
            .find(|&c| mask & shape_bit(c) != 0)
        {
            Some(c) => Force::Forced(c),
            None => Force::Contradiction,
        },
        _ => Force::Undecided,
    }
}

/// Runs the deduction fixpoint in place, extending `dsu` as tiles are pinned
/// down; `false` on a local contradiction.
fn propagate(table: &mut CharTable, dsu: &mut Dsu, total: usize) -> bool {
    let mut queue: VecDeque<TableIdx> = table
        .indexed_iter()
        .filter(|(_, c)| **c == '.')
        .map(|((row, col), _)| TableIdx::new(col, row))
        .collect();

    while let Some(pos) = queue.pop_front() {
        if at(table, pos) != Some('.') {
            continue;
        }
        match forced_shape(table, dsu, pos, total) {
            Force::Contradiction => return false,
            Force::Undecided => {}
            Force::Forced(c) => {
                table[into_shape(pos)] = c;
                link(table, dsu, pos);
                for d in dirs() {
                    let neighbour = shift(pos, d);
                    if at(table, neighbour) == Some('.') {
                        queue.push_back(neighbour);
                    }
                }
            }
        }
    }

    true
}

/// Unions `pos` with each of its solid neighbours in `dsu`.
fn link(table: &CharTable, dsu: &mut Dsu, pos: TableIdx) {
    let here = dsu.index(pos);
    for d in dirs() {
        if solid(table, pos, d) {
            let there = dsu.index(shift(pos, d));
            dsu.union(here, there);
        }
    }
}

/// Depth-first completion search; returns the first consistent single-loop grid.
fn search(table: CharTable) -> Option<CharTable> {
    let total = table.iter().filter(|&&c| c != '#').count();
    let dsu = Dsu::build(&table);
    search_from(table, dsu, total)
}

/// [`search`] continuing from a forest that already reflects `table`.
fn search_from(mut table: CharTable, mut dsu: Dsu, total: usize) -> Option<CharTable> {
    if !propagate(&mut table, &mut dsu, total) {
        return None;
    }

    let mut best: Option<(u32, TableIdx)> = None;
    for ((row, col), &c) in table.indexed_iter() {
        if c != '.' {
            continue;
        }
        let pos = TableIdx::new(col, row);
        let count = candidate_mask(&table, &mut dsu, pos, total).count_ones();
        if best.is_none_or(|(n, _)| count < n) {
            best = Some((count, pos));
        }
    }

    let Some((_, pos)) = best else {
        return Some(table);
    };

    for shape in legal_shapes(&table, &mut dsu, pos, total) {
        let mut next = table.clone();
        next[into_shape(pos)] = shape;
        let mut next_dsu = dsu.clone();
        link(&next, &mut next_dsu, pos);
        if let Some(done) = search_from(next, next_dsu, total) {
            return Some(done);
        }
    }

    None
}

impl Parse for Day {
    fn parse<R: BufRead>(mut reader: R) -> Result<Day, AocError> {
        let mut input = String::new();
        reader.read_to_string(&mut input)?;
        // Streaming is deferred: the grid is parsed from the whole buffer.
        let table = parse_char_table(input.as_str()).map_err(AocError::other)?;
        Ok(Day { table })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    const EXAMPLE_A: &str = "F-7\n|#|\nL-J";
    const EXAMPLE_B: &str = "...#..\n......\nF...F.\nL..7..\n......\n...#..";
    const EXAMPLE_C: &str = "..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n.....-...|\n..7#L..|..\n|.........\n..||..-.-.\n..........";

    #[fixture]
    fn example() -> &'static str {
        EXAMPLE_A
    }

    #[fixture]
    fn example_parsed(example: &'static str) -> Day {
        Day::parse(reader(example)).unwrap()
    }

    #[rstest]
    fn parse_example(example: &'static str, example_parsed: Day) {
        assert_eq!(Day::parse(reader(example)).unwrap(), example_parsed);
        assert_eq!(example_parsed.table.dim(), (3, 3));
    }

    #[rstest]
    #[case(EXAMPLE_B, 6, 6)]
    #[case(EXAMPLE_C, 10, 10)]
    fn parse_example_dims(#[case] input: &str, #[case] rows: usize, #[case] cols: usize) {
        let day = Day::parse(reader(input)).unwrap();
        assert_eq!(day.table.dim(), (rows, cols));
    }

    #[rstest]
    #[case(EXAMPLE_A, 50_104)]
    #[case(EXAMPLE_B, 290_521)]
    #[case(EXAMPLE_C, 1_853_455)]
    fn test_part_a(#[case] input: &str, #[case] expected: usize) {
        let day = Day::parse(reader(input)).unwrap();
        assert_eq!(day.part_a(), expected);
    }

    #[rstest]
    #[case(EXAMPLE_B, 662_985)]
    #[case(EXAMPLE_C, 2_663_193)]
    fn test_part_b(#[case] input: &str, #[case] expected: usize) {
        let day = Day::parse(reader(input)).unwrap();
        assert_eq!(day.part_b().unwrap(), expected);
    }
}

aoc_framework::register!(2026, 9, Day);
