use aoc_runner_derive::aoc;

fn parse(input: &str) -> Vec<(char, i32)> {
    input
        .lines()
        .map(|line| {
            let direction = line.chars().next().unwrap();
            let distance: i32 = line[1..].parse().unwrap();
            (direction, distance)
        })
        .collect()
}

#[aoc(day1, part1)]
pub fn part1(input: &str) -> u32 {
    let rotations = parse(input);
    let mut position: i32 = 50;
    let mut count = 0;

    for (direction, distance) in rotations {
        match direction {
            'L' => position = (position - distance).rem_euclid(100),
            'R' => position = (position + distance).rem_euclid(100),
            _ => panic!("Unknown direction: {}", direction),
        }
        if position == 0 {
            count += 1;
        }
    }

    count
}

#[aoc(day1, part2)]
pub fn part2(input: &str) -> u64 {
    let rotations = parse(input);
    let mut position: i32 = 50;
    let mut count: u64 = 0;

    for (direction, distance) in rotations {
        // Count how many times we pass through or land on 0 during this rotation
        // We count hitting 0 as we move, not counting the starting position
        let (new_position, zeros) = match direction {
            'L' => {
                // Moving left (decreasing numbers, wrapping from 0 to 99)
                let new_pos = (position - distance).rem_euclid(100);
                // When going left from position by distance steps:
                // We hit 0 when we step from 1 to 0 (or land on 0)
                // First time we hit 0 is after (position) steps (if position > 0)
                // Or after (position + 100) steps if position == 0 (full wrap)
                let steps_to_first_zero = if position == 0 { 100 } else { position };
                let zeros = if distance >= steps_to_first_zero {
                    // We hit 0 at least once
                    let remaining = distance - steps_to_first_zero;
                    // After hitting 0, every 100 steps we hit it again
                    1 + remaining / 100
                } else {
                    0
                };
                (new_pos, zeros)
            }
            'R' => {
                // Moving right (increasing numbers, wrapping from 99 to 0)
                let new_pos = (position + distance).rem_euclid(100);
                // When going right from position by distance steps:
                // We hit 0 when we step from 99 to 0
                // First time: need to go (100 - position) steps to reach 0
                // But if position == 0, we need to go full 100 steps to come back
                let steps_to_first_zero = if position == 0 { 100 } else { 100 - position };
                let zeros = if distance >= steps_to_first_zero {
                    let remaining = distance - steps_to_first_zero;
                    1 + remaining / 100
                } else {
                    0
                };
                (new_pos, zeros)
            }
            _ => panic!("Unknown direction: {}", direction),
        };
        
        count += zeros as u64;
        position = new_position;
    }

    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_part1() {
        let input = "L68
L30
R48
L5
R60
L55
L1
L99
R14
L82";

        assert_eq!(part1(input), 3);
    }

    #[test]
    fn sample_part2() {
        let input = "L68
L30
R48
L5
R60
L55
L1
L99
R14
L82";

        assert_eq!(part2(input), 6);
    }

    #[test]
    fn test_r1000_from_50() {
        // From the problem: R1000 from 50 should hit 0 ten times
        let input = "R1000";
        // Starting at 50, going right 1000 steps
        // First 0 at 50 steps (position 0), then every 100 steps: 50, 150, 250, 350, 450, 550, 650, 750, 850, 950
        // That's 10 times
        assert_eq!(part2(input), 10);
    }
}
