#[derive(Default)]
pub struct Day9;

use crate::solution::Solution;
use anyhow::{Context, Result, bail};
use itertools::Itertools;
use std::iter;
use std::str::FromStr;
use strum::EnumIter;
use strum::IntoEnumIterator;

// a cell as (row, column)
type Position = (usize, usize);

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Tile {
    Obstructed,
    Damaged,
    Horizontal,
    Vertical,
    CornerF,
    Corner7,
    CornerJ,
    CornerL,
}

impl Tile {
    fn traces() -> impl Iterator<Item = Self> {
        [
            Self::Horizontal,
            Self::Vertical,
            Self::CornerF,
            Self::Corner7,
            Self::CornerJ,
            Self::CornerL,
        ]
        .into_iter()
    }

    // the directions a tile connects in
    fn connections(self) -> impl Iterator<Item = Direction> {
        match self {
            Self::Vertical => Some([Direction::Up, Direction::Down]),
            Self::Horizontal => Some([Direction::Left, Direction::Right]),
            Self::CornerF => Some([Direction::Right, Direction::Down]),
            Self::Corner7 => Some([Direction::Left, Direction::Down]),
            Self::CornerJ => Some([Direction::Up, Direction::Left]),
            Self::CornerL => Some([Direction::Up, Direction::Right]),
            _ => None,
        }
        .into_iter()
        .flatten()
    }

    fn connects(self, direction: Direction) -> bool {
        self.connections().contains(&direction)
    }

    // the directions a cell holding this tile may connect in
    fn candidates(self) -> DirectionSet {
        if self == Self::Damaged {
            Direction::iter().collect()
        } else {
            self.connections().collect()
        }
    }

    fn print_cost(self) -> usize {
        match self {
            Self::Vertical => 2,
            Self::Horizontal => 3,
            Self::CornerF => 5,
            Self::Corner7 => 7,
            Self::CornerL => 11,
            Self::CornerJ => 13,
            _ => 0,
        }
    }
}

impl TryFrom<char> for Tile {
    type Error = anyhow::Error;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        Ok(match value {
            '#' => Self::Obstructed,
            '.' => Self::Damaged,
            '-' => Self::Horizontal,
            '|' => Self::Vertical,
            'F' => Self::CornerF,
            'J' => Self::CornerJ,
            'L' => Self::CornerL,
            '7' => Self::Corner7,
            _ => bail!("Invalid tile value '{}'", value),
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, EnumIter)]
enum Direction {
    Up,
    Right,
    Down,
    Left,
}

impl Direction {
    fn opposite(self) -> Self {
        match self {
            Self::Up => Self::Down,
            Self::Right => Self::Left,
            Self::Down => Self::Up,
            Self::Left => Self::Right,
        }
    }
}

// a set of directions, stored as one bit per Direction
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
struct DirectionSet(u8);

impl DirectionSet {
    fn bit(direction: Direction) -> u8 {
        1 << direction as u8
    }

    fn contains(self, direction: Direction) -> bool {
        self.0 & Self::bit(direction) != 0
    }

    fn len(self) -> usize {
        self.0.count_ones() as usize
    }

    fn without(self, direction: Direction) -> Self {
        DirectionSet(self.0 & !Self::bit(direction))
    }

    fn iter(self) -> impl Iterator<Item = Direction> {
        Direction::iter().filter(move |&direction| self.contains(direction))
    }
}

impl FromIterator<Direction> for DirectionSet {
    fn from_iter<I: IntoIterator<Item = Direction>>(directions: I) -> Self {
        let bits = directions
            .into_iter()
            .fold(0, |bits, direction| bits | Self::bit(direction));
        DirectionSet(bits)
    }
}

struct Board {
    width: usize,
    height: usize,
    // for each cell, indexed by column + row * width, the directions it may connect in;
    // a cell with exactly two candidates is resolved
    candidates: Vec<DirectionSet>,
}

impl FromStr for Board {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let candidates = s
            .lines()
            .flat_map(str::chars)
            .map(Tile::try_from)
            .map_ok(Tile::candidates)
            .collect::<Result<Vec<_>>>()?;
        let width = s.lines().next().context("empty input")?.len();
        let height = s.lines().count();
        Ok(Board {
            width,
            height,
            candidates,
        })
    }
}

impl Board {
    fn index(&self, (row, column): Position) -> usize {
        column + row * self.width
    }

    fn candidates(&self, position: Position) -> DirectionSet {
        let index = self.index(position);
        self.candidates[index]
    }

    fn set_candidates(&mut self, position: Position, candidates: DirectionSet) {
        let index = self.index(position);
        self.candidates[index] = candidates;
    }

    fn is_resolved(&self, position: Position) -> bool {
        self.candidates(position).len() == 2
    }

    // the cell on the given side, or None beyond the grid border
    fn neighbor(&self, (row, column): Position, direction: Direction) -> Option<Position> {
        match direction {
            Direction::Up => row.checked_sub(1).map(|row| (row, column)),
            Direction::Right => (column + 1 < self.width).then_some((row, column + 1)),
            Direction::Down => (row + 1 < self.height).then_some((row + 1, column)),
            Direction::Left => column.checked_sub(1).map(|column| (row, column)),
        }
    }

