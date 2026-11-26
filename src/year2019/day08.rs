//! # Day 8: Space Image Format
//!
//! Splits the digits into 25x6 layers; part 2 composites the first non-transparent pixel
//! and reads the letters with the shared OCR.
use crate::util::ocr::recognize;

const WIDTH: usize = 25;
const HEIGHT: usize = 6;

/// The image's pixel digits, as ASCII bytes.
pub fn parse(input: &str) -> Vec<u8> {
    input.trim().as_bytes().to_vec()
}

pub fn part1(data: &[u8]) -> usize {
    let layer = data
        .chunks(WIDTH * HEIGHT)
        .min_by_key(|l| l.iter().filter(|&&b| b == b'0').count())
        .unwrap();
    let count = |d| layer.iter().filter(|&&b| b == d).count();
    count(b'1') * count(b'2')
}

/// Composite all layers; `true` means a white pixel.
fn render(data: &[u8], width: usize, height: usize) -> Vec<Vec<bool>> {
    let size = width * height;
    (0..height)
        .map(|y| {
            (0..width)
                .map(|x| {
                    let i = y * width + x;
                    data.chunks(size).map(|l| l[i]).find(|&b| b != b'2') == Some(b'1')
                })
                .collect()
        })
        .collect()
}

pub fn part2(data: &[u8]) -> String {
    recognize(&render(data, WIDTH, HEIGHT))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let img = render(&parse("0222112222120000"), 2, 2);
        assert_eq!(img, vec![vec![false, true], vec![true, false]]);
    }

    #[test]
    fn decodes_letters() {
        // Two 6-pixel-high letters, laid out as one 10x6 layer.
        let rows = [
            "1001011110",
            "1001010000",
            "1111011100",
            "1001010000",
            "1001010000",
            "1001011110",
        ];
        let data = parse(&rows.concat());
        assert_eq!(recognize(&render(&data, 10, 6)), "HE");
    }
}
