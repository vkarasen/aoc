use ndarray::{Array2, Ix2};

use vek::vec::repr_c::Vec2;

pub type CharTable = Array2<char>;

pub type TableIdx = Vec2<usize>;

pub type TableDir = Vec2<isize>;

/// Parses a rectangular block of text into a `char` table.
///
/// # Errors
///
/// Returns [`crate::CoreError::Parse`] when the lines are not all the same
/// length, so the character count does not match the `(height, width)` shape.
pub fn parse_char_table(input: &str) -> Result<CharTable, crate::CoreError> {
    parse_table::<char>(input)
}

/// Parses a rectangular block of text into a table of `T`, one cell per char.
///
/// The width is taken from the first non-empty line; every line must then have
/// the same number of characters. Convert each character with [`TryFrom`] to
/// keep the cell type as small as the puzzle allows.
///
/// # Errors
///
/// Returns [`crate::CoreError::Parse`] when a character cannot be converted (the
/// message names the character and its `(row, column)` position), or when the
/// lines are not all the same length, so the character count does not match the
/// `(height, width)` shape.
pub fn parse_table<T>(input: &str) -> Result<Array2<T>, crate::CoreError>
where
    T: TryFrom<char>,
    T::Error: std::fmt::Display,
{
    let mut height = 0;
    let mut width = 0;
    let mut arr = Vec::new();

    for line in input.lines() {
        height += 1;
        if width == 0 {
            width = line.len();
        }
        arr.extend(line.chars());
    }
    let cells = arr
        .into_iter()
        .enumerate()
        .map(|(i, c)| {
            T::try_from(c).map_err(|e| {
                let (row, col) = (i / width.max(1), i % width.max(1));
                crate::CoreError::Parse(format!("unexpected {c:?} at ({row}, {col}): {e}"))
            })
        })
        .collect::<Result<Vec<T>, crate::CoreError>>()?;
    let table = Array2::from_shape_vec((height, width), cells)
        .map_err(|e| crate::CoreError::Parse(e.to_string()))?;
    Ok(table)
}

#[must_use]
pub fn into_shape(idx: TableIdx) -> Ix2 {
    let (a, b) = idx.yx().into_tuple();
    Ix2(a, b)
}

#[must_use]
pub fn into_idx(shape: Ix2) -> TableIdx {
    TableIdx {
        x: shape[1],
        y: shape[0],
    }
}

#[must_use]
pub fn from_pattern(p: (usize, usize)) -> TableIdx {
    into_idx(Ix2(p.0, p.1))
}

#[must_use]
pub fn shift(idx: TableIdx, step: TableDir) -> TableIdx {
    (idx.as_::<isize>() + step).as_()
}

/// Steps `scale` cells from `origin` along `dir`, keeping it on the non-negative
/// quadrant.
///
/// Returns `None` when the result would be negative; a position past the far
/// edge is still `Some`, so the caller's `table.get` is what rejects it.
#[must_use]
pub fn offset(origin: TableIdx, dir: TableDir, scale: isize) -> Option<TableIdx> {
    let pos = origin.as_::<isize>() + dir * scale;
    if pos.x < 0 || pos.y < 0 {
        return None;
    }
    Some(pos.as_::<usize>())
}

#[derive(Debug)]
pub struct Ray<'a, A> {
    table: &'a Array2<A>,
    coord: TableIdx,
    direction: TableDir,
}

impl<'a, A> Iterator for Ray<'a, A> {
    type Item = (TableIdx, &'a A);

    fn next(&mut self) -> Option<Self::Item> {
        let cur = self.table.get(into_shape(self.coord))?;

        let retpos = self.coord;

        self.coord = shift(self.coord, self.direction);

        Some((retpos, cur))
    }
}

#[must_use]
pub fn cast_ray<A>(table: &Array2<A>, origin: TableIdx, direction: TableDir) -> Ray<'_, A> {
    Ray {
        table,
        coord: origin,
        direction,
    }
}

pub struct PPCharTable<'a>(&'a CharTable);

impl std::fmt::Debug for PPCharTable<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut ret = String::new();
        ret.push('\n');
        for row in self.0.rows() {
            ret.extend(row);
            ret.push('\n');
        }
        write!(f, "{ret}")
    }
}

impl<'a> From<&'a CharTable> for PPCharTable<'a> {
    fn from(table: &'a CharTable) -> Self {
        Self(table)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    use ndarray::arr2;

    #[fixture]
    fn rect_table() -> CharTable {
        arr2(&[['A', 'B', 'C'], ['D', 'E', 'F']])
    }

    #[rstest]
    #[case(TableIdx::new(0, 0), TableDir::new(0, 1), "AD")]
    #[case(TableIdx::new(0, 0), TableDir::new(1, 1), "AE")]
    #[case(TableIdx::new(0, 0), TableDir::new(1, 0), "ABC")]
    fn test_rays(
        rect_table: CharTable,
        #[case] origin: TableIdx,
        #[case] direction: TableDir,
        #[case] expected: &str,
    ) {
        let ray: String = cast_ray(&rect_table, origin, direction)
            .map(|(_, c)| *c)
            .collect();

        assert_eq!(&ray, expected);
    }
}
