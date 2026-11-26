//! # Day 12: Digital Plumber
//!
//! Union-find over the pipe connections: part 1 is the size of program 0's set,
//! part 2 the number of distinct sets.

fn find(parent: &mut [usize], mut x: usize) -> usize {
    while parent[x] != x {
        parent[x] = parent[parent[x]];
        x = parent[x];
    }
    x
}

fn components(input: &str) -> Vec<usize> {
    let lines: Vec<&str> = input.lines().filter(|l| !l.trim().is_empty()).collect();
    let mut parent: Vec<usize> = (0..lines.len()).collect();
    for line in &lines {
        let (a, rest) = line.split_once("<->").unwrap();
        let a: usize = a.trim().parse().unwrap();
        for b in rest.split(',') {
            let b: usize = b.trim().parse().unwrap();
            let (ra, rb) = (find(&mut parent, a), find(&mut parent, b));
            parent[ra] = rb;
        }
    }
    (0..lines.len()).map(|i| find(&mut parent, i)).collect()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    let roots = components(input);
    roots.iter().filter(|&&r| r == roots[0]).count()
}

pub fn part2(input: &str) -> usize {
    let roots = components(input);
    roots.iter().enumerate().filter(|&(i, &r)| i == r).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "0 <-> 2
1 <-> 1
2 <-> 0, 3, 4
3 <-> 2, 4
4 <-> 2, 3, 6
5 <-> 6
6 <-> 4, 5
";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE), 6);
        assert_eq!(part2(EXAMPLE), 2);
    }
}
