use std::{ops::BitXor, fmt::{Display, Formatter}};

use croaring::Bitmap;
use hashbrown::HashMap;

#[derive(Clone, Debug)]
pub struct BitGrid {
    pub rows: HashMap<u32, Bitmap>,
}

impl BitGrid {
    pub fn new() -> Self {
        Self {
            rows: HashMap::new(),
        }
    }

    pub fn from_lines<L>(lines: L) -> Self where L: IntoIterator<Item = String> {
        let mut result = Self::new();
        for (y, line) in lines.into_iter().enumerate() {
            // println!("Line: {}", line);
            for (x, c) in line.chars().enumerate() {
                if c == '#' {
                    result.add(x as u32, y as u32);
                }
            }
        }
        result
    }

    pub fn fill(&mut self, x: u32, y: u32, width: u32, height: u32) {
        for row in y..=(y + height) {
            let bitmap = self.rows.entry(row).or_insert(Bitmap::new());
            bitmap.add_range(x..=(x + width));
            bitmap.run_optimize();
        }
    }

    pub fn remove_row_range(&mut self, y: u32, min_x: u32, max_x: u32) {
        if let Some(row) = self.rows.get_mut(&y) {
            row.remove_range(min_x..=max_x);
            row.run_optimize();
            if row.is_empty() {
                self.rows.remove(&y);
            }
        }
    }

    pub fn count(&self) -> u64 {
        self.rows.values().map(|r| r.cardinality()).sum()
    }

    pub fn iter(&self) -> impl Iterator<Item = (u32, u32)> + '_ {
        self.rows
            .iter()
            .flat_map(|(y, row)| row.iter().map(move |x| (x, *y)))
    }

    pub fn remove(&mut self, x: u32, y: u32) {
        if let Some(row) = self.rows.get_mut(&y) {
            row.remove(x);
            row.run_optimize();
            if row.is_empty() {
                self.rows.remove(&y);
            }
        }
    }

    pub fn bounds(&self) -> (u32, u32, u32, u32) {
        let count = self.rows.len();

        if count == 0 {
            return (0, 0, 0, 0);
        }

        if count == 1 {
            let (y, row) = self.rows.iter().next().unwrap();
            return (
                row.minimum().unwrap_or(0),
                row.maximum().unwrap_or(0),
                *y,
                *y,
            );
        }

        let (min_x, max_x, min_y, max_y) = self
            .rows
            .iter()
            .map(|(y, row)| {
                (
                    row.minimum().unwrap_or(u32::MAX),
                    row.maximum().unwrap_or(u32::MIN),
                    *y,
                )
            })
            .fold(
                (u32::MAX, u32::MIN, u32::MAX, u32::MIN),
                |(min_x, max_x, min_y, max_y), (x, y, z)| {
                    (min_x.min(x), max_x.max(y), min_y.min(z), max_y.max(z))
                },
            );

        (min_x, max_x, min_y, max_y)
    }

    pub fn size(&self) -> (u32, u32) {
        let (min_x, max_x, min_y, max_y) = self.bounds();
        (max_x - min_x + 1, max_y - min_y + 1)
    }

    pub fn extract(&self, x: u32, y: u32, w: u32, h: u32) -> Vec<Vec<bool>> {
        let mut result = vec![vec![false; w as usize]; h as usize];

        for row in y..=(y + h) {
            if let Some(bitmap) = self.rows.get(&row) {
                for col in x..=(x + w) {
                    if bitmap.contains(col) {
                        result[(row - y) as usize][(col - x) as usize] = true;
                    }
                }
            }
        }

        result
    }

    pub fn add(&mut self, x: u32, y: u32) {
        let bitmap = self.rows.entry(y).or_insert(Bitmap::new());
        bitmap.add(x);
        bitmap.run_optimize();
    }

    pub fn shift(&mut self, dx: i32, dy: i32) {
        let mut new_rows = HashMap::new();
        for (y, row) in self.rows.drain() {
            let new_y = (y as i64 + dy as i64) as u32;
            let new_row = new_rows.entry(new_y).or_insert(Bitmap::new());
            for x in row.iter() {
                let new_x = (x as i64 + dx as i64) as u32;
                // println!("{} -> {}", x, new_x);
                new_row.add(new_x);
            }
            new_row.run_optimize();
        }
        self.rows = new_rows;
    }

    pub fn and(&self, other: &Self) -> Self {
        let mut result = Self::new();
        for (y, row) in self.rows.iter() {
            if let Some(other_row) = other.rows.get(y) {
                let new_row = row.and(other_row);
                if !new_row.is_empty() {
                    result.rows.insert(*y, new_row);
                }
            }
        }
        result
    }

    pub fn xor(&self, other: &Self) -> Self {
        let mut result = self.clone();
        for (y, row) in other.rows.iter() {
            let new_row = result.rows.entry(*y).or_insert(Bitmap::new());
            new_row.xor_inplace(row);
            new_row.run_optimize();
        }
        result
    }

    pub fn or(&self, other: &Self) -> Self {
        let mut result = self.clone();
        for (y, row) in other.rows.iter() {
            let new_row = result.rows.entry(*y).or_insert(Bitmap::new());
            new_row.or_inplace(row);
            new_row.run_optimize();
        }
        result
    }

    pub fn assign_or(&mut self, other: &Self) {
        for (y, other_row) in other.rows.iter() {
            let row = self.rows.entry(*y).or_insert(Bitmap::new());
            row.or_inplace(other_row);
            row.run_optimize();
        }
    }

    pub fn equals(&self, other: &Self) -> bool {
        self.rows == other.rows
    }

    pub fn print(&self) {
        println!("{}", self);
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn intersect(&self, other: &Self) -> bool {
        let (big, little) = (self, other);
        if big.rows.len() < little.rows.len() {
            return little.intersect(big);
        }

        for (y, row) in little.rows.iter() {
            if let Some(other_row) = big.rows.get(y) {
                if row.intersect(other_row) {
                    return true;
                }
            }
        }
        false
    }

    pub fn transpose(&self) -> Self {
        let mut result = Self::new();
        for (y, row) in self.rows.iter() {
            for x in row.iter() {
                let new_row = result.rows.entry(x).or_insert(Bitmap::new());
                new_row.add(*y);
            }
        }
        result
    }
}

impl Default for BitGrid {
    fn default() -> Self {
        Self::new()
    }
}

impl BitXor for &BitGrid {
    type Output = BitGrid;

    fn bitxor(self, rhs: Self) -> Self::Output {
        self.xor(rhs)
    }
}

impl Display for BitGrid {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let bounds = self.bounds();
        let (min_x, max_x, min_y, max_y) = bounds;

        for y in min_y..=max_y {
            for x in min_x..=max_x {
                if let Some(row) = self.rows.get(&y) {
                    if row.contains(x) {
                        write!(f, "#")?;
                    } else {
                        write!(f, ".")?;
                    }
                } else {
                    write!(f, ".")?;
                }
            }
            writeln!(f)?;
        }

        Ok(())
    }
}
