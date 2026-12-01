//! # Day 9: Disk Fragmenter
//!
//! Expands the disk map into one entry per block (`-1` for free space). Part 1 moves single
//! blocks from the end into the first gap; part 2 moves whole files, highest ID first, into the
//! leftmost gap that fits.

/// The expanded disk: the file ID of each block, or `-1` when free.
pub fn parse(input: &str) -> Vec<i128> {
    let mut output = Vec::new();
    let digits = input.lines().next().unwrap().bytes().map(|c| c - b'0');
    for (i, c) in digits.enumerate() {
        let value = if i % 2 == 0 { (i / 2) as i128 } else { -1 };
        output.extend(std::iter::repeat_n(value, c as usize));
    }
    output
}

pub fn part1(disk: &[i128]) -> i128 {
    let mut output = disk.to_vec();
    process_output_part1(&mut output);
    calculate_sum(&output)
}

pub fn part2(disk: &[i128]) -> i128 {
    let mut output = disk.to_vec();
    process_output_part2(&mut output);
    calculate_sum(&output)
}

fn process_output_part1(output: &mut Vec<i128>) {
    let mut i = 0;
    while i < output.len() {
        if output[i] == -1 {
            let pos = output
                .iter()
                .rposition(|x| *x != -1)
                .expect("no more values");
            if pos < i {
                output.retain(|&x| x != -1);
                break;
            }
            output[i] = output.remove(pos);
        }
        i += 1;
    }
}

fn process_output_part2(output: &mut [i128]) {
    let mut i = output.len() - 1;
    while i > 0 {
        if output[i] == -1 {
            i -= 1;
            continue;
        }

        let block_len = output
            .iter()
            .rev()
            .skip(output.len() - i)
            .take_while(|&&x| x == output[i])
            .count()
            + 1;

        let mut j = 0;
        while j < i {
            if output[j] == -1 {
                let free_space_len = output.iter().skip(j).take_while(|&&x| x == -1).count();
                if free_space_len >= block_len {
                    for k in 0..block_len {
                        output[j + k] = output[i];
                    }
                    for k in 0..block_len {
                        output[i - k] = -1;
                    }
                    break;
                }
            }
            j += 1;
        }
        i = i.saturating_sub(block_len)
    }
}

fn calculate_sum(output: &[i128]) -> i128 {
    output
        .iter()
        .enumerate()
        .filter(|&(_, &x)| x != -1)
        .map(|(i, &c)| i as i128 * c)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "2333133121414131402";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 1928);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 2858);
    }
}
