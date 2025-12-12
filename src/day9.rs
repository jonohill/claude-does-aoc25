use aoc_runner_derive::aoc;
use std::collections::HashSet;

fn parse(input: &str) -> Vec<(i64, i64)> {
    input
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| {
            let parts: Vec<i64> = line.split(',').map(|s| s.trim().parse().unwrap()).collect();
            (parts[0], parts[1])
        })
        .collect()
}

#[aoc(day9, part1)]
pub fn part1(input: &str) -> i64 {
    let tiles = parse(input);
    
    let mut max_area = 0;
    
    // Check all pairs of tiles as opposite corners
    for i in 0..tiles.len() {
        for j in (i + 1)..tiles.len() {
            let (x1, y1) = tiles[i];
            let (x2, y2) = tiles[j];
            
            // Area of rectangle with opposite corners at (x1, y1) and (x2, y2)
            // Add 1 to each dimension because we're counting tiles, not gaps
            let width = (x2 - x1).abs() + 1;
            let height = (y2 - y1).abs() + 1;
            let area = width * height;
            
            if area > max_area {
                max_area = area;
            }
        }
    }
    
    max_area
}

#[aoc(day9, part2)]
pub fn part2(input: &str) -> i64 {
    let tiles = parse(input);
    
    // Build the set of all boundary tiles (red + green edges)
    let mut boundary: HashSet<(i64, i64)> = HashSet::new();
    
    // Add all tiles on the boundary (connecting consecutive red tiles)
    for i in 0..tiles.len() {
        let (x1, y1) = tiles[i];
        let (x2, y2) = tiles[(i + 1) % tiles.len()];
        
        if x1 == x2 {
            let min_y = y1.min(y2);
            let max_y = y1.max(y2);
            for y in min_y..=max_y {
                boundary.insert((x1, y));
            }
        } else if y1 == y2 {
            let min_x = x1.min(x2);
            let max_x = x1.max(x2);
            for x in min_x..=max_x {
                boundary.insert((x, y1));
            }
        }
    }
    
    // Build list of horizontal edges for ray casting
    let mut horizontal_edges: Vec<(i64, i64, i64)> = Vec::new(); // (y, x_min, x_max)
    for i in 0..tiles.len() {
        let (x1, y1) = tiles[i];
        let (x2, y2) = tiles[(i + 1) % tiles.len()];
        
        if y1 == y2 {
            let x_min = x1.min(x2);
            let x_max = x1.max(x2);
            horizontal_edges.push((y1, x_min, x_max));
        }
    }
    
    // Build vertical edges
    let mut vertical_edges: Vec<(i64, i64, i64)> = Vec::new(); // (x, y_min, y_max)
    for i in 0..tiles.len() {
        let (x1, y1) = tiles[i];
        let (x2, y2) = tiles[(i + 1) % tiles.len()];
        
        if x1 == x2 {
            let y_min = y1.min(y2);
            let y_max = y1.max(y2);
            vertical_edges.push((x1, y_min, y_max));
        }
    }
    
    // Function to check if a point is inside or on boundary using ray casting (upward ray)
    let is_inside = |px: i64, py: i64| -> bool {
        if boundary.contains(&(px, py)) {
            return true;
        }
        let mut crossings = 0;
        for &(ey, ex_min, ex_max) in &horizontal_edges {
            if ey > py && ex_min < px && px <= ex_max {
                crossings += 1;
            }
        }
        crossings % 2 == 1
    };
    
    // Get all unique y-coordinates from the polygon (these are where the shape can change)
    let mut critical_ys: Vec<i64> = tiles.iter().map(|&(_, y)| y).collect();
    critical_ys.sort();
    critical_ys.dedup();
    
    // Check if horizontal segment from (x1, y) to (x2, y) is entirely inside
    let segment_inside = |x1: i64, x2: i64, y: i64| -> bool {
        if !is_inside(x1, y) || !is_inside(x2, y) {
            return false;
        }
        
        // Check if any vertical edge crosses the segment interior
        for &(ex, ey_min, ey_max) in &vertical_edges {
            if ex > x1 && ex < x2 && ey_min <= y && y <= ey_max {
                // Edge crosses - check points on either side
                if !is_inside(ex - 1, y) || !is_inside(ex + 1, y) {
                    return false;
                }
            }
        }
        
        true
    };
    
    // Now check each pair of red tiles
    let mut max_area = 0;
    
    for i in 0..tiles.len() {
        for j in (i + 1)..tiles.len() {
            let (x1, y1) = tiles[i];
            let (x2, y2) = tiles[j];
            
            let min_rx = x1.min(x2);
            let max_rx = x1.max(x2);
            let min_ry = y1.min(y2);
            let max_ry = y1.max(y2);
            
            // Instead of checking every row, only check critical y-values within range
            // plus one representative row between each pair of critical y-values
            
            // Get critical y-values in range
            let ys_in_range: Vec<i64> = critical_ys.iter()
                .copied()
                .filter(|&y| y >= min_ry && y <= max_ry)
                .collect();
            
            let mut valid = true;
            
            // Check each critical y
            for &y in &ys_in_range {
                if !segment_inside(min_rx, max_rx, y) {
                    valid = false;
                    break;
                }
            }
            
            if valid {
                // Also check representative points between critical y-values
                let mut all_ys_to_check: Vec<i64> = Vec::new();
                
                // Add a point between each consecutive pair of critical ys
                for w in ys_in_range.windows(2) {
                    if w[1] > w[0] + 1 {
                        all_ys_to_check.push(w[0] + 1);
                    }
                }
                
                // Also check just below the first critical y and just above the last
                if !ys_in_range.is_empty() {
                    if ys_in_range[0] > min_ry {
                        all_ys_to_check.push(min_ry);
                    }
                    if *ys_in_range.last().unwrap() < max_ry {
                        all_ys_to_check.push(max_ry);
                    }
                }
                
                for &y in &all_ys_to_check {
                    if !segment_inside(min_rx, max_rx, y) {
                        valid = false;
                        break;
                    }
                }
            }
            
            if valid {
                let width = max_rx - min_rx + 1;
                let height = max_ry - min_ry + 1;
                let area = width * height;
                if area > max_area {
                    max_area = area;
                }
            }
        }
    }
    
    max_area
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7,1
11,1
11,7
9,7
9,5
2,5
2,3
7,3";

    #[test]
    fn test_part1_example() {
        assert_eq!(part1(EXAMPLE), 50);
    }

    #[test]
    fn test_part2_example() {
        assert_eq!(part2(EXAMPLE), 24);
    }
}