    // true when the neighbor in `direction` also has the cell as a candidate
    fn connects_back(&self, position: Position, direction: Direction) -> bool {
        let neighbor = self.neighbor(position, direction);
        neighbor.is_some_and(|neighbor| self.candidates(neighbor).contains(direction.opposite()))
    }

    // the candidates of the cell whose neighbor also has the cell as a candidate
    fn mutual_candidates(&self, position: Position) -> DirectionSet {
        self.candidates(position)
            .iter()
            .filter(|&direction| self.connects_back(position, direction))
            .collect()
    }

    // follows resolved cells away from `position`, starting with the neighbor in `direction`;
    // returns the first unresolved cell reached
    fn chain_end(&self, position: Position, direction: Direction) -> Position {
        let first = self
            .neighbor(position, direction)
            .expect("candidate is on the grid");
        iter::successors(Some((position, first)), |&(previous, current)| {
            let next = self
                .candidates(current)
                .iter()
                .filter_map(|direction| self.neighbor(current, direction))
                .find(|&neighbor| neighbor != previous)?;
            Some((current, next))
        })
        .map(|(_, current)| current)
        .find(|&current| !self.is_resolved(current))
        .expect("chain ends at an unresolved cell")
    }

    fn leads_to_resolved(&self, position: Position, direction: Direction) -> bool {
        let neighbor = self.neighbor(position, direction);
        neighbor.is_some_and(|neighbor| self.is_resolved(neighbor))
    }

    // narrows the candidates of an unresolved cell to the mutual ones,
    // or to its two resolved neighbors when it has two
    // returns true if the candidates changed
    fn narrow_cell(&mut self, position: Position) -> bool {
        if self.is_resolved(position) {
            return false;
        }
        let mutual = self.mutual_candidates(position);
        let towards_resolved = mutual
            .iter()
            .filter(|&direction| self.leads_to_resolved(position, direction))
            .collect::<DirectionSet>();
        let narrowed = if towards_resolved.len() == 2 {
            towards_resolved
        } else {
            mutual
        };

        if narrowed == self.candidates(position) {
            false
        } else {
            self.set_candidates(position, narrowed);
            true
        }
    }

    // an unresolved cell with one resolved neighbor drops the cell at the far end of that chain;
    // a connection to that cell closes a loop
    // returns true if the candidates changed
    fn drop_chain_end(&mut self, position: Position) -> bool {
        if self.is_resolved(position) {
            return false;
        }
        let towards_resolved = self
            .candidates(position)
            .iter()
            .filter(|&direction| self.leads_to_resolved(position, direction))
            .exactly_one();
        let Ok(towards_chain) = towards_resolved else {
            return false;
        };
        let end = self.chain_end(position, towards_chain);
        let towards_end = self
            .candidates(position)
            .iter()
            .find(|&direction| self.neighbor(position, direction) == Some(end));
        let Some(towards_end) = towards_end else {
            return false;
        };
        let remaining = self.candidates(position).without(towards_end);
        self.set_candidates(position, remaining);
        true
    }

    fn narrow_cell_without_early_loop(&mut self, position: Position) -> bool {
        let narrowed = self.narrow_cell(position);
        let dropped = self.drop_chain_end(position);
        narrowed || dropped
    }

    // applies the rule to every cell, repeating until a pass changes no candidates
    fn apply_until_stable(&mut self, rule: fn(&mut Self, Position) -> bool) {
        let mut has_changed = false;
        for position in (0..self.height).cartesian_product(0..self.width) {
            has_changed |= rule(self, position);
        }
        if has_changed {
            self.apply_until_stable(rule);
        }
    }

    fn resolve_all(&mut self) {
        self.apply_until_stable(Self::narrow_cell);
    }

    fn resolve_all_without_early_loops(&mut self) {
        self.apply_until_stable(Self::narrow_cell_without_early_loop);
    }

    // the trace that connects in exactly the cell's candidates
    fn tile(&self, position: Position) -> Option<Tile> {
        let candidates = self.candidates(position);
        Tile::traces().find(|trace| {
            Direction::iter()
                .all(|direction| trace.connects(direction) == candidates.contains(direction))
        })
    }

    fn print_time(&self) -> usize {
        (0..self.height)
            .cartesian_product(0..self.width)
            .filter_map(|position| {
                let tile = self.tile(position)?;
                let (row, column) = position;
                let position_factor = 1 + row + column * 1000;
                Some(position_factor * tile.print_cost())
            })
            .sum()
    }
}

impl Solution for Day9 {
    type Part1Output = usize;
    fn part1(&self, input: &str) -> Result<Self::Part1Output> {
        let mut board: Board = input.parse()?;
        board.resolve_all();
        Ok(board.print_time())
    }

    type Part2Output = usize;
    fn part2(&self, input: &str) -> Result<Self::Part2Output> {
        let mut board: Board = input.parse()?;
        board.resolve_all();
        board.resolve_all_without_early_loops();
        Ok(board.print_time())
    }
}
