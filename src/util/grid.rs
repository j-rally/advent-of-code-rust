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

    /// Every position, row by row.
    pub fn points(&self) -> impl Iterator<Item = Point> + use<T> {
        let (w, h) = (self.width, self.height);
        (0..h).flat_map(move |y| (0..w).map(move |x| Point::new(x, y)))
    }

    fn index(&self, p: Point) -> usize {
        (p.y * self.width + p.x) as usize
    }

    fn point(&self, i: usize) -> Point {
        Point::new(i as i64 % self.width, i as i64 / self.width)
    }
}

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
        assert_eq!(g.same_size_with(false).cells.len(), 6);
    }
}
