//! # Day 2: Cube Conundrum
//!
//! Parse every game into its draws of coloured cubes. Part 1 keeps games that never exceed the
//! bag's limits; part 2 multiplies the largest count seen for each colour.
use regex::Regex;

pub struct Game {
    id: u32,
    sets: Vec<Vec<CubeSet>>,
}

struct CubeSet {
    amount: u32,
    color: String,
}

pub fn parse(input: &str) -> Vec<Game> {
    let re = Regex::new(r"\d+").unwrap();
    let cubed = Regex::new(r"\d+ \w+").unwrap();
    input
        .lines()
        .map(|l| parse_game(l, &re, &cubed))
        .collect()
}

fn parse_game(l: &str, re: &Regex, cubed: &Regex) -> Game {
    let games = l.split(';');
    let id_str = games.clone().next().unwrap();
    let id = re.find(id_str).unwrap().as_str().parse::<u32>().unwrap();
    let sets = games
        .map(|g| {
            cubed
                .find_iter(g)
                .map(|m| {
                    let (amount, color) = m.as_str().split_once(' ').unwrap();
                    CubeSet {
                        amount: amount.parse().unwrap(),
                        color: color.to_string(),
                    }
                })
                .collect()
        })
        .collect();
    Game { id, sets }
}

pub fn part1(games: &[Game]) -> u32 {
    games.iter().filter(|g| is_valid(g)).map(|g| g.id).sum()
}

pub fn part2(games: &[Game]) -> u32 {
    games.iter().map(min_power).sum()
}

fn is_valid(game: &Game) -> bool {
    game.sets.iter().flatten().all(|cube| {
        let limit = match cube.color.as_str() {
            "red" => 12,
            "green" => 13,
            "blue" => 14,
            _ => u32::MAX,
        };
        cube.amount <= limit
    })
}

fn min_power(game: &Game) -> u32 {
    let mut min_red = 1;
    let mut min_green = 1;
    let mut min_blue = 1;
    for cube in game.sets.iter().flatten() {
        match cube.color.as_str() {
            "red" => min_red = min_red.max(cube.amount),
            "green" => min_green = min_green.max(cube.amount),
            "blue" => min_blue = min_blue.max(cube.amount),
            _ => {}
        }
    }
    min_red * min_blue * min_green
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Game 1: 3 blue, 4 red; 1 red, 2 green, 6 blue; 2 green
Game 2: 1 blue, 2 green; 3 green, 4 blue, 1 red; 1 green, 1 blue
Game 3: 8 green, 6 blue, 20 red; 5 blue, 4 red, 13 green; 5 green, 1 red
Game 4: 1 green, 3 red, 6 blue; 3 green, 6 red; 3 green, 15 blue, 14 red
Game 5: 6 red, 1 blue, 3 green; 2 blue, 1 red, 2 green";

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(EXAMPLE)), 8);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse(EXAMPLE)), 2286);
    }
}
