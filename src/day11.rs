#[derive(Default)]
pub struct Day11;

use crate::solution::Solution;
use anyhow::{bail, Result};
use itertools::Itertools;
use std::cmp::PartialEq;
use std::str::FromStr;

enum Operation {
    Addition,
    Subtraction,
}

#[derive(PartialEq)]
enum Condition {
    LessThan(i64),
    GreaterThan(i64),
    None,
}

impl Condition {
    // whether the value meets the condition
    fn is_met_by(&self, value: i64) -> bool {
        match *self {
            Condition::LessThan(threshold) => value < threshold,
            Condition::GreaterThan(threshold) => value > threshold,
            Condition::None => true,
        }
    }

    // the range of values that meet this condition
    fn values_meeting(&self) -> Range {
        let (start, end) = match *self {
            Condition::LessThan(threshold) => (i64::MIN, threshold - 1),
            Condition::GreaterThan(threshold) => (threshold + 1, i64::MAX),
            Condition::None => (i64::MIN, i64::MAX),
        };
        Range { start, end }
    }

    // the range of values that do not meet the condition
    fn values_not_meeting(&self) -> Range {
        let (start, end) = match *self {
            Condition::LessThan(threshold) => (threshold, i64::MAX),
            Condition::GreaterThan(threshold) => (i64::MIN, threshold),
            Condition::None => (i64::MAX, i64::MIN),
        };
        Range { start, end }
    }
}

impl TryFrom<&[&str]> for Condition {
    type Error = anyhow::Error;
    // parses the tokens that follow an operation, such as ["if", "acc", "<", "5"],
    // where no tokens means there is no condition
    fn try_from(tokens: &[&str]) -> Result<Self, Self::Error> {
        Ok(match tokens {
            [] => Condition::None,
            ["if", "acc", "<", threshold] => Condition::LessThan(threshold.parse()?),
            ["if", "acc", ">", threshold] => Condition::GreaterThan(threshold.parse()?),
            _ => bail!("invalid condition"),
        })
    }
}

struct Instruction {
    operation: Operation,
    value: i64,
    condition: Condition,
}

impl Instruction {
    // the value of acc after this instruction runs, which is unchanged when the condition is not met
    fn apply(&self, acc: i64) -> i64 {
        if self.condition.is_met_by(acc) {
            match self.operation {
                Operation::Addition => self.value + acc,
                Operation::Subtraction => self.value - acc,
            }
        } else {
            acc
        }
    }

    // the values that this instruction turns into a value in the given range
    fn apply_in_reverse_to_range(&self, range: Range) -> impl Iterator<Item = Range> {
        let (start, end) = match self.operation {
            Operation::Addition => (range.start - self.value, range.end - self.value),
            Operation::Subtraction => (self.value - range.end, self.value - range.start),
        };
        let before_operation = Range { start, end };
        let changed = before_operation.intersection(&self.condition.values_meeting());
        let unchanged = range.intersection(&self.condition.values_not_meeting());
        [changed, unchanged]
            .into_iter()
            .filter(|range| !range.is_empty())
    }
}

impl FromStr for Instruction {
    type Err = anyhow::Error;
    // parses a line such as "acc = acc + 5 if acc < 10" or "acc = 5 - acc"
    fn from_str(line: &str) -> Result<Self, Self::Err> {
        let tokens = line.split_whitespace().collect::<Vec<_>>();
        Ok(match tokens.as_slice() {
            ["acc", "=", "acc", "+", value, condition @ ..] => Instruction {
                operation: Operation::Addition,
                value: value.parse()?,
                condition: condition.try_into()?,
            },
            ["acc", "=", value, "-", "acc", condition @ ..] => Instruction {
                operation: Operation::Subtraction,
                value: value.parse()?,
                condition: condition.try_into()?,
            },
            _ => bail!("invalid instruction: {}", line),
        })
    }
}

// a range of integers, inclusive of start and end, which is empty when start > end
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Range {
    start: i64,
    end: i64,
}

impl Range {
    // whether the range contains no integers
    fn is_empty(&self) -> bool {
        self.start > self.end
    }

    // the numbers in both ranges, which is an empty range when they don't overlap
    fn intersection(&self, other: &Self) -> Self {
        Self {
            start: self.start.max(other.start),
            end: self.end.min(other.end),
        }
    }

    // whether any integers exist between the two ranges
    fn has_gap(&self, other: &Self) -> bool {
        let overlap = self.intersection(other);
        overlap.start - overlap.end > 1
    }

    // the combined range, or None when there is a gap between the two
    fn union(&self, other: &Self) -> Option<Self> {
        if self.has_gap(other) {
            None
        } else {
            Some(Self {
                start: self.start.min(other.start),
                end: self.end.max(other.end),
            })
        }
    }

    // how many integers are in the range
    fn size(&self) -> i64 {
        if self.is_empty() {
            0
        } else {
            self.end - self.start + 1
        }
    }
}

impl From<i64> for Range {
    // a single value is represented as both its start and end
    fn from(value: i64) -> Self {
        Range {
            start: value,
            end: value,
        }
    }
}

// parses one instruction per line
fn parse_instructions(input: &str) -> Result<Vec<Instruction>> {
    input
        .lines()
        .map(|line| line.parse::<Instruction>())
        .collect()
}

// the final value of acc after running every instruction in order
fn apply_instructions(start: i64, instructions: &[Instruction]) -> i64 {
    instructions
        .iter()
        .fold(start, |acc, instruction| instruction.apply(acc))
}

// the ranges of start values that the instructions turn into the given end value
fn apply_instructions_in_reverse(end: i64, instructions: &[Instruction]) -> Vec<Range> {
    instructions
        .iter()
        .rev()
        .fold(vec![end.into()], |ranges_after, instruction| {
            let ranges_before = ranges_after
                .into_iter()
                .flat_map(|range| instruction.apply_in_reverse_to_range(range));
            merge(ranges_before)
        })
}

// sorts the ranges and combines those that overlap or are adjacent
fn merge(ranges: impl Iterator<Item = Range>) -> Vec<Range> {
    ranges
        .sorted()
        .coalesce(|current, next| current.union(&next).ok_or((current, next)))
        .collect()
}

impl Solution for Day11 {
    type Part1Output = i64;
    // the final value of acc when it starts at 2026
    fn part1(&self, input: &str) -> Result<Self::Part1Output> {
        let instructions = parse_instructions(input)?;
        let start = 2026;
        let end = apply_instructions(start, &instructions);
        Ok(end)
    }

    type Part2Output = i64;
    // how many start values of acc end at 2026
    fn part2(&self, input: &str) -> Result<Self::Part2Output> {
        let instructions = parse_instructions(input)?;
        let end = 2026;
        let starts = apply_instructions_in_reverse(end, &instructions);
        let count = starts.iter().map(Range::size).sum();
        Ok(count)
    }
}
