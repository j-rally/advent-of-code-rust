//! 2D integer points and directions, as used by almost every grid puzzle.
//!
//! `y` grows downwards, matching how puzzle input is read line by line, so [`UP`] is `(0, -1)`.
use std::ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Point {
    pub x: i64,
    pub y: i64,
}

pub const ORIGIN: Point = Point::new(0, 0);
pub const UP: Point = Point::new(0, -1);
pub const DOWN: Point = Point::new(0, 1);
pub const LEFT: Point = Point::new(-1, 0);
pub const RIGHT: Point = Point::new(1, 0);
/// The four orthogonal directions, clockwise from up.
pub const ORTHOGONAL: [Point; 4] = [UP, RIGHT, DOWN, LEFT];
/// All eight neighbouring directions, clockwise from up.
pub const DIAGONAL: [Point; 8] = [
    UP,
    Point::new(1, -1),
    RIGHT,
    Point::new(1, 1),
    DOWN,
    Point::new(-1, 1),
    LEFT,
    Point::new(-1, -1),
];

impl Point {
    pub const fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }

    pub fn manhattan_distance(&self, other: &Self) -> i64 {
        (self.x - other.x).abs() + (self.y - other.y).abs()
    }

    /// Rotates a direction 90° clockwise (on screen, with `y` pointing down).
    pub fn clockwise(self) -> Self {
        Self::new(-self.y, self.x)
    }

    /// Rotates a direction 90° counter-clockwise (on screen, with `y` pointing down).
    pub fn counter_clockwise(self) -> Self {
        Self::new(self.y, -self.x)
    }

    /// The four orthogonal neighbours.
    pub fn neighbors(self) -> impl Iterator<Item = Point> {
        ORTHOGONAL.into_iter().map(move |d| self + d)
    }

    /// All eight neighbours, including diagonals.
    pub fn all_neighbors(self) -> impl Iterator<Item = Point> {
        DIAGONAL.into_iter().map(move |d| self + d)
    }

    /// Direction for any of `^ v < >`, `U D L R` or `N S W E`.
    ///
    /// Accepts all three alphabets, so only use it on bytes known to be directions: for example a
    /// regex's leading `^` would be read as [`UP`]. Prefer [`Point::from_arrow`],
    /// [`Point::from_letter`] or [`Point::from_compass`] when the input uses one alphabet.
    pub fn from_direction(c: u8) -> Option<Self> {
        match c {
            b'^' | b'U' | b'N' => Some(UP),
            b'v' | b'D' | b'S' => Some(DOWN),
            b'<' | b'L' | b'W' => Some(LEFT),
            b'>' | b'R' | b'E' => Some(RIGHT),
            _ => None,
        }
    }

    /// Direction for an arrow: `^ v < >`.
    pub fn from_arrow(c: u8) -> Option<Self> {
        b"^v<>"
            .contains(&c)
            .then(|| Self::from_direction(c))
            .flatten()
    }

    /// Direction for a letter: `U D L R`.
    pub fn from_letter(c: u8) -> Option<Self> {
        b"UDLR"
            .contains(&c)
            .then(|| Self::from_direction(c))
            .flatten()
    }

    /// Direction for a compass point: `N S W E`.
    pub fn from_compass(c: u8) -> Option<Self> {
        b"NSWE"
            .contains(&c)
            .then(|| Self::from_direction(c))
            .flatten()
    }

    /// Index of this direction in [`ORTHOGONAL`] (up 0, right 1, down 2, left 3), handy for
    /// per-direction tables and bitmasks.
    pub fn direction_index(self) -> Option<usize> {
        ORTHOGONAL.iter().position(|&d| d == self)
    }
}

impl Add for Point {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl AddAssign for Point {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Sub for Point {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl SubAssign for Point {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl Mul<i64> for Point {
    type Output = Self;
    fn mul(self, rhs: i64) -> Self {
        Self::new(self.x * rhs, self.y * rhs)
    }
}

impl Neg for Point {
    type Output = Self;
    fn neg(self) -> Self {
        Self::new(-self.x, -self.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotation_and_arithmetic() {
        assert_eq!(UP.clockwise(), RIGHT);
        assert_eq!(RIGHT.counter_clockwise(), UP);
        assert_eq!(Point::new(2, 3) + LEFT * 2, Point::new(0, 3));
        assert_eq!(ORIGIN.neighbors().count(), 4);
        assert_eq!(Point::new(1, 1).manhattan_distance(&Point::new(-2, 5)), 7);
        assert_eq!(Point::from_compass(b'^'), None);
        assert_eq!(Point::from_arrow(b'^'), Some(UP));
        assert_eq!(Point::from_letter(b'L'), Some(LEFT));
        assert_eq!(LEFT.direction_index(), Some(3));
    }
}
