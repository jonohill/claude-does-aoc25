use aoc_runner_derive::aoc;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy)]
struct Point {
    x: i64,
    y: i64,
    z: i64,
}

impl Point {
    fn distance_squared(&self, other: &Point) -> i64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        let dz = self.z - other.z;
        dx * dx + dy * dy + dz * dz
    }
}

fn parse(input: &str) -> Vec<Point> {
    input
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| {
            let parts: Vec<i64> = line.split(',').map(|s| s.trim().parse().unwrap()).collect();
            Point {
                x: parts[0],
                y: parts[1],
                z: parts[2],
            }
        })
        .collect()
}

// Union-Find data structure
struct UnionFind {
    parent: Vec<usize>,
    rank: Vec<usize>,
    size: Vec<usize>,
}

impl UnionFind {
    fn new(n: usize) -> Self {
        UnionFind {
            parent: (0..n).collect(),
            rank: vec![0; n],
            size: vec![1; n],
        }
    }

    fn find(&mut self, x: usize) -> usize {
        if self.parent[x] != x {
            self.parent[x] = self.find(self.parent[x]); // Path compression
        }
        self.parent[x]
    }

    fn union(&mut self, x: usize, y: usize) -> bool {
        let root_x = self.find(x);
        let root_y = self.find(y);
        
        if root_x == root_y {
            return false; // Already in same set
        }

        // Union by rank
        if self.rank[root_x] < self.rank[root_y] {
            self.parent[root_x] = root_y;
            self.size[root_y] += self.size[root_x];
        } else if self.rank[root_x] > self.rank[root_y] {
            self.parent[root_y] = root_x;
            self.size[root_x] += self.size[root_y];
        } else {
            self.parent[root_y] = root_x;
            self.size[root_x] += self.size[root_y];
            self.rank[root_x] += 1;
        }
        
        true
    }

    fn get_circuit_sizes(&mut self) -> Vec<usize> {
        let n = self.parent.len();
        let mut sizes: HashMap<usize, usize> = HashMap::new();
        
        for i in 0..n {
            let root = self.find(i);
            *sizes.entry(root).or_insert(0) += 1;
        }
        
        let mut size_vec: Vec<usize> = sizes.values().cloned().collect();
        size_vec.sort_by(|a, b| b.cmp(a)); // Sort descending
        size_vec
    }
}

#[aoc(day8, part1)]
pub fn part1(input: &str) -> u64 {
    let points = parse(input);
    let n = points.len();
    
    // Generate all pairs with their distances
    let mut edges: Vec<(i64, usize, usize)> = Vec::new();
    for i in 0..n {
        for j in (i + 1)..n {
            let dist_sq = points[i].distance_squared(&points[j]);
            edges.push((dist_sq, i, j));
        }
    }
    
    // Sort by distance (squared, but same ordering)
    edges.sort_by_key(|e| e.0);
    
    // Use Union-Find to make 1000 connections
    let mut uf = UnionFind::new(n);
    let mut connections = 0;
    
    for (_, i, j) in edges {
        // Try to connect - the problem says we connect the 1000 closest pairs
        // regardless of whether they're already in the same circuit
        connections += 1;
        uf.union(i, j);
        
        if connections >= 1000 {
            break;
        }
    }
    
    // Get the three largest circuit sizes and multiply them
    let sizes = uf.get_circuit_sizes();
    let result = sizes.iter().take(3).map(|&s| s as u64).product();
    
    result
}

#[aoc(day8, part2)]
pub fn part2(input: &str) -> i64 {
    let points = parse(input);
    let n = points.len();
    
    // Generate all pairs with their distances
    let mut edges: Vec<(i64, usize, usize)> = Vec::new();
    for i in 0..n {
        for j in (i + 1)..n {
            let dist_sq = points[i].distance_squared(&points[j]);
            edges.push((dist_sq, i, j));
        }
    }
    
    // Sort by distance (squared, but same ordering)
    edges.sort_by_key(|e| e.0);
    
    // Use Union-Find to connect until all are in one circuit
    let mut uf = UnionFind::new(n);
    let mut num_circuits = n;
    
    for (_, i, j) in edges {
        // Only count if this actually connects two different circuits
        if uf.union(i, j) {
            num_circuits -= 1;
            
            // When we reach 1 circuit, we've found the last connection
            if num_circuits == 1 {
                return points[i].x * points[j].x;
            }
        }
    }
    
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "162,817,812
57,618,57
906,360,560
592,479,940
352,342,300
466,668,158
542,29,236
431,825,988
739,650,466
52,470,668
216,146,977
819,987,18
117,168,530
805,96,715
346,949,466
970,615,88
941,993,340
862,61,35
984,92,344
425,690,689";

    #[test]
    fn test_part1_sample() {
        // After making 10 shortest connections on 20 boxes:
        // Circuits: 5, 4, 2, 2, 1, 1, 1, 1, 1, 1, 1 (11 circuits)
        // 5 * 4 * 2 = 40
        let points = parse(SAMPLE);
        let n = points.len();
        
        let mut edges: Vec<(i64, usize, usize)> = Vec::new();
        for i in 0..n {
            for j in (i + 1)..n {
                let dist_sq = points[i].distance_squared(&points[j]);
                edges.push((dist_sq, i, j));
            }
        }
        
        edges.sort_by_key(|e| e.0);
        
        let mut uf = UnionFind::new(n);
        let mut connections = 0;
        
        for (_, i, j) in edges {
            connections += 1;
            uf.union(i, j);
            
            if connections >= 10 {
                break;
            }
        }
        
        let sizes = uf.get_circuit_sizes();
        let result: u64 = sizes.iter().take(3).map(|&s| s as u64).product();
        
        assert_eq!(result, 40);
    }

    #[test]
    fn test_part2_sample() {
        // The last connection is between 216,146,977 and 117,168,530
        // 216 * 117 = 25272
        assert_eq!(part2(SAMPLE), 25272);
    }
}
