//! # Day 4: Perilous Pier

/// Parsed once, then shared by both parts.
pub fn parse(input: &str) -> Vec<&str> {
    input.lines().collect()
}

/// The fewest instructions for a barcode is its shortest period: the smallest `p` where the
/// barcode could be some `p` colors repeated, with `?` matching anything. Summed over barcodes.
pub fn part1(input: &[&str]) -> usize {
    input
        .iter()
        .map(|line| shortest_period(line.as_bytes()))
        .sum()
}

/// Whether repeating some `p` colors could print `barcode`. Positions `p` apart (`i, i+p, i+2p,
/// …`) all get the same instruction, so within each such group every known color must agree.
/// Each one is compared with the group's first known color rather than its neighbour, because
/// a `?` between two different colors would otherwise hide the mismatch.
fn fits(barcode: &[u8], p: usize) -> bool {
    (0..p).all(|start| {
        let mut known = barcode[start..].iter().step_by(p).filter(|&&c| c != b'?');
        match known.next() {
            Some(first) => known.all(|c| c == first),
            None => true, // all `?`: any color works
        }
    })
}

/// The lines are really one barcode broken up by newlines: join them and find its period.
pub fn part2(input: &[&str]) -> usize {
    let barcode = input.concat();
    shortest_period(barcode.as_bytes())
}

/// The smallest `p` that fits. `p` equal to the length always fits, so one is always found.
fn shortest_period(barcode: &[u8]) -> usize {
    (1..=barcode.len()).find(|&p| fits(barcode, p)).unwrap_or(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
"#;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 16);
    }

    /// The fewest instructions for each barcode in the example on its own.
    #[test]
    fn part1_each_barcode() {
        let cases = [
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
        ];
        for (barcode, expected) in cases {
            assert_eq!(part1(&parse(barcode)), expected, "{barcode}");
        }
    }

    const EXAMPLE_2: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE_2)), 16);
    }
}
