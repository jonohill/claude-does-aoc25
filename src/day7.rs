use aoc_runner_derive::aoc;
use std::collections::HashSet;

fn parse(input: &str) -> (Vec<Vec<char>>, (usize, usize)) {
    let grid: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
    
    // Find the starting position 'S'
    let mut start = (0, 0);
    for (row, line) in grid.iter().enumerate() {
        for (col, &ch) in line.iter().enumerate() {
            if ch == 'S' {
                start = (row, col);
            }
        }
    }
    
    (grid, start)
}

#[aoc(day7, part1)]
pub fn part1(input: &str) -> u64 {
    let (grid, start) = parse(input);
    let rows = grid.len();
    let cols = if rows > 0 { grid[0].len() } else { 0 };
    
    // Process row by row - track unique beam columns
    // Beams at the same column merge into one
    let mut split_count = 0u64;
    
    // Current set of beam columns
    let mut beam_cols: HashSet<usize> = HashSet::new();
    beam_cols.insert(start.1);
    
    // Start from the row after S and go down
    for row in (start.0 + 1)..rows {
        let mut new_beam_cols: HashSet<usize> = HashSet::new();
        
        for &col in &beam_cols {
            let cell = grid[row][col];
            
            if cell == '^' {
                // Hit a splitter - count it
                split_count += 1;
                
                // Spawn two new beams: one to the left, one to the right
                if col > 0 {
                    new_beam_cols.insert(col - 1);
                }
                if col + 1 < cols {
                    new_beam_cols.insert(col + 1);
                }
            } else {
                // Continue straight down
                new_beam_cols.insert(col);
            }
        }
        
        beam_cols = new_beam_cols;
        
        if beam_cols.is_empty() {
            break;
        }
    }
    
    split_count
}

#[aoc(day7, part2)]
pub fn part2(input: &str) -> u64 {
    let (grid, start) = parse(input);
    let rows = grid.len();
    let cols = if rows > 0 { grid[0].len() } else { 0 };
    
    // Track how many timelines are at each column
    // When a particle splits, it creates two separate timelines
    use std::collections::HashMap;
    
    let mut timeline_counts: HashMap<usize, u64> = HashMap::new();
    timeline_counts.insert(start.1, 1);
    
    for row in (start.0 + 1)..rows {
        let mut new_counts: HashMap<usize, u64> = HashMap::new();
        
        for (&col, &count) in &timeline_counts {
            let cell = grid[row][col];
            
            if cell == '^' {
                // Hit a splitter - each timeline splits into two
                if col > 0 {
                    *new_counts.entry(col - 1).or_insert(0) += count;
                }
                if col + 1 < cols {
                    *new_counts.entry(col + 1).or_insert(0) += count;
                }
            } else {
                // Continue straight down
                *new_counts.entry(col).or_insert(0) += count;
            }
        }
        
        timeline_counts = new_counts;
        
        if timeline_counts.is_empty() {
            break;
        }
    }
    
    // Sum up all timelines at the end
    timeline_counts.values().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_part1() {
        let input = ".......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
...............";

        assert_eq!(part1(input), 21);
    }

    #[test]
    fn sample_part2() {
        let input = ".......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
...............";

        assert_eq!(part2(input), 40);
    }
}
