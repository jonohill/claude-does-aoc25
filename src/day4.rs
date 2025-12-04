use aoc_runner_derive::aoc;

fn parse(input: &str) -> Vec<Vec<char>> {
    input.lines()
        .map(|line| line.chars().collect())
        .collect()
}

fn count_adjacent_rolls(grid: &[Vec<char>], row: usize, col: usize) -> usize {
    let rows = grid.len() as i32;
    let cols = grid[0].len() as i32;
    let directions = [
        (-1, -1), (-1, 0), (-1, 1),
        (0, -1),           (0, 1),
        (1, -1),  (1, 0),  (1, 1),
    ];
    
    let mut count = 0;
    for (dr, dc) in directions {
        let nr = row as i32 + dr;
        let nc = col as i32 + dc;
        if nr >= 0 && nr < rows && nc >= 0 && nc < cols {
            if grid[nr as usize][nc as usize] == '@' {
                count += 1;
            }
        }
    }
    count
}

#[aoc(day4, part1)]
pub fn part1(input: &str) -> usize {
    let grid = parse(input);
    let mut accessible = 0;
    
    for row in 0..grid.len() {
        for col in 0..grid[0].len() {
            // Only check if this position has a roll of paper
            if grid[row][col] == '@' {
                let adjacent = count_adjacent_rolls(&grid, row, col);
                // Accessible if fewer than 4 adjacent rolls
                if adjacent < 4 {
                    accessible += 1;
                }
            }
        }
    }
    
    accessible
}

#[aoc(day4, part2)]
pub fn part2(input: &str) -> usize {
    let mut grid = parse(input);
    let mut total_removed = 0;
    
    loop {
        // Find all accessible rolls in current state
        let mut to_remove = Vec::new();
        
        for row in 0..grid.len() {
            for col in 0..grid[0].len() {
                if grid[row][col] == '@' {
                    let adjacent = count_adjacent_rolls(&grid, row, col);
                    if adjacent < 4 {
                        to_remove.push((row, col));
                    }
                }
            }
        }
        
        // If no more rolls can be removed, we're done
        if to_remove.is_empty() {
            break;
        }
        
        // Remove all accessible rolls
        for (row, col) in &to_remove {
            grid[*row][*col] = '.';
        }
        total_removed += to_remove.len();
    }
    
    total_removed
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@.";

    #[test]
    fn sample_part1() {
        assert_eq!(part1(SAMPLE), 13);
    }

    #[test]
    fn sample_part2() {
        assert_eq!(part2(SAMPLE), 43);
    }
}
