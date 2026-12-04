#[derive(Default)]
pub struct Day4;

use crate::solution::Solution;
use anyhow::{bail, Result};
use itertools::Itertools;

#[derive(PartialEq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

impl TryFrom<char> for Color {
    type Error = anyhow::Error;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        Ok(match c {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            '?' => Self::Unknown,
            _ => bail!("invalid color"),
        })
    }
}

// Returns true if some instruction list of length `period` when repeated
// produces the barcode.
fn is_valid_period(period: usize, barcode: &[Color]) -> bool {
    (0..period).all(|offset| known_colors_agree(period, offset, barcode))
}

// Returns true if the colors at positions `offset`, `offset + period`,
// `offset + 2 * period`, ... of `barcode` are all the same.
fn known_colors_agree(period: usize, offset: usize, barcode: &[Color]) -> bool {
    barcode
        .iter()
        .skip(offset)
        .step_by(period)
        .filter(|color| **color != Color::Unknown) //skip unknown colors
        .all_equal()
}

fn count_instructions(barcode: &[Color]) -> usize {
    (1..barcode.len())
        .find(|&n| is_valid_period(n, barcode))
        .unwrap_or(barcode.len())
}

impl Solution for Day4 {
    type Part1Output = usize;
    fn part1(&self, input: &str) -> Result<Self::Part1Output> {
        input
            .lines()
            .map(|line| {
                line.chars()
                    .map(char::try_into)
                    .collect::<Result<Vec<_>, _>>()
            })
            .map_ok(|barcode| count_instructions(&barcode))
            .sum()
    }

    type Part2Output = usize;
    fn part2(&self, input: &str) -> Result<Self::Part2Output> {
        input
            .chars()
            .filter(|c| !c.is_whitespace())
            .map(char::try_into)
            .collect::<Result<Vec<_>, _>>()
            .map(|barcode| count_instructions(&barcode))
    }
}
