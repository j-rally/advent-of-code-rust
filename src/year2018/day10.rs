//! # Day 10: The Stars Align
//!
//! The message appears when the points' bounding box is at its smallest height. A coarse
//! estimate from the fastest and slowest vertical movers is refined by local search; the
//! 6x10 letters are then decoded with the shared OCR.
use crate::util::ocr::recognize_points;
use crate::util::parse::*;

/// Position x, y then velocity x, y.
type Star = [i64; 4];

pub struct Sky {
    stars: Vec<Star>,
    /// Seconds until the message appears.
    time: i64,
}

pub fn parse(input: &str) -> Sky {
    let nums: Vec<i64> = input.iter_signed().collect();
    let stars: Vec<Star> = nums
        .chunks_exact(4)
        .map(|c| [c[0], c[1], c[2], c[3]])
        .collect();
    let time = solve(&stars);
    Sky { stars, time }
}

fn height(stars: &[Star], t: i64) -> i64 {
    let ys = stars.iter().map(|s| s[1] + s[3] * t);
    let (lo, hi) = ys.fold((i64::MAX, i64::MIN), |(lo, hi), y| (lo.min(y), hi.max(y)));
    hi - lo
}

fn solve(stars: &[Star]) -> i64 {
    let fast = stars.iter().max_by_key(|s| s[3]).unwrap();
    let slow = stars.iter().min_by_key(|s| s[3]).unwrap();
    let dv = fast[3] - slow[3];
    let mut t = if dv > 0 {
        ((slow[1] - fast[1]) / dv).max(0)
    } else {
        0
    };
    while t > 0 && height(stars, t - 1) <= height(stars, t) {
        t -= 1;
    }
    while height(stars, t + 1) < height(stars, t) {
        t += 1;
    }
    t
}

pub fn part1(sky: &Sky) -> String {
    let t = sky.time;
    recognize_points(sky.stars.iter().map(|s| (s[0] + s[2] * t, s[1] + s[3] * t)))
}

pub fn part2(sky: &Sky) -> i64 {
    sky.time
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
position=< 9,  1> velocity=< 0,  2>
position=< 7,  0> velocity=<-1,  0>
position=< 3, -2> velocity=<-1,  1>
position=< 6, 10> velocity=<-2, -1>
position=< 2, -4> velocity=< 2,  2>
position=<-6, 10> velocity=< 2, -2>
position=< 1,  8> velocity=< 1, -1>
position=< 1,  7> velocity=< 1,  0>
position=<-3, 11> velocity=< 1, -2>
position=< 7,  6> velocity=<-1, -1>
position=<-2,  3> velocity=< 1,  0>
position=<-4,  3> velocity=< 2,  0>
position=<10, -3> velocity=<-1,  1>
position=< 5, 11> velocity=< 1, -2>
position=< 4,  7> velocity=< 0, -1>
position=< 8, -2> velocity=< 0,  1>
position=<15,  0> velocity=<-2,  0>
position=< 1,  6> velocity=< 1,  0>
position=< 8,  9> velocity=< 0, -1>
position=< 3,  3> velocity=<-1,  1>
position=< 0,  5> velocity=< 0, -1>
position=<-2,  2> velocity=< 2,  0>
position=< 5, -2> velocity=< 1,  2>
position=< 1,  4> velocity=< 2,  1>
position=<-2,  7> velocity=< 2, -2>
position=< 3,  6> velocity=<-1, -1>
position=< 5,  0> velocity=< 1,  0>
position=<-6,  0> velocity=< 2,  0>
position=< 5,  9> velocity=< 1, -2>
position=<14,  7> velocity=<-2,  0>
position=<-3,  6> velocity=< 2, -1>
";

    #[test]
    fn examples() {
        assert_eq!(part2(&parse(EXAMPLE)), 3);
    }
}
