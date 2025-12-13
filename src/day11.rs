use std::collections::HashMap;

use aoc_runner_derive::aoc;

fn parse(input: &str) -> HashMap<&str, Vec<&str>> {
    input
        .lines()
        .map(|line| {
            let (name, outputs) = line.split_once(": ").unwrap();
            let outputs: Vec<&str> = outputs.split_whitespace().collect();
            (name, outputs)
        })
        .collect()
}

fn count_paths<'a>(
    graph: &HashMap<&'a str, Vec<&'a str>>,
    current: &'a str,
    memo: &mut HashMap<&'a str, u64>,
) -> u64 {
    if current == "out" {
        return 1;
    }

    if let Some(&count) = memo.get(current) {
        return count;
    }

    let count = graph
        .get(current)
        .map(|outputs| outputs.iter().map(|o| count_paths(graph, o, memo)).sum())
        .unwrap_or(0);

    memo.insert(current, count);
    count
}

#[aoc(day11, part1)]
pub fn part1(input: &str) -> u64 {
    let graph = parse(input);
    let mut memo = HashMap::new();
    count_paths(&graph, "you", &mut memo)
}

fn count_paths_with_requirements<'a>(
    graph: &HashMap<&'a str, Vec<&'a str>>,
    current: &'a str,
    visited_dac: bool,
    visited_fft: bool,
    memo: &mut HashMap<(&'a str, bool, bool), u64>,
) -> u64 {
    let visited_dac = visited_dac || current == "dac";
    let visited_fft = visited_fft || current == "fft";

    if current == "out" {
        return if visited_dac && visited_fft { 1 } else { 0 };
    }

    let key = (current, visited_dac, visited_fft);
    if let Some(&count) = memo.get(&key) {
        return count;
    }

    let count = graph
        .get(current)
        .map(|outputs| {
            outputs
                .iter()
                .map(|o| count_paths_with_requirements(graph, o, visited_dac, visited_fft, memo))
                .sum()
        })
        .unwrap_or(0);

    memo.insert(key, count);
    count
}

#[aoc(day11, part2)]
pub fn part2(input: &str) -> u64 {
    let graph = parse(input);
    let mut memo = HashMap::new();
    count_paths_with_requirements(&graph, "svr", false, false, &mut memo)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "you: bbb ccc
bbb: ddd eee
ccc: ddd eee fff
ddd: ggg
eee: out
fff: out
ggg: out
hhh: ccc fff iii
iii: out";

    const EXAMPLE2: &str = "svr: aaa bbb
aaa: fft
fft: ccc
bbb: tty
tty: ccc
ccc: ddd eee
ddd: hub
hub: fff
eee: dac
dac: fff
fff: ggg hhh
ggg: out
hhh: out";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 5);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE2), 2);
    }
}
