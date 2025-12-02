use aoc_runner_derive::aoc;
use std::collections::HashSet;

/// Find all invalid IDs in a range [start, end] inclusive
/// Invalid IDs are numbers made of some sequence of digits repeated exactly twice
/// Examples: 55 (5 repeated), 6464 (64 repeated), 123123 (123 repeated)
fn find_invalid_in_range(start: u64, end: u64) -> Vec<u64> {
    // We need to find numbers of the form XX where X is some digit sequence
    // For each possible half-length, generate candidates and check if they're in range
    
    let mut invalid_ids = Vec::new();
    
    // Determine the maximum number of digits we need to consider
    let max_digits = end.to_string().len();
    
    // For each possible half-length (1, 2, 3, ...)
    for half_len in 1..=max_digits / 2 + 1 {
        // The full number will have 2 * half_len digits
        // The half can range from 10^(half_len-1) to 10^half_len - 1
        // (or from 1 to 9 if half_len == 1)
        
        let half_start = if half_len == 1 { 1 } else { 10u64.pow((half_len - 1) as u32) };
        let half_end = 10u64.pow(half_len as u32) - 1;
        
        for half in half_start..=half_end {
            // Construct the repeated number
            let half_str = half.to_string();
            let full_str = format!("{}{}", half_str, half_str);
            let full_num: u64 = full_str.parse().unwrap();
            
            // Check if it's in the range
            if full_num >= start && full_num <= end {
                invalid_ids.push(full_num);
            }
            
            // Optimization: if we've gone past the end of the range, stop
            if full_num > end {
                break;
            }
        }
    }
    
    invalid_ids
}

fn parse(input: &str) -> Vec<(u64, u64)> {
    input
        .trim()
        .split(',')
        .map(|range| {
            let parts: Vec<&str> = range.split('-').collect();
            let start: u64 = parts[0].parse().unwrap();
            let end: u64 = parts[1].parse().unwrap();
            (start, end)
        })
        .collect()
}

#[aoc(day2, part1)]
pub fn part1(input: &str) -> u64 {
    let ranges = parse(input);
    
    ranges
        .iter()
        .flat_map(|&(start, end)| find_invalid_in_range(start, end))
        .sum()
}

/// Find all invalid IDs in a range [start, end] inclusive (Part 2 rules)
/// Invalid IDs are numbers made of some sequence of digits repeated at least twice
/// Examples: 55, 555, 5555 (5 repeated 2+), 123123 (123 repeated 2x), 123123123 (123 repeated 3x)
fn find_invalid_in_range_v2(start: u64, end: u64) -> Vec<u64> {
    let mut invalid_ids = HashSet::new();
    
    // Determine the maximum number of digits we need to consider
    let max_digits = end.to_string().len();
    
    // For each possible pattern length (1, 2, 3, ...)
    for pattern_len in 1..=max_digits / 2 {
        // The pattern can range from 10^(pattern_len-1) to 10^pattern_len - 1
        // (or from 1 to 9 if pattern_len == 1)
        let pattern_start = if pattern_len == 1 { 1 } else { 10u64.pow((pattern_len - 1) as u32) };
        let pattern_end = 10u64.pow(pattern_len as u32) - 1;
        
        for pattern in pattern_start..=pattern_end {
            let pattern_str = pattern.to_string();
            
            // For each number of repetitions (2, 3, 4, ...)
            for reps in 2..=max_digits / pattern_len {
                // Construct the repeated number
                let full_str: String = pattern_str.repeat(reps);
                if let Ok(full_num) = full_str.parse::<u64>() {
                    // Check if it's in the range
                    if full_num >= start && full_num <= end {
                        invalid_ids.insert(full_num);
                    }
                    
                    // Optimization: if we've gone past the end of the range, stop this pattern
                    if full_num > end {
                        break;
                    }
                }
            }
        }
    }
    
    invalid_ids.into_iter().collect()
}

#[aoc(day2, part2)]
pub fn part2(input: &str) -> u64 {
    let ranges = parse(input);
    
    ranges
        .iter()
        .flat_map(|&(start, end)| find_invalid_in_range_v2(start, end))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_invalid_in_range() {
        assert_eq!(find_invalid_in_range(11, 22), vec![11, 22]);
        assert_eq!(find_invalid_in_range(95, 115), vec![99]);
        assert_eq!(find_invalid_in_range(998, 1012), vec![1010]);
        assert_eq!(find_invalid_in_range(1188511880, 1188511890), vec![1188511885]);
        assert_eq!(find_invalid_in_range(222220, 222224), vec![222222]);
        assert_eq!(find_invalid_in_range(1698522, 1698528), Vec::<u64>::new());
        assert_eq!(find_invalid_in_range(446443, 446449), vec![446446]);
        assert_eq!(find_invalid_in_range(38593856, 38593862), vec![38593859]);
    }

    #[test]
    fn sample_part1() {
        let input = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124";
        assert_eq!(part1(input), 1227775554);
    }

    #[test]
    fn sample_part2() {
        let input = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124";
        assert_eq!(part2(input), 4174379265);
    }
}
