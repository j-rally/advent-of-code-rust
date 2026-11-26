//! # Day 18: Snailfish
//!
//! A snailfish number is stored as its in-order list of (value, depth) leaves. Explodes and
//! splits are then simple list edits, and the magnitude folds adjacent same-depth leaves on a
//! stack.

type Number = Vec<(u32, u32)>;

fn read_input(line: &str) -> Number {
    let mut depth = 0;
    let mut out = Vec::new();
    for b in line.bytes() {
        match b {
            b'[' => depth += 1,
            b']' => depth -= 1,
            b'0'..=b'9' => out.push(((b - b'0') as u32, depth)),
            _ => {}
        }
    }
    out
}

fn reduce(n: &mut Number) {
    loop {
        if let Some(i) = n.iter().position(|&(_, d)| d > 4) {
            let (l, r, d) = (n[i].0, n[i + 1].0, n[i].1);
            if i > 0 {
                n[i - 1].0 += l;
            }
            if i + 2 < n.len() {
                n[i + 2].0 += r;
            }
            n[i] = (0, d - 1);
            n.remove(i + 1);
            continue;
        }
        if let Some(i) = n.iter().position(|&(v, _)| v >= 10) {
            let (v, d) = n[i];
            n[i] = (v / 2, d + 1);
            n.insert(i + 1, (v.div_ceil(2), d + 1));
            continue;
        }
        break;
    }
}

fn add(a: &Number, b: &Number) -> Number {
    let mut n: Number = a.iter().chain(b).map(|&(v, d)| (v, d + 1)).collect();
    reduce(&mut n);
    n
}

fn magnitude(n: &Number) -> u32 {
    let mut stack: Vec<(u32, u32)> = Vec::new();
    for &leaf in n {
        stack.push(leaf);
        while stack.len() >= 2 {
            let (b, db) = stack[stack.len() - 1];
            let (a, da) = stack[stack.len() - 2];
            if da != db {
                break;
            }
            stack.truncate(stack.len() - 2);
            stack.push((3 * a + 2 * b, da - 1));
        }
    }
    stack[0].0
}

fn numbers(input: &str) -> Vec<Number> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(read_input)
        .collect()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    let nums = numbers(input);
    let sum = nums[1..]
        .iter()
        .fold(nums[0].clone(), |acc, n| add(&acc, n));
    magnitude(&sum)
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    let nums = numbers(input);
    let mut best = 0;
    for (i, a) in nums.iter().enumerate() {
        for (j, b) in nums.iter().enumerate() {
            if i != j {
                best = best.max(magnitude(&add(a, b)));
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[[[0,[5,8]],[[1,7],[9,6]]],[[4,[1,2]],[[1,4],2]]]
[[[5,[2,8]],4],[5,[[9,9],0]]]
[6,[[[6,2],[5,6]],[[7,6],[4,7]]]]
[[[6,[0,7]],[0,9]],[4,[9,[9,0]]]]
[[[7,[6,4]],[3,[1,3]]],[[[5,5],1],9]]
[[6,[[7,3],[3,2]]],[[[3,8],[5,7]],4]]
[[[[5,4],[7,7]],8],[[8,3],8]]
[[9,3],[[9,9],[6,[4,9]]]]
[[2,[[7,7],7]],[[5,8],[[9,3],[0,2]]]]
[[[[5,2],5],[8,[3,7]]],[[5,[7,5]],[4,4]]]
";

    #[test]
    fn examples() {
        assert_eq!(
            magnitude(&read_input(
                "[[[[8,7],[7,7]],[[8,6],[7,7]]],[[[0,7],[6,6]],[8,7]]]"
            )),
            3488
        );
        assert_eq!(part1(EXAMPLE).to_string(), "4140");
        assert_eq!(part2(EXAMPLE).to_string(), "3993");
    }
}
