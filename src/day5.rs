use aoc_runner_derive::aoc;

struct Range {
    start: u64,
    end: u64,
}

impl Range {
    fn contains(&self, id: u64) -> bool {
        id >= self.start && id <= self.end
    }
}

fn parse(input: &str) -> (Vec<Range>, Vec<u64>) {
    let mut parts = input.split("\n\n");
    
    let ranges: Vec<Range> = parts.next().unwrap()
        .lines()
        .map(|line| {
            let mut nums = line.split('-');
            let start: u64 = nums.next().unwrap().parse().unwrap();
            let end: u64 = nums.next().unwrap().parse().unwrap();
            Range { start, end }
        })
        .collect();
    
    let ingredient_ids: Vec<u64> = parts.next().unwrap()
        .lines()
        .map(|line| line.parse().unwrap())
        .collect();
    
    (ranges, ingredient_ids)
}

fn is_fresh(ranges: &[Range], id: u64) -> bool {
    ranges.iter().any(|r| r.contains(id))
}

#[aoc(day5, part1)]
pub fn part1(input: &str) -> u64 {
    let (ranges, ingredient_ids) = parse(input);
    
    ingredient_ids.iter()
        .filter(|&&id| is_fresh(&ranges, id))
        .count() as u64
}

#[aoc(day5, part2)]
pub fn part2(input: &str) -> u64 {
    let (mut ranges, _) = parse(input);
    
    // Sort ranges by start position
    ranges.sort_by_key(|r| r.start);
    
    // Merge overlapping ranges and count total unique IDs
    let mut merged: Vec<Range> = Vec::new();
    
    for range in ranges {
        if let Some(last) = merged.last_mut() {
            // Check if current range overlaps or is adjacent to the last merged range
            if range.start <= last.end + 1 {
                // Extend the last range if needed
                last.end = last.end.max(range.end);
            } else {
                merged.push(range);
            }
        } else {
            merged.push(range);
        }
    }
    
    // Count total IDs in merged ranges
    merged.iter()
        .map(|r| r.end - r.start + 1)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "3-5
10-14
16-20
12-18

1
5
8
11
17
32";

    #[test]
    fn sample_part1() {
        assert_eq!(part1(SAMPLE), 3);
    }

    #[test]
    fn sample_part2() {
        assert_eq!(part2(SAMPLE), 14);
    }
}
