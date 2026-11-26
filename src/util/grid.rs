//! A dense 2D grid indexed by [`Point`], for the many puzzles whose input is a character map.
use crate::util::point::Point;
use std::fmt;
use std::ops::{Index, IndexMut};

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Grid<T> {
    pub width: i64,
    pub height: i64,
    pub cells: Vec<T>,
}

impl Grid<u8> {
    /// Parses a rectangular block of text, one byte per cell. Trailing whitespace and `\r` are
    /// ignored.
    pub fn parse(input: &str) -> Self {
        let lines: Vec<&[u8]> = input
            .lines()
            .map(|l| l.trim_end_matches('\r').as_bytes())
            .filter(|l| !l.is_empty())
            .collect();
        let width = lines.first().map_or(0, |l| l.len());
        assert!(
            lines.iter().all(|l| l.len() == width),
            "grid rows have different lengths"
        );
        Grid {
            width: width as i64,
            height: lines.len() as i64,
            cells: lines.concat(),
        }
    }

    /// Like [`Grid::parse`], but rows may have different lengths: short rows are padded with
    /// `fill` to the longest row. Blank lines inside the map are kept as rows; split off any data
    /// that follows the map before calling this.
    pub fn parse_padded(input: &str, fill: u8) -> Self {
        let lines: Vec<&[u8]> = input
            .lines()
            .map(|l| l.trim_end_matches('\r').as_bytes())
            .collect();
        let lines = &lines[..lines
            .iter()
            .rposition(|l| !l.is_empty())
            .map_or(0, |i| i + 1)];
        let width = lines.iter().map(|l| l.len()).max().unwrap_or(0);
        let mut cells = Vec::with_capacity(width * lines.len());
        for line in lines {
            cells.extend_from_slice(line);
            cells.resize(cells.len() + width - line.len(), fill);
        }
        Grid {
            width: width as i64,
            height: lines.len() as i64,
            cells,
        }
    }

    /// Position of the first cell equal to `c`, scanning row by row.
    pub fn find(&self, c: u8) -> Option<Point> {
        self.cells
            .iter()
            .position(|&b| b == c)
            .map(|i| self.point(i))
    }
}

impl<T: Clone> Grid<T> {
    pub fn new(width: i64, height: i64, value: T) -> Self {
        Grid {
            width,
            height,
            cells: vec![value; (width * height) as usize],
        }
    }

    /// A grid of the same size built by applying `f` to every cell, e.g. bytes to digits.
    pub fn map<U>(&self, f: impl FnMut(&T) -> U) -> Grid<U> {
        Grid {
            width: self.width,
            height: self.height,
            cells: self.cells.iter().map(f).collect(),
        }
    }

    /// A grid of the same size filled with `value`, e.g. a `visited` map.
    pub fn same_size_with<U: Clone>(&self, value: U) -> Grid<U> {
        Grid::new(self.width, self.height, value)
    }
}

impl<T> Grid<T> {
    pub fn contains(&self, p: Point) -> bool {
        p.x >= 0 && p.y >= 0 && p.x < self.width && p.y < self.height
    }

    pub fn get(&self, p: Point) -> Option<&T> {
        self.contains(p).then(|| &self.cells[self.index(p)])
    }

    pub fn get_mut(&mut self, p: Point) -> Option<&mut T> {
        if self.contains(p) {
            let i = self.index(p);
            Some(&mut self.cells[i])
        } else {
            None
        }
    }

    /// Builds a grid from cells in row order. `cells.len()` must equal `width * height`.
    pub fn from_cells(width: i64, height: i64, cells: Vec<T>) -> Self {
        assert_eq!(
            cells.len() as i64,
            width * height,
            "cell count doesn't match size"
        );
        Grid {
            width,
            height,
            cells,
        }
    }

    /// Every position, row by row.
    pub fn points(&self) -> Points {
        Points {
            width: self.width,
            next: ORIGIN_POINT,
            end: self.height,
        }
    }

