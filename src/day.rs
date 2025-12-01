use std::cmp::max;

use aoc_runner_derive::aoc;
use itertools::Itertools;
// use regex::Regex;

struct Item {

}

fn parse(input: &str) -> impl Iterator<Item = Item> + '_ {
    
    input.lines()
        .enumerate()
        .map(|(i, line)| {
            Item {

            }
        })

}

#[aoc(day0, part1)]
pub fn part1(input: &str) -> u64 {

    parse(input)
        .map(|game| {

            0
        })
        .sum()

}

#[aoc(day0, part2)]
pub fn part2(input: &str) -> u64 {

    parse(input)
        .map(|game| {

            0
        })
        .sum()

}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample() {
        let input = "";

        assert_eq!(part1(input), 0);
    }
}

