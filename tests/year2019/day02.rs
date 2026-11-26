use aoc::year2019::day02::*;

#[test]
fn execute_test() {
    assert_eq!(execute("1,9,10,3,2,3,11,0,99,30,40,50"), 3500);
    assert_eq!(execute("1,1,1,4,99,5,6,0,99"), 30);
}
