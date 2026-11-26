use aoc::year2019::day05::*;

const LARGER: &str = "3,21,1008,21,8,20,1005,20,22,107,8,21,20,1006,20,31,1106,0,36,98,0,0,1002,21,125,20,4,20,1105,1,46,104,999,1105,1,46,1101,1000,1,20,4,20,1105,1,46,98,99";

#[test]
fn echo_test() {
    assert_eq!(part1("3,0,4,0,99"), 1);
    assert_eq!(part2("3,0,4,0,99"), 5);
}

#[test]
fn compare_test() {
    assert_eq!(diagnostic("3,9,8,9,10,9,4,9,99,-1,8", 8), 1);
    assert_eq!(diagnostic("3,3,1107,-1,8,3,4,3,99", 9), 0);
    assert_eq!(diagnostic(LARGER, 7), 999);
    assert_eq!(diagnostic(LARGER, 8), 1000);
    assert_eq!(part2(LARGER), 999);
}
