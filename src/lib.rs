//! # Advent of Code solutions in Rust.
//!
//! Every puzzle from 2015 onwards. Each day module exposes
//! `pub fn part1(input: &str) -> impl Display` and `pub fn part2(input: &str) -> impl Display`.

macro_rules! library {
    ($year:tt $description:literal $($day:tt),*) => {
        #[doc = concat!("# ", $description)]
        pub mod $year {$(pub mod $day;)*}
    }
}

library!(util "Utility modules to handle common recurring Advent of Code patterns."
    ansi, integer, parse, point
);

library!(year2015 "Help Santa by solving puzzles to fix the weather machine's snow function."
    day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25
);

library!(year2016 "Defeat the Easter Bunny to save Christmas."
    day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25
);

library!(year2017 "A technical support callout from the Elves escalates rapidly."
    day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25
);

library!(year2018 "Travel through time to restore the festive timeline."
    day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25
);

library!(year2019 "Rescue Santa from deep space with a solar system voyage."
    day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25, intcode
);

library!(year2020 "What could go wrong trying to enjoy a well deserved vacation?"
    day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25
);

library!(year2021 "Retrieve the keys to Santa's sleigh with an underwater submarine adventure."
    day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25
);

library!(year2022 "Assist the Elves on their annual jungle expedition."
    day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25
);

library!(year2023 "Restore global snow production."
    day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25
);

library!(year2024 "Locate the Chief Historian in time for the big Christmas sleigh launch."
    day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25
);

library!(year2025 "Decorate the North Pole in twelve days."
    day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12
);
