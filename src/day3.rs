use aoc_runner_derive::aoc;

fn max_joltage(bank: &str) -> u32 {
    let digits: Vec<u32> = bank.chars()
        .filter_map(|c| c.to_digit(10))
        .collect();
    
    let mut max_jolt = 0;
    
    // Try all pairs of positions (i, j) where i < j
    for i in 0..digits.len() {
        for j in (i + 1)..digits.len() {
            // Form the two-digit number from digits at positions i and j
            let jolt = digits[i] * 10 + digits[j];
            if jolt > max_jolt {
                max_jolt = jolt;
            }
        }
    }
    
    max_jolt
}

#[aoc(day3, part1)]
pub fn part1(input: &str) -> u32 {
    input.lines()
        .map(|line| max_joltage(line))
        .sum()
}

fn max_joltage_n(bank: &str, n: usize) -> u64 {
    let digits: Vec<u32> = bank.chars()
        .filter_map(|c| c.to_digit(10))
        .collect();
    
    // Greedy approach: for each position in our result, pick the largest digit
    // that still leaves enough digits remaining to complete the selection
    let mut result: u64 = 0;
    let mut start_idx = 0;
    
    for remaining in (1..=n).rev() {
        // We need to pick 'remaining' more digits
        // The latest position we can pick from is len - remaining
        let end_idx = digits.len() - remaining;
        
        // Find the maximum digit in the valid range [start_idx, end_idx]
        let mut best_val = 0;
        let mut best_idx = start_idx;
        for i in start_idx..=end_idx {
            if digits[i] > best_val {
                best_val = digits[i];
                best_idx = i;
            }
        }
        
        result = result * 10 + best_val as u64;
        start_idx = best_idx + 1;
    }
    
    result
}

#[aoc(day3, part2)]
pub fn part2(input: &str) -> u64 {
    input.lines()
        .map(|line| max_joltage_n(line, 12))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "987654321111111
811111111111119
234234234234278
818181911112111";

    #[test]
    fn test_part1() {
        assert_eq!(part1(SAMPLE), 357);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(SAMPLE), 3121910778619);
    }

    #[test]
    fn test_max_joltage_individual() {
        assert_eq!(max_joltage("987654321111111"), 98);
        assert_eq!(max_joltage("811111111111119"), 89);
        assert_eq!(max_joltage("234234234234278"), 78);
        assert_eq!(max_joltage("818181911112111"), 92);
    }

    #[test]
    fn test_max_joltage_12_individual() {
        assert_eq!(max_joltage_n("987654321111111", 12), 987654321111);
        assert_eq!(max_joltage_n("811111111111119", 12), 811111111119);
        assert_eq!(max_joltage_n("234234234234278", 12), 434234234278);
        assert_eq!(max_joltage_n("818181911112111", 12), 888911112111);
    }
}
