use aoc_runner_derive::aoc;
use std::collections::HashSet;

type Shape = Vec<(i32, i32)>; // List of (row, col) offsets for each cell in the shape

#[derive(Debug)]
struct Region {
    width: usize,
    height: usize,
    pieces: Vec<usize>, // How many of each shape needed
}

fn parse_shape(block: &str) -> Shape {
    let mut cells = Vec::new();
    for (row, line) in block.lines().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            if ch == '#' {
                cells.push((row as i32, col as i32));
            }
        }
    }
    cells
}

// Normalize a shape so its top-left is at (0, 0)
fn normalize(shape: &Shape) -> Shape {
    if shape.is_empty() {
        return vec![];
    }
    let min_row = shape.iter().map(|&(r, _)| r).min().unwrap();
    let min_col = shape.iter().map(|&(_, c)| c).min().unwrap();
    let mut normalized: Shape = shape.iter().map(|&(r, c)| (r - min_row, c - min_col)).collect();
    normalized.sort();
    normalized
}

// Get all 8 orientations (4 rotations × 2 flips)
fn all_orientations(shape: &Shape) -> Vec<Shape> {
    let mut orientations = HashSet::new();
    
    let mut current = shape.clone();
    for _ in 0..4 {
        // Add current rotation
        orientations.insert(normalize(&current));
        // Add flipped version (horizontal flip)
        let flipped: Shape = current.iter().map(|&(r, c)| (r, -c)).collect();
        orientations.insert(normalize(&flipped));
        // Rotate 90 degrees clockwise: (r, c) -> (c, -r)
        current = current.iter().map(|&(r, c)| (c, -r)).collect();
    }
    
    orientations.into_iter().collect()
}

fn parse(input: &str) -> (Vec<Vec<Shape>>, Vec<Region>) {
    let parts: Vec<&str> = input.split("\n\n").collect();
    
    // Parse shapes
    let mut shapes_with_orientations = Vec::new();
    for block in &parts {
        if block.contains(':') && !block.contains('x') {
            // This is a shape definition
            let colon_pos = block.find(':').unwrap();
            let shape_str = &block[colon_pos + 1..].trim_start_matches('\n');
            let shape = parse_shape(shape_str);
            shapes_with_orientations.push(all_orientations(&shape));
        }
    }
    
    // Parse regions
    let mut regions = Vec::new();
    for line in input.lines() {
        if line.contains('x') && line.contains(':') {
            let colon_pos = line.find(':').unwrap();
            let dims_str = &line[..colon_pos];
            let pieces_str = &line[colon_pos + 1..].trim();
            
            let dims: Vec<usize> = dims_str.split('x').map(|s| s.parse().unwrap()).collect();
            let pieces: Vec<usize> = pieces_str.split_whitespace().map(|s| s.parse().unwrap()).collect();
            
            regions.push(Region {
                width: dims[0],
                height: dims[1],
                pieces,
            });
        }
    }
    
    (shapes_with_orientations, regions)
}

// Check if we can place a shape at position (row, col) on the grid
fn can_place(grid: &[Vec<bool>], shape: &Shape, row: i32, col: i32, height: usize, width: usize) -> bool {
    for &(dr, dc) in shape {
        let nr = row + dr;
        let nc = col + dc;
        if nr < 0 || nc < 0 || nr >= height as i32 || nc >= width as i32 {
            return false;
        }
        if grid[nr as usize][nc as usize] {
            return false;
        }
    }
    true
}

// Place a shape at position (row, col)
fn place(grid: &mut [Vec<bool>], shape: &Shape, row: i32, col: i32) {
    for &(dr, dc) in shape {
        let nr = (row + dr) as usize;
        let nc = (col + dc) as usize;
        grid[nr][nc] = true;
    }
}

// Remove a shape from position (row, col)
fn unplace(grid: &mut [Vec<bool>], shape: &Shape, row: i32, col: i32) {
    for &(dr, dc) in shape {
        let nr = (row + dr) as usize;
        let nc = (col + dc) as usize;
        grid[nr][nc] = false;
    }
}

// Build list of all pieces to place (flattened from counts)
fn build_pieces_list(shapes: &[Vec<Shape>], counts: &[usize]) -> Vec<usize> {
    let mut pieces = Vec::new();
    for (shape_idx, &count) in counts.iter().enumerate() {
        for _ in 0..count {
            pieces.push(shape_idx);
        }
    }
    pieces
}

// Backtracking solver
fn solve(
    grid: &mut Vec<Vec<bool>>,
    shapes: &[Vec<Shape>],
    pieces: &[usize],
    piece_idx: usize,
    height: usize,
    width: usize,
) -> bool {
    if piece_idx >= pieces.len() {
        return true;
    }
    
    let shape_idx = pieces[piece_idx];
    let orientations = &shapes[shape_idx];
    
    for row in 0..height as i32 {
        for col in 0..width as i32 {
            for orientation in orientations {
                if can_place(grid, orientation, row, col, height, width) {
                    place(grid, orientation, row, col);
                    if solve(grid, shapes, pieces, piece_idx + 1, height, width) {
                        return true;
                    }
                    unplace(grid, orientation, row, col);
                }
            }
        }
    }
    
    false
}

fn can_fit(shapes: &[Vec<Shape>], region: &Region) -> bool {
    let total_cells_needed: usize = region.pieces.iter().enumerate()
        .map(|(i, &count)| count * shapes[i][0].len())
        .sum();
    
    let grid_cells = region.width * region.height;
    
    // Quick pruning: if pieces require more space than available, impossible
    if total_cells_needed > grid_cells {
        return false;
    }
    
    // If no pieces needed, trivially true
    if total_cells_needed == 0 {
        return true;
    }
    
    let pieces = build_pieces_list(shapes, &region.pieces);
    let mut grid = vec![vec![false; region.width]; region.height];
    
    solve(&mut grid, shapes, &pieces, 0, region.height, region.width)
}

#[aoc(day12, part1)]
pub fn part1(input: &str) -> usize {
    let (shapes, regions) = parse(input);
    
    regions.iter()
        .filter(|region| can_fit(&shapes, region))
        .count()
}

#[aoc(day12, part2)]
pub fn part2(input: &str) -> usize {
    // Part 2 TBD
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "0:
###
##.
##.

1:
###
##.
.##

2:
.##
###
##.

3:
##.
###
##.

4:
###
#..
###

5:
###
.#.
###

4x4: 0 0 0 0 2 0
12x5: 1 0 1 0 2 2
12x5: 1 0 1 0 3 2";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 2);
    }
}
