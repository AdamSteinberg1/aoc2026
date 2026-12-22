#[derive(Default)]
pub struct Day10;

use crate::solution::Solution;
use anyhow::{Context, Result, bail};
use itertools::Itertools;
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::fmt::Debug;
use std::iter;
use std::rc::Rc;
use std::str::FromStr;
use strum::{EnumIter, IntoEnumIterator};

type Position = [usize; 2];

struct Visit {
    position: Position,
    distance: usize,
}

#[derive(Clone, Copy, PartialEq)]
enum Cell {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl Cell {
    // Whether a robot can move into this cell.
    fn is_traversable(self) -> bool {
        matches!(self, Self::Path | Self::Robot | Self::Shelter)
    }
}

impl TryFrom<char> for Cell {
    type Error = anyhow::Error;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        Ok(match value {
            '.' => Cell::Path,
            '#' => Cell::Crystal,
            '@' => Cell::Robot,
            'S' => Cell::Shelter,
            _ => bail!("invalid entry"),
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, EnumIter)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn offset(self) -> [isize; 2] {
        match self {
            Direction::Up => [-1, 0],
            Direction::Down => [1, 0],
            Direction::Left => [0, -1],
            Direction::Right => [0, 1],
        }
    }

    // The position one step from `pos` in this direction.
    // None if the step would go above the top row or left of the first column.
    fn step(&self, pos: Position) -> Option<Position> {
        let offset = self.offset();
        pos.into_iter()
            .zip(offset)
            .filter_map(|(index, offset)| index.checked_add_signed(offset))
            .collect_array()
    }
}

struct Grid {
    contents: Vec<Cell>,
    width: usize,
    height: usize,
}

impl FromStr for Grid {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let entries = s
            .lines()
            .flat_map(str::chars)
            .map(Cell::try_from)
            .collect::<Result<_>>()?;
        let width = s.lines().next().context("empty input")?.len();
        let height = s.lines().count();
        Ok(Grid {
            contents: entries,
            width,
            height,
        })
    }
}

impl Grid {
    fn get(&self, [row, col]: Position) -> Option<Cell> {
        if row >= self.height || col >= self.width {
            return None;
        }
        self.contents.get(row * self.width + col).copied()
    }

    // The traversable positions one step from a position.
    fn neighbors(&self, pos: Position) -> impl Iterator<Item = Position> {
        Direction::iter()
            .filter_map(move |dir| dir.step(pos))
            .filter(|&next_pos| self.get(next_pos).is_some_and(Cell::is_traversable))
    }

    // Breadth first traversal that visits every cell reachable from `starts`
    fn bfs(&self, starts: impl IntoIterator<Item = Position>) -> impl Iterator<Item = Visit> {
        let mut queue = starts
            .into_iter()
            .map(|position| Visit {
                position,
                distance: 0,
            })
            .collect::<VecDeque<_>>();
        let mut visited = queue
            .iter()
            .map(|visit| visit.position)
            .collect::<HashSet<_>>();

        iter::from_fn(move || {
            let visit = queue.pop_front()?;
            for neighbor in self.neighbors(visit.position) {
                if visited.insert(neighbor) {
                    queue.push_back(Visit {
                        position: neighbor,
                        distance: visit.distance + 1,
                    });
                }
            }
            Some(visit)
        })
    }

    // The positions holding `cell`
    fn cell_positions(&self, cell: Cell) -> impl Iterator<Item = Position> {
        (0..self.height)
            .cartesian_product(0..self.width)
            .map(Position::from)
            .filter(move |&pos| self.get(pos) == Some(cell))
    }

    // The distance from `start` to its nearest shelter
    fn nearest_shelter_distance(&self, start: Position) -> usize {
        self.bfs([start])
            .find(|visit| self.get(visit.position) == Some(Cell::Shelter))
            .map(|visit| visit.distance)
            .unwrap_or(usize::MAX)
    }

    fn count_instructions(&self) -> usize {
        self.cell_positions(Cell::Robot)
            .map(|start| self.nearest_shelter_distance(start))
            .sum()
    }

    // Whether every robot is on a unique shelter
    fn is_solved(&self, robot_positions: &[Position]) -> bool {
        let no_duplicates = robot_positions.iter().all_unique();
        let all_at_shelters = robot_positions
            .iter()
            .all(|&pos| self.get(pos) == Some(Cell::Shelter));
        no_duplicates && all_at_shelters
    }

