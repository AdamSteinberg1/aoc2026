#[derive(Default)]
pub struct Day1;

use crate::solution::Solution;
use anyhow::Result;
use itertools::Itertools;
use std::cmp::Ordering;

type Entry = (usize, usize);

impl Solution for Day1 {
    type Part1Output = usize;
    fn part1(&self, input: &str) -> Result<Self::Part1Output> {
        solve(input, |(_, a), (_, b)| b.cmp(a))
    }

    type Part2Output = usize;
    fn part2(&self, input: &str) -> Result<Self::Part2Output> {
        solve(input, |(_, a), (_, b)| a.cmp(b))
    }
}

fn solve(input: &str, compare: fn(&Entry, &Entry) -> Ordering) -> Result<usize> {
    let counts = input
        .lines()
        .map(|line| line.parse::<usize>())
        .process_results(|values| values.counts())?;
    let selected = counts
        .into_iter()
        .k_smallest_by(3, compare)
        .map(|(value, _)| value);
    let product = selected.product();
    Ok(product)
}
