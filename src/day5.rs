#[derive(Default)]
pub struct Day5;

use crate::solution::Solution;
use anyhow::{Result, bail};
use std::collections::{HashSet, VecDeque};
use std::str::FromStr;

enum Operation {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    Oct,
    Bksp,
}

impl Operation {
    fn apply(&self, num: u32) -> u32 {
        let applied = match *self {
            Operation::Append(operand) => append(num, operand),
            Operation::Multiply(operand) => num * operand as u32,
            Operation::Divide(operand) => num / operand as u32,
            Operation::Replace(pattern, replacement) => replace(num, pattern, replacement),
            Operation::Oct => octal(num),
            Operation::Bksp => num / 10,
        };

        if applied > 9999 { num } else { applied }
    }
}

impl FromStr for Operation {
    type Err = anyhow::Error;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(match value.as_bytes() {
            b"[bksp]" => Operation::Bksp,
            b"[oct]" => Operation::Oct,
            [b'[', num, b']'] => Operation::Append(to_int(num)),
            [b'[', b'*', num, b']'] => Operation::Multiply(to_int(num)),
            [b'[', b'/', num, b']'] => Operation::Divide(to_int(num)),
            [b'[', a, b'-', b'>', b, b']'] => Operation::Replace(to_int(a), to_int(b)),
            _ => bail!("invalid operation"),
        })
    }
}

//converts a byte representing a single digit value in ASCII into the int that has that value
fn to_int(num: &u8) -> u8 {
    num - b'0'
}

fn octal(n: u32) -> u32 {
    if n < 8 {
        n
    } else {
        (n % 8) + 10 * octal(n / 8)
    }
}

fn append(left: u32, right: u8) -> u32 {
    let shift_amount = right.ilog10() + 1;
    left * 10_u32.pow(shift_amount) + right as u32
}

fn replace(num: u32, pattern: u8, replacement: u8) -> u32 {
    let num = num.to_string();
    let pattern = pattern.to_string();
    let replacement = replacement.to_string();
    let modified = num.replace(&pattern, &replacement);
    modified
        .parse()
        .expect("The string came from u32, should be parseable")
}

fn bfs<F, I>(get_neighbors: F, max_depth: u32) -> HashSet<u32>
where
    F: Fn(u32) -> I,
    I: Iterator<Item = u32>,
{
    let mut queue = VecDeque::from([(0_u32, 0_u32)]);
    let mut visited = HashSet::new();

    while let Some((current, depth)) = queue.pop_front() {
        let is_new = visited.insert(current);
        let within_depth = depth < max_depth;
        if is_new && within_depth {
            for n in get_neighbors(current) {
                queue.push_back((n, depth + 1));
            }
        }
    }
    visited
}

fn bfs_unlimited<F, I>(get_neighbors: F) -> HashSet<u32>
where
    F: Fn(u32) -> I,
    I: Iterator<Item = u32>,
{
    bfs(get_neighbors, u32::MAX)
}

fn parse_operations(input: &str) -> Result<Vec<Operation>> {
    input.split_whitespace().map(str::parse).collect()
}

fn apply_all(num: u32, operations: &[Operation]) -> impl Iterator<Item = u32> + '_ {
    operations.iter().map(move |op| op.apply(num))
}

impl Solution for Day5 {
    type Part1Output = u32;
    fn part1(&self, input: &str) -> Result<Self::Part1Output> {
        let operations = parse_operations(input)?;
        let visited = bfs(|num| apply_all(num, &operations), 3);
        Ok(visited.iter().sum())
    }

    type Part2Output = u32;
    fn part2(&self, input: &str) -> Result<Self::Part2Output> {
        let operations = parse_operations(input)?;
        let visited = bfs_unlimited(|num| apply_all(num, &operations));
        Ok(visited.iter().sum())
    }
}
