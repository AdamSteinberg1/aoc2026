#[derive(Default)]
pub struct Day7;

use crate::solution::Solution;
use anyhow::{Context, Result, bail, ensure};
use itertools::Itertools;
use num_complex::Complex;
use num_integer::gcd;
use std::collections::HashMap;
use std::str::FromStr;

type Point = Complex<i64>;

type Id = [u8; 8];

/// Copies an ASCII string of at most 8 bytes into a zero-padded `Id`.
fn parse_id(text: &str) -> Result<Id> {
    let mut id = Id::default();
    ensure!(
        text.len() <= id.len(),
        "id is longer than {} bytes: {}",
        id.len(),
        text
    );
    id[..text.len()].copy_from_slice(text.as_bytes());
    Ok(id)
}

#[derive(Debug)]
enum Instruction {
    At { id: Id, position: Point },
    From { id: Id, offset: Point, origin: Id },
    Between { id: Id, endpoints: [Id; 2] },
}

impl Instruction {
    fn get_id(&self) -> Id {
        match *self {
            Instruction::At { id, .. } => id,
            Instruction::From { id, .. } => id,
            Instruction::Between { id, .. } => id,
        }
    }

    fn get_ids(&self) -> impl Iterator<Item = Id> {
        self.coefficients().map(|(id, _)| id)
    }

    /// Returns the coefficients of this instruction's linear equation, each paired with the id it
    /// multiplies.
    fn coefficients(&self) -> impl Iterator<Item = (Id, i64)> {
        match *self {
            Instruction::At { id, .. } => [Some((id, 1)), None, None],
            Instruction::From { id, origin, .. } => [Some((id, 1)), Some((origin, -1)), None],
            Instruction::Between {
                id,
                endpoints: [end1, end2],
            } => [Some((id, 2)), Some((end1, -1)), Some((end2, -1))],
        }
        .into_iter()
        .flatten()
    }

    fn point(&self) -> Point {
        match self {
            Instruction::At { position, .. } => *position,
            Instruction::From { offset, .. } => *offset,
            _ => Point::ZERO,
        }
    }
}

impl FromStr for Instruction {
    type Err = anyhow::Error;
    fn from_str(line: &str) -> Result<Self> {
        let tokens = line.split_whitespace().collect::<Vec<_>>();
        Ok(match tokens.as_slice() {
            [id, "is", "at", coords] => {
                let (x, y) = coords
                    .split_once(",")
                    .context("Could not parse coordinate")?;
                let x = x.parse::<i64>()?;
                let y = y.parse::<i64>()?;
                Instruction::At {
                    id: parse_id(id)?,
                    position: Complex::new(x, y),
                }
            }
            [id, "is", offset, "from", origin] => {
                let (x, y) = offset.split_once(",").context("Could not parse offset")?;
                let x = x.parse::<i64>()?;
                let y = y.parse::<i64>()?;
                Instruction::From {
                    id: parse_id(id)?,
                    offset: Complex::new(x, y),
                    origin: parse_id(origin)?,
                }
            }
            [id, "is", "between", end1, "and", end2] => Instruction::Between {
                id: parse_id(id)?,
                endpoints: [parse_id(end1)?, parse_id(end2)?],
            },
            _ => bail!("unrecognized instruction: {}", line),
        })
    }
}

fn midpoint(p1: Point, p2: Point) -> Point {
    (p1 + p2) / 2
}

fn eval(id: Id, instructions: &HashMap<Id, Instruction>) -> Point {
    match instructions[&id] {
        Instruction::At { position, .. } => position,
        Instruction::From { offset, origin, .. } => offset + eval(origin, instructions),
        Instruction::Between {
            endpoints: [end1, end2],
            ..
        } => midpoint(eval(end1, instructions), eval(end2, instructions)),
    }
}

/// A linear equation of the form `a_1*x_1 + ... + a_n*x_n = b`.
#[derive(Clone)]
struct LinearEquation {
    /// The `a_i` that multiply `x_i`, indexed by column.
    coefficients: Vec<i64>,
    /// The constant `b`.
    constant: Complex<i64>,
}

impl LinearEquation {
    /// Builds the equation for `instruction`, with one coefficient per column in `id_to_column`.
    fn from_instruction(instruction: &Instruction, id_to_column: &HashMap<Id, usize>) -> Self {
        let mut coefficients = vec![0; id_to_column.len()];
        for (id, coefficient) in instruction.coefficients().into_grouping_map().sum() {
            coefficients[id_to_column[&id]] = coefficient;
        }
        Self {
            coefficients,
            constant: instruction.point(),
        }
    }

    fn scale(&mut self, factor: i64) {
        for coefficient in &mut self.coefficients {
            *coefficient *= factor;
        }
        self.constant *= factor;
    }

    fn unscale(&mut self, divisor: i64) {
        for coefficient in &mut self.coefficients {
            *coefficient /= divisor;
        }
        self.constant /= divisor;
    }

