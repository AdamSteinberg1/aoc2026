#[derive(Default)]
pub struct Day2;

use crate::solution::Solution;
use anyhow::Result;

impl Solution for Day2 {
    type Part1Output = usize;
    fn part1(&self, input: &str) -> Result<Self::Part1Output> {
        let mut count = 0;
        let mut curr = 0;
        let instructions = input.chars().map(value);
        for instr in instructions {
            let distance = distance(instr, curr);
            curr = (curr + distance) % 6;
            count += distance;
        }
        Ok(count)
    }

    type Part2Output = usize;
    fn part2(&self, input: &str) -> Result<Self::Part2Output> {
        let frequencies = frequencies(input);
        let sum = total_distance(0, frequencies);
        Ok(sum)
    }
}

// recursively calculate the distance from the current color to the next best color,
// until no more colors remain
fn total_distance(curr: usize, mut frequencies: [usize; 6]) -> usize {
    let Some((curr, distance)) = (0..6)
        .filter(|&i| frequencies[i] != 0)
        .map(|waypoint| (waypoint, distance(waypoint, curr)))
        .max_by_key(|&(_, dist)| dist)
    else {
        return 0;
    };
    frequencies[curr] -= 1;
    if frequencies == [0; 6] {
        return distance;
    }

    distance + total_distance(curr, frequencies)
}

// the distance between two colors, only moving right
fn distance(color1: usize, color2: usize) -> usize {
    if color1 == color2 {
        return 6;
    }
    (6 + color1 - color2) % 6 // modulo 6 arithmetic, so we never underflow
}

// we convert all colors into a number, so we can do math with them
fn value(color: char) -> usize {
    match color {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("bad input"),
    }
}

// how often each color appears
// the index of the returned array signifies the color
fn frequencies(instructions: &str) -> [usize; 6] {
    let mut frequencies = [0; 6];
    for instr in instructions.chars() {
        let index = value(instr) as usize;
        frequencies[index] += 1;
    }
    frequencies
}
