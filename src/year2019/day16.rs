//! # Day 16: Flawed Frequency Transmission
//!
//! Part 1 applies the pattern using prefix sums over runs of equal coefficients.
//! Part 2's offset lies in the second half, where each digit is just the suffix sum mod 10.

pub fn parse(input: &str) -> Vec<i32> {
    input.trim().bytes().map(|b| (b - b'0') as i32).collect()
}

fn phase(signal: &[i32]) -> Vec<i32> {
    let n = signal.len();
    let mut prefix = vec![0i32; n + 1];
    for i in 0..n {
        prefix[i + 1] = prefix[i] + signal[i];
    }
    let range = |a: usize, b: usize| prefix[b.min(n)] - prefix[a.min(n)];
    (0..n)
        .map(|i| {
            let k = i + 1;
            let mut total = 0;
            // Coefficient +1 on [k-1, 2k-1), -1 on [3k-1, 4k-1), repeating every 4k.
            let mut start = k - 1;
            while start < n {
                total += range(start, start + k);
                total -= range(start + 2 * k, start + 3 * k);
                start += 4 * k;
            }
            (total % 10).abs()
        })
        .collect()
}

fn first8(signal: &[i32]) -> String {
    signal[..8].iter().map(|d| d.to_string()).collect()
}

fn fft(digits: &[i32], phases: usize) -> String {
    let mut signal = digits.to_vec();
    for _ in 0..phases {
        signal = phase(&signal);
    }
    first8(&signal)
}

pub fn part1(digits: &[i32]) -> String {
    fft(digits, 100)
}

pub fn part2(base: &[i32]) -> String {
    let offset = base[..7]
        .iter()
        .fold(0usize, |acc, &d| acc * 10 + d as usize);
    let total = base.len() * 10_000;
    assert!(offset * 2 >= total, "offset must lie in the second half");
    let mut tail: Vec<i32> = (offset..total).map(|i| base[i % base.len()]).collect();
    for _ in 0..100 {
        let mut sum = 0;
        for d in tail.iter_mut().rev() {
            sum += *d;
            if sum >= 10 {
                sum -= 10;
            }
            *d = sum;
        }
    }
    first8(&tail)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(fft(&parse("12345678"), 4), "01029498");
        assert_eq!(
            part1(&parse("80871224585914546619083218645595")),
            "24176176"
        );
        assert_eq!(
            part1(&parse("19617804207202209144916044189917")),
            "73745418"
        );
        assert_eq!(
            part2(&parse("03036732577212944063491565474664")),
            "84462026"
        );
        assert_eq!(
            part2(&parse("02935109699940807407585447034323")),
            "78725270"
        );
    }
}
