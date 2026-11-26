//! # Day 16: Packet Decoder
//!
//! Expand the hex to a bit vector and parse packets recursively, returning the version sum and
//! the evaluated value of each packet together.

struct Reader {
    bits: Vec<u8>,
    pos: usize,
}

impl Reader {
    fn new(input: &str) -> Self {
        let bits = input
            .trim()
            .chars()
            .flat_map(|c| {
                let v = c.to_digit(16).unwrap() as u8;
                (0..4).rev().map(move |i| v >> i & 1)
            })
            .collect();
        Reader { bits, pos: 0 }
    }

    fn read(&mut self, n: usize) -> u64 {
        let mut v = 0;
        for _ in 0..n {
            v = v << 1 | self.bits[self.pos] as u64;
            self.pos += 1;
        }
        v
    }

    /// Returns (version sum, value).
    fn packet(&mut self) -> (u64, u64) {
        let mut version = self.read(3);
        let type_id = self.read(3);
        if type_id == 4 {
            let mut value = 0;
            loop {
                let more = self.read(1);
                value = value << 4 | self.read(4);
                if more == 0 {
                    return (version, value);
                }
            }
        }
        let mut values = Vec::new();
        if self.read(1) == 0 {
            let len = self.read(15) as usize;
            let end = self.pos + len;
            while self.pos < end {
                let (v, x) = self.packet();
                version += v;
                values.push(x);
            }
        } else {
            for _ in 0..self.read(11) {
                let (v, x) = self.packet();
                version += v;
                values.push(x);
            }
        }
        let value = match type_id {
            0 => values.iter().sum(),
            1 => values.iter().product(),
            2 => *values.iter().min().unwrap(),
            3 => *values.iter().max().unwrap(),
            5 => (values[0] > values[1]) as u64,
            6 => (values[0] < values[1]) as u64,
            7 => (values[0] == values[1]) as u64,
            _ => unreachable!(),
        };
        (version, value)
    }
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    Reader::new(input).packet().0
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    Reader::new(input).packet().1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1("8A004A801A8002F478").to_string(), "16");
        assert_eq!(part1("620080001611562C8802118E34").to_string(), "12");
        assert_eq!(part1("C0015000016115A2E0802F182340").to_string(), "23");
        assert_eq!(part1("A0016C880162017C3686B18A3D4780").to_string(), "31");
        assert_eq!(part2("C200B40A82").to_string(), "3");
        assert_eq!(part2("04005AC33890").to_string(), "54");
        assert_eq!(part2("880086C3E88112").to_string(), "7");
        assert_eq!(part2("CE00C43D881120").to_string(), "9");
        assert_eq!(part2("D8005AC2A8F0").to_string(), "1");
        assert_eq!(part2("F600BC2D8F").to_string(), "0");
        assert_eq!(part2("9C005AC2F8F0").to_string(), "0");
        assert_eq!(part2("9C0141080250320F1802104A08").to_string(), "1");
    }
}
