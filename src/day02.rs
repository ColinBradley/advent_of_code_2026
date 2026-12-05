//! Day 2: https://adventofcode.com/2026/day/2

use std::cmp::Reverse;

pub fn part1(input: &str) -> u64 {
    let mut current = 0;
    let mut distance = 0;

    for next in input.chars() {
        let next = get_character_index(next);

        distance += (next + 5 - current) % 6 + 1;

        current = next;
    }

    distance
}

pub fn part2(input: &str) -> u64 {
    let mut characters = input.chars().collect::<Vec<_>>();

    characters.sort_by_key(|v| Reverse((get_character_index(*v) + 5) % 6));

    part1(&characters.iter().collect::<String>())
}

pub fn part2_smart(input: &str) -> u64 {
    let n = input.chars().count() as u64;
    match input
        .chars()
        .map(get_character_index)
        .filter(|&i| i != 0)
        .min()
    {
        Some(m) => 6 * n - (6 - m),
        None => 6 * n,
    }
}

fn get_character_index(character: char) -> u64 {
    match character {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("unknown"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Your puzzle input, baked into the test binary at compile time.
    const INPUT: &str = include_str!("../inputs/day02.txt");

    #[test]
    fn part1_example() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn part1_input() {
        assert_eq!(part1(INPUT), 3337);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
        assert_eq!(part2_smart("rybryb"), 32);
        assert_eq!(part2_smart("vrvbvg"), 33);
        assert_eq!(part2_smart("groovyyoyo"), 55);
        assert_eq!(part2_smart("roygbvroygbvroygbv"), 103);
    }

    #[test]
    fn part2_input() {
        assert_eq!(part2(INPUT), 5539);
        assert_eq!(part2_smart(INPUT), 5539);
    }
}
