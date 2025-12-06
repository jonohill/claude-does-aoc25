use aoc_runner_derive::aoc;

#[derive(Debug)]
struct Problem {
    numbers: Vec<u64>,
    operator: char,
}

fn parse(input: &str) -> Vec<Problem> {
    let lines: Vec<&str> = input.lines().collect();
    if lines.is_empty() {
        return vec![];
    }
    
    // Find the maximum line length
    let max_len = lines.iter().map(|l| l.len()).max().unwrap_or(0);
    
    // Pad all lines to the same length
    let padded_lines: Vec<String> = lines.iter()
        .map(|l| format!("{:width$}", l, width = max_len))
        .collect();
    
    // Now we need to identify column groups separated by space-only columns
    // First, find which columns are "separator" columns (all spaces)
    let mut is_separator_col = vec![true; max_len];
    
    for line in &padded_lines {
        for (col, ch) in line.chars().enumerate() {
            if ch != ' ' {
                is_separator_col[col] = false;
            }
        }
    }
    
    // Find the ranges of non-separator columns (these are the problems)
    let mut problems = Vec::new();
    let mut in_problem = false;
    let mut start_col = 0;
    
    for col in 0..=max_len {
        let is_sep = col == max_len || is_separator_col[col];
        
        if !is_sep && !in_problem {
            // Start of a new problem
            in_problem = true;
            start_col = col;
        } else if is_sep && in_problem {
            // End of a problem
            in_problem = false;
            
            // Extract the problem from columns start_col to col-1
            let mut numbers = Vec::new();
            let mut operator = '+'; // default
            
            for line in &padded_lines {
                let segment: String = line.chars().skip(start_col).take(col - start_col).collect();
                let trimmed = segment.trim();
                
                if trimmed.is_empty() {
                    continue;
                }
                
                // Check if it's an operator
                if trimmed == "+" || trimmed == "*" {
                    operator = trimmed.chars().next().unwrap();
                } else if let Ok(num) = trimmed.parse::<u64>() {
                    numbers.push(num);
                }
            }
            
            if !numbers.is_empty() {
                problems.push(Problem { numbers, operator });
            }
        }
    }
    
    problems
}

fn solve_problem(problem: &Problem) -> u64 {
    match problem.operator {
        '+' => problem.numbers.iter().sum(),
        '*' => problem.numbers.iter().product(),
        _ => 0,
    }
}

/// For part 2: numbers are read column-by-column (top digit = most significant)
/// and problems are processed right-to-left
fn parse_part2(input: &str) -> Vec<Problem> {
    let lines: Vec<&str> = input.lines().collect();
    if lines.is_empty() {
        return vec![];
    }
    
    // Find the maximum line length
    let max_len = lines.iter().map(|l| l.len()).max().unwrap_or(0);
    
    // Pad all lines to the same length
    let padded_lines: Vec<String> = lines.iter()
        .map(|l| format!("{:width$}", l, width = max_len))
        .collect();
    
    // Convert to a 2D grid of characters
    let grid: Vec<Vec<char>> = padded_lines.iter()
        .map(|l| l.chars().collect())
        .collect();
    
    let num_rows = grid.len();
    
    // Find which columns are "separator" columns (all spaces)
    let mut is_separator_col = vec![true; max_len];
    
    for row in &grid {
        for (col, &ch) in row.iter().enumerate() {
            if ch != ' ' {
                is_separator_col[col] = false;
            }
        }
    }
    
    // Find problem column ranges (same as part 1)
    let mut problem_ranges = Vec::new();
    let mut in_problem = false;
    let mut start_col = 0;
    
    for col in 0..=max_len {
        let is_sep = col == max_len || is_separator_col[col];
        
        if !is_sep && !in_problem {
            in_problem = true;
            start_col = col;
        } else if is_sep && in_problem {
            in_problem = false;
            problem_ranges.push((start_col, col));
        }
    }
    
    // Process problems from right to left
    problem_ranges.reverse();
    
    let mut problems = Vec::new();
    
    for (start_col, end_col) in problem_ranges {
        let mut numbers = Vec::new();
        let mut operator = '+';
        
        // Process columns from right to left within this problem
        for c in (start_col..end_col).rev() {
            // Read this column top to bottom to form a number
            let mut digits = String::new();
            
            for r in 0..num_rows {
                let ch = grid[r][c];
                if ch.is_ascii_digit() {
                    digits.push(ch);
                } else if ch == '+' || ch == '*' {
                    operator = ch;
                }
            }
            
            if !digits.is_empty() {
                if let Ok(num) = digits.parse::<u64>() {
                    numbers.push(num);
                }
            }
        }
        
        if !numbers.is_empty() {
            problems.push(Problem { numbers, operator });
        }
    }
    
    problems
}

#[aoc(day6, part1)]
pub fn part1(input: &str) -> u64 {
    let problems = parse(input);
    problems.iter().map(|p| solve_problem(p)).sum()
}

#[aoc(day6, part2)]
pub fn part2(input: &str) -> u64 {
    let problems = parse_part2(input);
    problems.iter().map(|p| solve_problem(p)).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Sample from the problem (with exact spacing as shown)
    const SAMPLE: &str = "123 328  51 64
 45  64 387 23
  6  98 215 314
*   +   *   +  ";

    // Alternative sample matching the exact problem statement format
    const SAMPLE2: &str = "123 328  51 64 
 45 64  387 23 
  6 98  215 314
*   +   *   +  ";

    #[test]
    fn test_part1() {
        // 123 * 45 * 6 = 33210
        // 328 + 64 + 98 = 490
        // 51 * 387 * 215 = 4243455
        // 64 + 23 + 314 = 401
        // Total = 33210 + 490 + 4243455 + 401 = 4277556
        assert_eq!(part1(SAMPLE), 4277556);
    }

    #[test]
    fn test_part2() {
        // Part 2: read numbers column-by-column (top=MSD, bottom=LSD), right-to-left
        // Rightmost problem: 4 + 431 + 623 = 1058
        // Second from right: 175 * 581 * 32 = 3253600
        // Third from right: 8 + 248 + 369 = 625
        // Leftmost: 356 * 24 * 1 = 8544
        // Total = 1058 + 3253600 + 625 + 8544 = 3263827
        assert_eq!(part2(SAMPLE2), 3263827);
    }
}
