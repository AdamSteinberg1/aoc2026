#[derive(Default)]
pub struct Day8;

use crate::solution::Solution;
use anyhow::{ensure, Context, Result};
use itertools::Itertools;

// The sequence starts with the seed. Block `k`, counting from 0, is then appended: the `k + 1`
// characters at indices `k..=2k`, reversed.

/// Parses the seed, the 0-based index of the password's first character, and the password
/// length. The input gives the start as a 1-based position.
fn parse(input: &str) -> Result<(&str, usize, usize)> {
    let [seed, start, length] = input
        .lines()
        .filter_map(|line| line.rsplit_once(' '))
        .map(|(_, value)| value)
        .collect_array()
        .context("cannot parse input")?;
    ensure!(seed.is_ascii(), "seed is not ASCII: {seed}");
    let start = start
        .parse::<usize>()?
        .checked_sub(1)
        .context("password start must be at least 1")?;
    Ok((seed, start, length.parse()?))
}

/// Returns the password of `length` characters whose first character is at index `start`.
fn password(seed: &str, start: usize, length: usize) -> String {
    let seed = seed.as_bytes();
    let password = (start..start + length)
        .map(|index| seed[seed_index(index, seed.len())])
        .collect();
    String::from_utf8(password).expect("seed is ASCII")
}

/// Returns the earlier index whose character `index` holds a copy of. `index` must lie past the
/// seed.
fn source_index(index: usize, seed_length: usize) -> usize {
    let offset_past_seed = index - seed_length;
    // Block `k` starts `k(k+1)/2` characters past the seed, so the block holding `index` is the
    // largest `k` with `k(k+1)/2 <= offset_past_seed`.
    let block = ((1 + 8 * offset_past_seed).isqrt() - 1) / 2; // quadratic formula
    let block_start = seed_length + block * (block + 1) / 2; // triangular number formula
    let offset_in_block = index - block_start;
    2 * block - offset_in_block
}

/// Follows copies back from `index` to the seed index its character comes from.
fn seed_index(index: usize, seed_length: usize) -> usize {
    if index < seed_length {
        return index;
    }
    seed_index(source_index(index, seed_length), seed_length)
}

impl Solution for Day8 {
    type Part1Output = String;
    fn part1(&self, input: &str) -> Result<Self::Part1Output> {
        let (seed, start, length) = parse(input)?;
        Ok(password(seed, start, length))
    }

    type Part2Output = String;
    fn part2(&self, input: &str) -> Result<Self::Part2Output> {
        let (seed, start, length) = parse(input)?;
        Ok(password(seed, start + 100_000_000_000_000, length))
    }
}
