//! # Day 25: Four-Dimensional Adventure
//!
//! Union-find over all pairs of points within Manhattan distance 3; the answer is the number
//! of disjoint sets.
use crate::util::parse::*;

fn find(parent: &mut [usize], mut x: usize) -> usize {
    while parent[x] != x {
        parent[x] = parent[parent[x]];
        x = parent[x];
    }
    x
}

pub fn parse(input: &str) -> Vec<[i32; 4]> {
    let nums: Vec<i32> = input.iter_signed().collect();
    nums.chunks_exact(4)
        .map(|c| [c[0], c[1], c[2], c[3]])
        .collect()
}

pub fn part1(points: &[[i32; 4]]) -> usize {
    let mut parent: Vec<usize> = (0..points.len()).collect();
    let mut sets = points.len();
    for i in 0..points.len() {
        for j in i + 1..points.len() {
            let d: i32 = (0..4).map(|k| (points[i][k] - points[j][k]).abs()).sum();
            if d <= 3 {
                let (a, b) = (find(&mut parent, i), find(&mut parent, j));
                if a != b {
                    parent[a] = b;
                    sets -= 1;
                }
            }
        }
    }
    sets
}

pub fn part2(_: &[[i32; 4]]) -> &'static str {
    "Merry Christmas!"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let ex1 =
            " 0,0,0,0\n 3,0,0,0\n 0,3,0,0\n 0,0,3,0\n 0,0,0,3\n 0,0,0,6\n 9,0,0,0\n12,0,0,0\n";
        let ex2 = "-1,2,2,0\n0,0,2,-2\n0,0,0,-2\n-1,2,0,0\n-2,-2,-2,2\n3,0,2,-1\n-1,3,2,2\n-1,0,-1,0\n0,2,1,-2\n3,0,0,0\n";
        let ex3 = "1,-1,0,1\n2,0,-1,0\n3,2,-1,0\n0,0,3,1\n0,0,-1,-1\n2,3,-2,0\n-2,2,0,0\n2,-2,0,-1\n1,-1,0,-1\n3,2,0,2\n";
        let ex4 = "1,-1,-1,-2\n-2,-2,0,1\n0,2,1,3\n-2,3,-2,1\n0,2,3,-2\n-1,-1,1,-2\n0,-2,-1,0\n-2,2,3,-1\n1,2,2,0\n-1,-2,0,-2\n";
        assert_eq!(part1(&parse(ex1)), 2);
        assert_eq!(part1(&parse(ex2)), 4);
        assert_eq!(part1(&parse(ex3)), 3);
        assert_eq!(part1(&parse(ex4)), 8);
        assert_eq!(part2(&parse(ex4)), "Merry Christmas!");
    }
}
