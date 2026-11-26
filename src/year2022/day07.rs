//! # Day 7: No Space Left On Device
//!
//! Replay the terminal session with a stack of directory sizes; popping a directory
//! adds its total to the parent and records it.

fn sizes(input: &str) -> Vec<u64> {
    let mut stack: Vec<u64> = Vec::new();
    let mut done = Vec::new();
    for line in input.lines().map(str::trim) {
        if line == "$ cd .." {
            let s = stack.pop().unwrap();
            done.push(s);
            *stack.last_mut().unwrap() += s;
        } else if line == "$ cd /" {
            while stack.len() > 1 {
                let s = stack.pop().unwrap();
                done.push(s);
                *stack.last_mut().unwrap() += s;
            }
            if stack.is_empty() {
                stack.push(0);
            }
        } else if line.starts_with("$ cd ") {
            stack.push(0);
        } else if let Some(n) = line.split(' ').next().and_then(|w| w.parse::<u64>().ok()) {
            *stack.last_mut().unwrap() += n;
        }
    }
    while let Some(s) = stack.pop() {
        done.push(s);
        if let Some(p) = stack.last_mut() {
            *p += s;
        }
    }
    done
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    sizes(input).iter().filter(|&&s| s <= 100_000).sum::<u64>()
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    let s = sizes(input);
    let root = *s.last().unwrap();
    let need = root - 40_000_000;
    *s.iter().filter(|&&x| x >= need).min().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "$ cd /
$ ls
dir a
14848514 b.txt
8504156 c.dat
dir d
$ cd a
$ ls
dir e
29116 f
2557 g
62596 h.lst
$ cd e
$ ls
584 i
$ cd ..
$ cd ..
$ cd d
$ ls
4060174 j
8033020 d.log
5626152 d.ext
7214296 k
";

    #[test]
    fn example() {
        assert_eq!(part1(EXAMPLE).to_string(), "95437");
        assert_eq!(part2(EXAMPLE).to_string(), "24933642");
    }
}
