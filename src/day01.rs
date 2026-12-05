//! Day 1: https://adventofcode.com/2026/day/1

use std::collections::HashMap;

pub fn part1(input: &str) -> u64 {
    solve(input, Order::MostCommon)
}

pub fn part2(input: &str) -> u64 {
    solve(input, Order::LeastCommon)
}

fn solve(input: &str, order: Order) -> u64 {
    let mut count_by_numbers = HashMap::<u64, u32>::new();

    for number in input.lines().filter_map(|v| v.trim().parse::<u64>().ok()) {
        *count_by_numbers.entry(number).or_default() += 1;
    }

    let mut numbers_with_count = count_by_numbers.into_iter().collect::<Vec<_>>();

    match order {
        Order::MostCommon => numbers_with_count.sort_by_key(|&(n, c)| (std::cmp::Reverse(c), n)),
        Order::LeastCommon => numbers_with_count.sort_by_key(|&(n, c)| (c, n)),
    }

    numbers_with_count.iter().take(3).map(|&(n, _)| n).product()
}

enum Order {
    MostCommon,
    LeastCommon,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Your puzzle input, baked into the test binary at compile time.
    const INPUT: &str = include_str!("../inputs/day01.txt");

    /// The example from the puzzle text, baked in the same way.
    const EXAMPLE: &str = include_str!("../inputs/day01_example.txt");

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn part1_input() {
        assert_eq!(part1(INPUT), 329571312);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 193050);
    }

    #[test]
    fn part2_input() {
        assert_eq!(part2(INPUT), 158870400);
    }
}
