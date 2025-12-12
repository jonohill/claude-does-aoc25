use aoc_runner_derive::aoc;

struct Machine {
    target: Vec<bool>,        // true = on (#), false = off (.)
    buttons: Vec<Vec<usize>>, // each button is a list of indices it toggles
    joltages: Vec<i64>,       // target joltage levels
}

fn parse(input: &str) -> Vec<Machine> {
    input
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| {
            // Parse indicator light diagram [.##.]
            let bracket_start = line.find('[').unwrap();
            let bracket_end = line.find(']').unwrap();
            let diagram = &line[bracket_start + 1..bracket_end];
            let target: Vec<bool> = diagram.chars().map(|c| c == '#').collect();

            // Parse button wiring schematics (x,y,z) - all parentheses before the curly brace
            let curly_start = line.find('{').unwrap();
            let buttons_section = &line[bracket_end + 1..curly_start];
            
            let mut buttons = Vec::new();
            let mut i = 0;
            let chars: Vec<char> = buttons_section.chars().collect();
            while i < chars.len() {
                if chars[i] == '(' {
                    let start = i + 1;
                    while i < chars.len() && chars[i] != ')' {
                        i += 1;
                    }
                    let content: String = chars[start..i].iter().collect();
                    let indices: Vec<usize> = content
                        .split(',')
                        .map(|s| s.trim().parse().unwrap())
                        .collect();
                    buttons.push(indices);
                }
                i += 1;
            }

            // Parse joltage requirements {x,y,z}
            let curly_end = line.find('}').unwrap();
            let joltage_content = &line[curly_start + 1..curly_end];
            let joltages: Vec<i64> = joltage_content
                .split(',')
                .map(|s| s.trim().parse().unwrap())
                .collect();

            Machine { target, buttons, joltages }
        })
        .collect()
}

// Solve for minimum button presses using brute force / BFS
// Since pressing a button twice cancels out, each button is either pressed 0 or 1 times
// We need to find the minimum number of buttons to press
fn solve_machine(machine: &Machine) -> u64 {
    let _n_lights = machine.target.len();
    let n_buttons = machine.buttons.len();
    
    // Convert target to a bitmask
    let mut target_mask: u64 = 0;
    for (i, &on) in machine.target.iter().enumerate() {
        if on {
            target_mask |= 1 << i;
        }
    }
    
    // Convert each button to a bitmask
    let button_masks: Vec<u64> = machine.buttons.iter().map(|indices| {
        let mut mask: u64 = 0;
        for &idx in indices {
            mask |= 1 << idx;
        }
        mask
    }).collect();
    
    // BFS to find minimum presses
    // State is the current light configuration
    // We try pressing each button and track minimum presses to reach target
    
    // For small numbers of buttons, we can enumerate all 2^n_buttons possibilities
    if n_buttons <= 20 {
        let mut min_presses = u64::MAX;
        for subset in 0..(1u64 << n_buttons) {
            let mut state: u64 = 0;
            let mut presses = 0;
            for b in 0..n_buttons {
                if (subset >> b) & 1 == 1 {
                    state ^= button_masks[b];
                    presses += 1;
                }
            }
            if state == target_mask {
                min_presses = min_presses.min(presses);
            }
        }
        if min_presses == u64::MAX {
            // No solution found - should not happen based on problem
            return 0;
        }
        return min_presses;
    }
    
    // For larger cases, use meet-in-the-middle
    use std::collections::HashMap;
    
    let half = n_buttons / 2;
    
    // First half: compute all possible (state, presses) pairs
    let mut first_half: HashMap<u64, u64> = HashMap::new();
    for subset in 0..(1u64 << half) {
        let mut state: u64 = 0;
        let mut presses = 0u64;
        for b in 0..half {
            if (subset >> b) & 1 == 1 {
                state ^= button_masks[b];
                presses += 1;
            }
        }
        first_half.entry(state).and_modify(|p| *p = (*p).min(presses)).or_insert(presses);
    }
    
    // Second half: for each subset, check if first_half has the complementary state
    let mut min_presses = u64::MAX;
    let second_half_buttons = n_buttons - half;
    for subset in 0..(1u64 << second_half_buttons) {
        let mut state: u64 = 0;
        let mut presses = 0u64;
        for b in 0..second_half_buttons {
            if (subset >> b) & 1 == 1 {
                state ^= button_masks[half + b];
                presses += 1;
            }
        }
        // We need first_half_state XOR state == target_mask
        // So first_half_state == target_mask XOR state
        let needed = target_mask ^ state;
        if let Some(&first_presses) = first_half.get(&needed) {
            min_presses = min_presses.min(first_presses + presses);
        }
    }
    
    if min_presses == u64::MAX {
        return 0;
    }
    min_presses
}