    // Moves every robot one step in the direction of `instruction`.
    // A robot that would leave the grid or enter a crystal stays where it is.
    fn next_robot_positions(
        &self,
        positions: &[Position],
        instruction: Direction,
    ) -> Rc<[Position]> {
        positions
            .iter()
            .map(|&pos| {
                instruction
                    .step(pos)
                    .filter(|&next_pos| self.get(next_pos).is_some_and(Cell::is_traversable))
                    .unwrap_or(pos)
            })
            .collect()
    }

    // The distances from every reachable cell to its nearest shelter.
    fn distances_to_shelter(&self) -> HashMap<Position, usize> {
        self.bfs(self.cell_positions(Cell::Shelter))
            .map(|visit| (visit.position, visit.distance))
            .collect()
    }

    // The robot positions after each of the four instructions.
    fn successors(&self, state: &SearchState) -> impl Iterator<Item = Rc<[Position]>> {
        Direction::iter().map(move |dir| self.next_robot_positions(&state.positions, dir))
    }

    // A* search over robot positions, yielding each state in order of estimate.
    fn a_star(
        &self,
        start_positions: impl IntoIterator<Item = Position>,
        step_cost: impl Fn(&[Position], &[Position]) -> usize,
        heuristic: impl Fn(&[Position]) -> usize,
    ) -> impl Iterator<Item = SearchState> {
        let start_positions = start_positions.into_iter().collect::<Rc<[_]>>();
        let mut cost_from_start = HashMap::from([(start_positions.clone(), 0)]);
        let start_state = SearchState::new(start_positions, 0, &heuristic);
        let mut priority_queue = BinaryHeap::from([start_state]);

        iter::from_fn(move || {
            let state = pop_cheapest(&mut priority_queue, &cost_from_start)?;
            for next_positions in self.successors(&state) {
                let next_cost = state.cost + step_cost(&state.positions, &next_positions);
                let &best_cost = cost_from_start.get(&next_positions).unwrap_or(&usize::MAX);
                if next_cost < best_cost {
                    cost_from_start.insert(next_positions.clone(), next_cost);
                    priority_queue.push(SearchState::new(next_positions, next_cost, &heuristic));
                }
            }
            Some(state)
        })
    }

    fn count_broadcast_instructions(&self) -> usize {
        let distances = self.distances_to_shelter();
        let step_cost = |_: &[Position], _: &[Position]| 1;
        let heuristic = |positions: &[Position]| farthest_robot_distance(&distances, positions);
        self.a_star(self.cell_positions(Cell::Robot), step_cost, heuristic)
            .find(|state| self.is_solved(&state.positions))
            .map(|state| state.cost)
            .unwrap_or(usize::MAX)
    }
}

#[derive(PartialEq, Eq)]
struct SearchState {
    estimate: usize,
    cost: usize,
    positions: Rc<[Position]>,
}

impl SearchState {
    // A state whose estimate is `cost` plus the heuristic for `positions`.
    fn new(
        positions: Rc<[Position]>,
        cost: usize,
        heuristic: impl Fn(&[Position]) -> usize,
    ) -> Self {
        let estimate = cost + heuristic(&positions);
        SearchState {
            estimate,
            cost,
            positions,
        }
    }
}

impl Ord for SearchState {
    // The lowest estimate is the greatest, so `BinaryHeap` pops it first.
    // Ties go to the higher cost.
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .estimate
            .cmp(&self.estimate)
            .then_with(|| self.cost.cmp(&other.cost))
            .then_with(|| other.positions.cmp(&self.positions))
    }
}

impl PartialOrd for SearchState {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

// The largest distance from any robot to its nearest shelter.
fn farthest_robot_distance(distances: &HashMap<Position, usize>, positions: &[Position]) -> usize {
    positions
        .iter()
        .map(|pos| distances[pos])
        .max()
        .unwrap_or_default()
}

// Pops entries until one whose cost is still the cheapest known for its positions.
// Returns None once the queue is empty.
fn pop_cheapest(
    priority_queue: &mut BinaryHeap<SearchState>,
    cost_from_start: &HashMap<Rc<[Position]>, usize>,
) -> Option<SearchState> {
    loop {
        let candidate = priority_queue.pop()?;
        if cost_from_start[&candidate.positions] == candidate.cost {
            return Some(candidate);
        }
    }
}

fn solve(input: &str, count: impl Fn(&Grid) -> usize) -> Result<usize> {
    input
        .split("\n\n")
        .map(Grid::from_str)
        .map_ok(|grid| count(&grid))
        .product()
}

impl Solution for Day10 {
    type Part1Output = usize;
    fn part1(&self, input: &str) -> Result<Self::Part1Output> {
        solve(input, Grid::count_instructions)
    }

    type Part2Output = usize;
    fn part2(&self, input: &str) -> Result<Self::Part2Output> {
        solve(input, Grid::count_broadcast_instructions)
    }
}
