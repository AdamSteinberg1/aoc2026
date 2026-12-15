#[derive(Default)]
pub struct Day3;

use crate::solution::Solution;
use anyhow::{Context, Result, bail};
use itertools::Itertools;
use num_complex::Complex;
use std::str::FromStr;

type Point = Complex<isize>;

struct Square {
    points: [Point; 4],
}

impl Square {
    fn new(bottom_left: Point, side_length: isize) -> Self {
        let up = Point::new(0, side_length);
        let right = Point::new(side_length, 0);
        Self {
            points: [
                bottom_left,
                bottom_left + right,
                bottom_left + up,
                bottom_left + up + right,
            ],
        }
    }
}

enum Entry {
    Tree,
    Ground,
}

impl TryFrom<char> for Entry {
    type Error = anyhow::Error;

    fn try_from(c: char) -> Result<Self> {
        match c {
            '.' => Ok(Entry::Ground),
            '#' => Ok(Entry::Tree),
            other => bail!("expected '.' or '#', found {other:?}"),
        }
    }
}

struct Map {
    elements: Vec<Entry>,
    width: isize,
    height: isize,
}

impl FromStr for Map {
    type Err = anyhow::Error;

    fn from_str(value: &str) -> Result<Self> {
        let width = value.lines().next().context("input is empty")?.len() as isize;
        let height = value.lines().count() as isize;
        let elements = value
            .chars()
            .filter(|c| !c.is_whitespace())
            .map(Entry::try_from)
            .collect::<Result<_>>()?;
        Ok(Self {
            width,
            height,
            elements,
        })
    }
}

impl Map {
    fn get(&self, point: Point) -> Option<&Entry> {
        let on_grid = (0..self.width).contains(&point.re) && (0..self.height).contains(&point.im);
        if !on_grid {
            return None;
        }
        let index = (self.height - 1 - point.im) * self.width + point.re;
        self.elements.get(index as usize)
    }

    fn is_tree(&self, point: Point) -> bool {
        matches!(self.get(point), Some(&Entry::Tree))
    }

    //get all points that are trees
    fn trees(&self) -> impl Iterator<Item = Point> {
        (0..self.width)
            .cartesian_product(0..self.height)
            .map(|(x, y)| Point::new(x, y))
            .filter(|&point| self.is_tree(point))
    }

    //check that the four corners are trees
    fn is_valid_square(&self, square: Square) -> bool {
        square.points.into_iter().all(|point| self.is_tree(point))
    }

    //count how many squares exist that have a specific bottom left corner
    fn count_squares(&self, bottom_left: Point) -> usize {
        let biggest_possible_length =
            (self.width - bottom_left.re).min(self.height - bottom_left.im);
        (1..biggest_possible_length)
            .filter(|&length| self.is_valid_square(Square::new(bottom_left, length)))
            .count()
    }

    fn count_all_squares(&self) -> usize {
        self.trees().map(|tree| self.count_squares(tree)).sum()
    }

    // Checks whether trees stand at the other two corners of the square that has `first` and
    // `second` as adjacent corners and lies to the left of the side from `first` to `second`.
    fn completes_square(&self, first: Point, second: Point) -> bool {
        let turned_side = (second - first) * Point::i();
        [second + turned_side, first + turned_side]
            .into_iter()
            .all(|corner| self.is_tree(corner))
    }

    fn count_all_rotated_squares(&self) -> usize {
        let trees: Vec<Point> = self.trees().collect();
        trees
            .iter()
            .cartesian_product(&trees)
            .filter(|&(&first, &second)| {
                //this filter prevents us from counting the same square multiple times
                let side = second - first;
                side.re > 0 && side.im >= 0
            })
            .filter(|&(&first, &second)| self.completes_square(first, second))
            .count()
    }
}

impl Solution for Day3 {
    type Part1Output = usize;
    fn part1(&self, input: &str) -> Result<Self::Part1Output> {
        let map = input.parse::<Map>()?;
        Ok(map.count_all_squares())
    }

    type Part2Output = usize;
    fn part2(&self, input: &str) -> Result<Self::Part2Output> {
        let map = input.parse::<Map>()?;
        Ok(map.count_all_rotated_squares())
    }
}