#[aoc(day10, part1)]
pub fn part1(input: &str) -> u64 {
    let machines = parse(input);
    machines.iter().map(|m| solve_machine(m)).sum()
}

#[aoc(day10, part2)]
pub fn part2(input: &str) -> u64 {
    let machines = parse(input);
    machines.iter().map(|m| solve_joltage(m)).sum()
}

// Solve for minimum button presses to reach target joltage levels
// This is a linear programming problem: find x_i >= 0 such that sum(x_i) is minimized
// and for each counter j: sum over buttons i affecting j of x_i = target[j]
fn solve_joltage(machine: &Machine) -> u64 {
    let n_counters = machine.joltages.len();
    let n_buttons = machine.buttons.len();
    
    // Build the constraint matrix A where A[j][i] = 1 if button i affects counter j
    let mut a: Vec<Vec<i64>> = vec![vec![0; n_buttons]; n_counters];
    for (i, button) in machine.buttons.iter().enumerate() {
        for &j in button {
            if j < n_counters {
                a[j][i] = 1;
            }
        }
    }
    
    let target: Vec<i64> = machine.joltages.clone();
    
    // We need to solve: A * x = target, minimize sum(x), x >= 0
    // This is an Integer Linear Program
    // 
    // For small dimensions, we can use a branch-and-bound or constraint approach
    // Key insight: if we have n_counters equations and n_buttons variables,
    // and n_buttons >= n_counters, we might have a unique solution or infinite solutions
    
    // Use Gaussian elimination to find the solution space, then search for minimum sum
    
    // Augmented matrix [A | target]
    let mut aug: Vec<Vec<i64>> = vec![vec![0; n_buttons + 1]; n_counters];
    for j in 0..n_counters {
        for i in 0..n_buttons {
            aug[j][i] = a[j][i];
        }
        aug[j][n_buttons] = target[j];
    }
    
    // Gaussian elimination with rational arithmetic (using i64 with scaling)
    // We'll work in a field of fractions
    let mut pivot_cols: Vec<usize> = Vec::new();
    let mut row = 0;
    
    for col in 0..n_buttons {
        // Find pivot
        let mut pivot_row = None;
        for r in row..n_counters {
            if aug[r][col] != 0 {
                pivot_row = Some(r);
                break;
            }
        }
        
        if let Some(pr) = pivot_row {
            // Swap rows
            aug.swap(row, pr);
            pivot_cols.push(col);
            
            // Eliminate below and above
            let pivot_val = aug[row][col];
            for r in 0..n_counters {
                if r != row && aug[r][col] != 0 {
                    let factor = aug[r][col];
                    for c in 0..=n_buttons {
                        aug[r][c] = aug[r][c] * pivot_val - aug[row][c] * factor;
                    }
                    // Simplify by GCD
                    let g = gcd_row(&aug[r]);
                    if g > 1 {
                        for c in 0..=n_buttons {
                            aug[r][c] /= g;
                        }
                    }
                }
            }
            row += 1;
        }
    }
    
    // Now we have the matrix in row echelon form
    // Pivot columns are "basic" variables, others are "free" variables
    let _n_free = n_buttons - pivot_cols.len();
    
    // If there are no free variables, there's a unique solution (if consistent)
    // We need to search over all possible values of free variables
    
    // For efficiency, we limit the search space
    // Free variables can range from 0 to some max determined by the constraints
    
    // Collect free variable indices
    let pivot_set: std::collections::HashSet<usize> = pivot_cols.iter().cloned().collect();
    let free_cols: Vec<usize> = (0..n_buttons).filter(|c| !pivot_set.contains(c)).collect();
    
    // For each assignment of free variables, compute basic variables
    // and check if all are non-negative integers
    
    let max_target = *target.iter().max().unwrap_or(&0);
    let max_free = max_target + 1; // Upper bound for free variables
    
    let mut min_sum = i64::MAX;
    
    // Generate all combinations of free variable values
    // For efficiency, limit to reasonable range
    fn search_free(
        free_idx: usize,
        free_cols: &[usize],
        free_vals: &mut Vec<i64>,
        aug: &[Vec<i64>],
        pivot_cols: &[usize],
        n_buttons: usize,
        max_free: i64,
        min_sum: &mut i64,
    ) {
        if free_idx == free_cols.len() {
            // All free variables assigned, compute basic variables
            let mut x = vec![0i64; n_buttons];
            for (i, &fc) in free_cols.iter().enumerate() {
                x[fc] = free_vals[i];
            }
            
            // Solve for basic variables
            // For each pivot row, solve for the pivot column variable
            let _n_pivots = pivot_cols.len();
            let mut valid = true;
            
            for (row_idx, &pc) in pivot_cols.iter().enumerate().rev() {
                let pivot_val = aug[row_idx][pc];
                if pivot_val == 0 {
                    valid = false;
                    break;
                }
                
                // x[pc] = (aug[row][n_buttons] - sum of other terms) / pivot_val
                let mut rhs = aug[row_idx][n_buttons];
                for col in 0..n_buttons {
                    if col != pc {
                        rhs -= aug[row_idx][col] * x[col];
                    }
                }
                
                if rhs % pivot_val != 0 {
                    valid = false;
                    break;
                }
                x[pc] = rhs / pivot_val;
                if x[pc] < 0 {
                    valid = false;
                    break;
                }
            }
            
            if valid {
                let sum: i64 = x.iter().sum();
                if sum < *min_sum {
                    *min_sum = sum;
                }
            }
            return;
        }
        
        // Current upper bound for this free variable
        // Prune if current sum already exceeds min_sum
        let current_sum: i64 = free_vals.iter().sum();
        if current_sum >= *min_sum {
            return;
        }
        
        for v in 0..=max_free {
            if current_sum + v >= *min_sum {
                break;
            }
            free_vals.push(v);
            search_free(
                free_idx + 1,
                free_cols,
                free_vals,
                aug,
                pivot_cols,
                n_buttons,
                max_free,
                min_sum,
            );
            free_vals.pop();
        }
    }
    
    let mut free_vals = Vec::new();
    search_free(0, &free_cols, &mut free_vals, &aug, &pivot_cols, n_buttons, max_free, &mut min_sum);
    
    if min_sum == i64::MAX {
        return 0;
    }
    min_sum as u64
}

