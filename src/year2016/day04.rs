//! # Day 4: Security Through Obscurity
//!
//! Count letters, sort by (count desc, letter asc) to build the checksum.
//! Part 2 shift-decrypts real rooms and looks for "northpole".

pub struct Room<'a> {
    name: &'a str,
    id: u32,
    checksum: &'a str,
}

pub fn parse(input: &str) -> Vec<Room<'_>> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|line| {
            let (rest, checksum) = line.trim_end_matches(']').split_once('[').unwrap();
            let (name, id) = rest.rsplit_once('-').unwrap();
            Room {
                name,
                id: id.parse().unwrap(),
                checksum,
            }
        })
        .collect()
}

pub fn part1(rooms: &[Room<'_>]) -> u32 {
    rooms.iter().filter(|r| is_real(r)).map(|r| r.id).sum()
}

pub fn part2(rooms: &[Room<'_>]) -> u32 {
    rooms
        .iter()
        .filter(|r| is_real(r))
        .find(|r| decrypt(r).contains("northpole"))
        .unwrap()
        .id
}

fn is_real(room: &Room<'_>) -> bool {
    let mut counts = [0i32; 26];
    for b in room.name.bytes().filter(u8::is_ascii_lowercase) {
        counts[(b - b'a') as usize] += 1;
    }
    let mut letters: Vec<usize> = (0..26).collect();
    letters.sort_by_key(|&i| (-counts[i], i));
    let sum: String = letters[..5]
        .iter()
        .map(|&i| (b'a' + i as u8) as char)
        .collect();
    sum == room.checksum
}

fn decrypt(room: &Room<'_>) -> String {
    room.name
        .bytes()
        .map(|b| {
            if b == b'-' {
                ' '
            } else {
                (b'a' + (((b - b'a') as u32 + room.id) % 26) as u8) as char
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let ex = "aaaaa-bbb-z-y-x-123[abxyz]\na-b-c-d-e-f-g-h-987[abcde]\nnot-a-real-room-404[oarel]\ntotally-real-room-200[decoy]\n";
        assert_eq!(part1(&parse(ex)), 1514);
        let rooms = parse("qzmt-zixmtkozy-ivhz-343[abcde]");
        assert_eq!(decrypt(&rooms[0]), "very encrypted name");
    }
}
