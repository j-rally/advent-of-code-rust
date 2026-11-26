//! # Day 19: Beacon Scanner
//!
//! Scanners that share 12 beacons share at least 66 pairwise squared distances, which cheaply
//! filters candidate pairs. Candidates are aligned by trying all 24 rotations and voting on the
//! translation; a BFS from scanner 0 places every scanner in a common frame.

use rustc_hash::{FxHashMap, FxHashSet};
use std::collections::VecDeque;

type Point = [i32; 3];

fn parse_scanners(input: &str) -> Vec<Vec<Point>> {
    let input = input.replace('\r', "");
    input
        .trim()
        .split("\n\n")
        .map(|block| {
            block
                .lines()
                .skip(1)
                .filter(|l| !l.trim().is_empty())
                .map(|l| {
                    let v: Vec<i32> = l.trim().split(',').map(|s| s.parse().unwrap()).collect();
                    [v[0], v[1], v[2]]
                })
                .collect()
        })
        .collect()
}

/// All 24 proper rotations as (axis permutation, signs).
fn rotations() -> Vec<([usize; 3], [i32; 3])> {
    let perms = [
        ([0, 1, 2], 1),
        ([1, 2, 0], 1),
        ([2, 0, 1], 1),
        ([0, 2, 1], -1),
        ([2, 1, 0], -1),
        ([1, 0, 2], -1),
    ];
    let mut out = Vec::new();
    for (perm, parity) in perms {
        for s in 0..8 {
            let signs = [
                if s & 1 == 0 { 1 } else { -1 },
                if s & 2 == 0 { 1 } else { -1 },
                if s & 4 == 0 { 1 } else { -1 },
            ];
            if parity * signs[0] * signs[1] * signs[2] == 1 {
                out.push((perm, signs));
            }
        }
    }
    out
}

fn rotate(p: &Point, (perm, signs): &([usize; 3], [i32; 3])) -> Point {
    [
        p[perm[0]] * signs[0],
        p[perm[1]] * signs[1],
        p[perm[2]] * signs[2],
    ]
}

fn fingerprint(beacons: &[Point]) -> FxHashSet<i32> {
    let mut set = FxHashSet::default();
    for (i, a) in beacons.iter().enumerate() {
        for b in &beacons[i + 1..] {
            set.insert((0..3).map(|k| (a[k] - b[k]).pow(2)).sum());
        }
    }
    set
}

/// Try to align `other` onto `known` (already in the global frame).
/// Returns the transformed beacons and the scanner position.
fn align(
    known: &[Point],
    other: &[Point],
    rots: &[([usize; 3], [i32; 3])],
) -> Option<(Vec<Point>, Point)> {
    let mut votes: FxHashMap<Point, u32> = FxHashMap::default();
    for rot in rots {
        let rotated: Vec<Point> = other.iter().map(|p| rotate(p, rot)).collect();
        votes.clear();
        for a in known {
            for b in &rotated {
                let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
                let v = votes.entry(d).or_insert(0);
                *v += 1;
                if *v >= 12 {
                    let moved = rotated
                        .iter()
                        .map(|p| [p[0] + d[0], p[1] + d[1], p[2] + d[2]])
                        .collect();
                    return Some((moved, d));
                }
            }
        }
    }
    None
}

pub struct Map {
    beacons: FxHashSet<Point>,
    scanners: Vec<Point>,
}

/// Reads the reports and places every scanner and beacon in scanner 0's frame.
pub fn parse(input: &str) -> Map {
    let scanners = parse_scanners(input);
    let n = scanners.len();
    let prints: Vec<FxHashSet<i32>> = scanners.iter().map(|s| fingerprint(s)).collect();
    let rots = rotations();

    let mut placed: Vec<Option<Vec<Point>>> = vec![None; n];
    let mut positions = vec![[0; 3]; n];
    placed[0] = Some(scanners[0].clone());
    let mut queue = VecDeque::from([0]);
    while let Some(i) = queue.pop_front() {
        for j in 0..n {
            if placed[j].is_some() || prints[i].intersection(&prints[j]).count() < 66 {
                continue;
            }
            if let Some((moved, pos)) = align(placed[i].as_ref().unwrap(), &scanners[j], &rots) {
                placed[j] = Some(moved);
                positions[j] = pos;
                queue.push_back(j);
            }
        }
    }

    let beacons = placed.iter().flatten().flatten().copied().collect();
    Map {
        beacons,
        scanners: positions,
    }
}

pub fn part1(input: &Map) -> impl std::fmt::Display + use<> {
    input.beacons.len()
}

pub fn part2(input: &Map) -> impl std::fmt::Display + use<> {
    let positions = &input.scanners;
    let mut far = 0;
    for a in positions {
        for b in positions {
            far = far.max((0..3).map(|k| (a[k] - b[k]).abs()).sum());
        }
    }
    far
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "--- scanner 0 ---
404,-588,-901
528,-643,409
-838,591,734
390,-675,-793
-537,-823,-458
-485,-357,347
-345,-311,381
-661,-816,-575
-876,649,763
-618,-824,-621
553,345,-567
474,580,667
-447,-329,318
-584,868,-557
544,-627,-890
564,392,-477
455,729,728
-892,524,684
-689,845,-530
423,-701,434
7,-33,-71
630,319,-379
443,580,662
-789,900,-551
459,-707,401

--- scanner 1 ---
686,422,578
605,423,415
515,917,-361
-336,658,858
95,138,22
-476,619,847
-340,-569,-846
567,-361,727
-460,603,-452
669,-402,600
729,430,532
-500,-761,534
-322,571,750
-466,-666,-811
-429,-592,574
-355,545,-477
703,-491,-529
-328,-685,520
413,935,-424
-391,539,-444
586,-435,557
-364,-763,-893
807,-499,-711
755,-354,-619
553,889,-390

--- scanner 2 ---
649,640,665
682,-795,504
-784,533,-524
-644,584,-595
-588,-843,648
-30,6,44
-674,560,763
500,723,-460
609,671,-379
-555,-800,653
-675,-892,-343
697,-426,-610
578,704,681
493,664,-388
-671,-858,530
-667,343,800
571,-461,-707
-138,-166,112
-889,563,-600
646,-828,498
640,759,510
-630,509,768
-681,-892,-333
673,-379,-804
-742,-814,-386
577,-820,562

--- scanner 3 ---
-589,542,597
605,-692,669
-500,565,-823
-660,373,557
-458,-679,-417
-488,449,543
-626,468,-788
338,-750,-386
528,-832,-391
562,-778,733
-938,-730,414
543,643,-506
-524,371,-870
407,773,750
-104,29,83
378,-903,-323
-778,-728,485
426,699,580
-438,-605,-362
-469,-447,-387
509,732,623
647,635,-688
-868,-804,481
614,-800,639
595,780,-596

--- scanner 4 ---
727,592,562
-293,-554,779
441,611,-461
-714,465,-776
-743,427,-804
-660,-479,-426
832,-632,460
927,-485,-438
408,393,-506
466,436,-512
110,16,151
-258,-428,682
-393,719,612
-211,-452,876
808,-476,-593
-575,615,604
-485,667,467
-680,325,-822
-627,-443,-432
872,-547,-609
833,512,582
807,604,487
839,-516,451
891,-625,532
-652,-548,-490
30,-46,-14
";

    #[test]
    fn examples() {
        assert_eq!(rotations().len(), 24);
        assert_eq!(part1(&parse(EXAMPLE)).to_string(), "79");
        assert_eq!(part2(&parse(EXAMPLE)).to_string(), "3621");
    }
}