fn gcd(a: i64, b: i64) -> i64 {
    let a = a.abs();
    let b = b.abs();
    if b == 0 { a } else { gcd(b, a % b) }
}

fn gcd_row(row: &[i64]) -> i64 {
    let mut g = 0;
    for &v in row {
        g = gcd(g, v);
    }
    if g == 0 { 1 } else { g }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}";

    #[test]
    fn test_part1() {
        assert_eq!(part1(SAMPLE), 7);
    }

    #[test]
    fn test_machine1() {
        let machines = parse("[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}");
        assert_eq!(solve_machine(&machines[0]), 2);
    }

    #[test]
    fn test_machine2() {
        let machines = parse("[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}");
        assert_eq!(solve_machine(&machines[0]), 3);
    }

    #[test]
    fn test_machine3() {
        let machines = parse("[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}");
        assert_eq!(solve_machine(&machines[0]), 2);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(SAMPLE), 33);
    }

    #[test]
    fn test_joltage1() {
        let machines = parse("[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}");
        assert_eq!(solve_joltage(&machines[0]), 10);
    }

    #[test]
    fn test_joltage2() {
        let machines = parse("[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}");
        assert_eq!(solve_joltage(&machines[0]), 12);
    }

    #[test]
    fn test_joltage3() {
        let machines = parse("[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}");
        assert_eq!(solve_joltage(&machines[0]), 11);
    }
}