    /// Adds `factor` times `other` to this equation.
    fn add_scaled(&mut self, other: &LinearEquation, factor: i64) {
        for (coefficient, addend) in self.coefficients.iter_mut().zip(&other.coefficients) {
            *coefficient += factor * addend;
        }
        self.constant += other.constant * factor;
    }

    /// Divides this equation by the gcd of its coefficients and constant.
    fn reduce(&mut self) {
        let gcd = self
            .coefficients
            .iter()
            .copied()
            .chain([self.constant.re, self.constant.im])
            .reduce(gcd)
            .unwrap_or_default();

        if gcd != 0 {
            self.unscale(gcd);
        }
    }
}

struct LinearSystem {
    equations: Vec<LinearEquation>,
    /// The column each id's coefficient is stored in.
    id_to_column: HashMap<Id, usize>,
}

impl LinearSystem {
    fn entry(&self, row: usize, column: usize) -> i64 {
        self.equations[row].coefficients[column]
    }

    fn scale(&mut self, row: usize, factor: i64) {
        self.equations[row].scale(factor);
    }

    fn reduce(&mut self, row: usize) {
        self.equations[row].reduce();
    }

    fn swap(&mut self, first_row: usize, second_row: usize) {
        self.equations.swap(first_row, second_row);
    }

    fn add_scaled(&mut self, src: usize, target: usize, factor: i64) {
        let [src, target] = self
            .equations
            .get_disjoint_mut([src, target])
            .expect("src and target must never be the same row");
        target.add_scaled(src, factor);
    }

    fn solve_for_id(&mut self, id: Id) -> Option<Point> {
        let &column = self.id_to_column.get(&id)?;
        self.solve(column)
    }

    fn solve(&mut self, target_column: usize) -> Option<Point> {
        let column_count = self.id_to_column.len();
        let first_unpivoted_row = (0..column_count)
            .filter(|&column| column != target_column)
            .fold(0, |row, column| {
                let has_pivot = self.eliminate_column(column, row);
                if has_pivot { row + 1 } else { row }
            });

        let target_row = self.find_pivot(target_column, first_unpivoted_row)?;
        let target_equation = &self.equations[target_row];
        let coefficient = target_equation.coefficients[target_column];
        let solution = target_equation.constant / coefficient;
        Some(solution)
    }

    /// Returns the row at or below `first_row` whose entry in `column` is nonzero and smallest in
    /// magnitude.
    fn find_pivot(&self, column: usize, first_row: usize) -> Option<usize> {
        self.equations
            .iter()
            .enumerate()
            .skip(first_row)
            .filter(|(_, equation)| equation.coefficients[column] != 0)
            .min_by_key(|(_, equation)| equation.coefficients[column].abs())
            .map(|(index, _)| index)
    }

    /// Swaps a pivot for `column` into `pivot_row` and clears `column` in every row below it.
    /// Returns whether `column` has a pivot.
    fn eliminate_column(&mut self, column: usize, pivot_row: usize) -> bool {
        let Some(found_row) = self.find_pivot(column, pivot_row) else {
            return false;
        };

        self.swap(found_row, pivot_row);
        let pivot = self.entry(pivot_row, column);
        for row in pivot_row + 1..self.equations.len() {
            let entry = self.entry(row, column);
            if entry == 0 {
                continue;
            }
            self.scale(row, pivot);
            self.add_scaled(pivot_row, row, -entry);
            self.reduce(row);
        }
        true
    }
}

impl FromIterator<Instruction> for LinearSystem {
    fn from_iter<I: IntoIterator<Item = Instruction>>(instructions: I) -> Self {
        let instructions = instructions.into_iter().collect::<Vec<_>>();
        let id_to_column = assign_columns(&instructions);
        let equations = instructions
            .iter()
            .map(|instruction| LinearEquation::from_instruction(instruction, &id_to_column))
            .collect();

        Self {
            equations,
            id_to_column,
        }
    }
}

/// Assigns each id that appears in `instructions` its own column, in sorted id order.
fn assign_columns(instructions: &[Instruction]) -> HashMap<Id, usize> {
    instructions
        .iter()
        .flat_map(Instruction::get_ids)
        .sorted()
        .dedup()
        .enumerate()
        .map(|(column, id)| (id, column))
        .collect()
}

impl Solution for Day7 {
    type Part1Output = String;
    fn part1(&self, input: &str) -> Result<Self::Part1Output> {
        let instructions = input
            .lines()
            .map(str::parse)
            .map_ok(|instr: Instruction| (instr.get_id(), instr))
            .collect::<Result<HashMap<_, _>>>()?;
        let shovel = parse_id("SHOVEL")?;
        let location = eval(shovel, &instructions);
        Ok(format!("({},{})", location.re, location.im))
    }

    type Part2Output = String;
    fn part2(&self, input: &str) -> Result<Self::Part2Output> {
        let mut system = input
            .lines()
            .map(str::parse)
            .process_results(|instructions| instructions.collect::<LinearSystem>())?;
        let x = parse_id("X")?;
        let location = system.solve_for_id(x).context("cannot find X")?;
        Ok(format!("({},{})", location.re, location.im))
    }
}