    /// Every position with its cell, row by row.
    pub fn enumerate(&self) -> impl Iterator<Item = (Point, &T)> {
        self.points().zip(&self.cells)
    }

    /// Offset of `p` in [`Grid::cells`], for dense side tables and hot loops. `p` must be inside
    /// the grid.
    pub fn index_of(&self, p: Point) -> usize {
        self.index(p)
    }

    /// The point at offset `i` in [`Grid::cells`].
    pub fn point_of(&self, i: usize) -> Point {
        self.point(i)
    }

    fn index(&self, p: Point) -> usize {
        (p.y * self.width + p.x) as usize
    }

    fn point(&self, i: usize) -> Point {
        Point::new(i as i64 % self.width, i as i64 / self.width)
    }
}

const ORIGIN_POINT: Point = Point::new(0, 0);

/// Iterator over a grid's positions in row order (see [`Grid::points`]). A plain counter rather
/// than nested ranges, so it stays fast in hot loops.
#[derive(Clone, Debug)]
pub struct Points {
    width: i64,
    next: Point,
    end: i64,
}

impl Iterator for Points {
    type Item = Point;

    #[inline]
    fn next(&mut self) -> Option<Point> {
        if self.next.y >= self.end || self.width <= 0 {
            return None;
        }
        let p = self.next;
        self.next.x += 1;
        if self.next.x == self.width {
            self.next = Point::new(0, self.next.y + 1);
        }
        Some(p)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = if self.width <= 0 {
            0
        } else {
            ((self.end - self.next.y) * self.width - self.next.x).max(0) as usize
        };
        (left, Some(left))
    }
}

impl ExactSizeIterator for Points {}

impl<T> Index<Point> for Grid<T> {
    type Output = T;
    fn index(&self, p: Point) -> &T {
        assert!(self.contains(p), "{p:?} is outside the grid");
        &self.cells[self.index(p)]
    }
}

impl<T> IndexMut<Point> for Grid<T> {
    fn index_mut(&mut self, p: Point) -> &mut T {
        assert!(self.contains(p), "{p:?} is outside the grid");
        let i = self.index(p);
        &mut self.cells[i]
    }
}

impl fmt::Display for Grid<u8> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in self.cells.chunks(self.width as usize) {
            writeln!(f, "{}", String::from_utf8_lossy(row))?;
        }
        Ok(())
    }
}

impl fmt::Debug for Grid<u8> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::point::{DOWN, RIGHT};

    #[test]
    fn parse_index_and_find() {
        let mut g = Grid::parse("#.S\r\n..#\n");
        assert_eq!((g.width, g.height), (3, 2));
        assert_eq!(g.find(b'S'), Some(Point::new(2, 0)));
        assert_eq!(g[Point::new(2, 1)], b'#');
        assert_eq!(g.get(Point::new(3, 0)), None);
        g[RIGHT + DOWN] = b'X';
        assert_eq!(g.to_string(), "#.S\n.X#\n");
        assert_eq!(g.points().count(), 6);
        assert_eq!(g.points().len(), 6);
        assert_eq!(g.points().last(), Some(Point::new(2, 1)));
        assert_eq!(g.enumerate().nth(2), Some((Point::new(2, 0), &b'S')));
        assert_eq!(Grid::from_cells(2, 1, vec![1, 2])[Point::new(1, 0)], 2);
        assert_eq!(g.same_size_with(false).cells.len(), 6);
        assert_eq!(
            g.map(|&b| b == b'#').cells,
            [true, false, false, false, false, true]
        );
        assert_eq!(g.point_of(g.index_of(Point::new(1, 1))), Point::new(1, 1));
        let ragged = Grid::parse_padded(
            "ab
a

abc

",
            b' ',
        );
        assert_eq!((ragged.width, ragged.height), (3, 4));
        assert_eq!(
            ragged.to_string(),
            "ab 
a  
   
abc
"
        );
    }
}
