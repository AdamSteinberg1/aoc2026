#[derive(Default)]
pub struct Day12;

use crate::solution::Solution;
use anyhow::{Context, Result};
use itertools::Itertools;
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::iter;
use std::str::FromStr;
use strum::{EnumIter, IntoEnumIterator};
use unordered_pair::UnorderedPair;

type Position = [usize; 2];

// The name of a room and the two sides that a path through it connects, in either order.
#[derive(PartialEq, Eq, Hash)]
struct RoomCrossing {
    room: char,
    sides: UnorderedPair<Direction>,
}

impl RoomCrossing {
    // The crossing of `room` between two sides.
    fn new(room: char, start: Direction, end: Direction) -> Self {
        Self {
            room,
            sides: (start, end).into(),
        }
    }
}

// The fewest steps for each crossing of each room.
// A crossing with no path has no entry.
type CrossingDistances = HashMap<RoomCrossing, usize>;

const EMPTY_CELL: char = '.';

// The opening on one side of the room at `position`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Doorway {
    position: Position,
    side: Direction,
}

// A doorway reached by a traversal and its distance from the start.
#[derive(PartialEq, Eq)]
struct DoorwayVisit {
    distance: usize,
    doorway: Doorway,
}

impl Ord for DoorwayVisit {
    // The shortest distance is the greatest, so `BinaryHeap` pops it first.
    // Ties are ordered by doorway.
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .distance
            .cmp(&self.distance)
            .then_with(|| other.doorway.cmp(&self.doorway))
    }
}

impl PartialOrd for DoorwayVisit {
    // The same ordering as `cmp`.
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

// Removes and returns the nearest queued visit to a doorway that is not in `visited`.
// Visits to doorways in `visited` are discarded.
fn pop_nearest_unvisited(
    priority_queue: &mut BinaryHeap<DoorwayVisit>,
    visited: &HashSet<Doorway>,
) -> Option<DoorwayVisit> {
    while let Some(visit) = priority_queue.pop() {
        if !visited.contains(&visit.doorway) {
            return Some(visit);
        }
    }
    None
}

// A square grid of room names stored row by row.
// The cells of a mundane layout are rooms named '.' and '#'.
struct Grid {
    contents: Vec<char>,
    side_length: usize, //always square
}

impl Grid {
    // The room name at a position, or None if the position is outside the grid.
    fn get(&self, [row, col]: Position) -> Option<char> {
        if row >= self.side_length || col >= self.side_length {
            return None;
        }
        self.contents.get(row * self.side_length + col).copied()
    }

    // The position in the middle of the grid's edge on one side.
    fn side_center(&self, side: Direction) -> Position {
        let last_index = self.side_length - 1;
        let halfway = self.side_length / 2;
        match side {
            Direction::Up => [0, halfway],
            Direction::Down => [last_index, halfway],
            Direction::Right => [halfway, last_index],
            Direction::Left => [halfway, 0],
        }
    }

    // The doorways one move from `doorway`, each with the cost of the move.
    // A move either crosses the room to another side or steps into the adjacent room.
    fn neighbors(
        &self,
        Doorway { position, side }: Doorway,
        inner_distances: &CrossingDistances,
    ) -> impl Iterator<Item = (Doorway, usize)> {
        let other_sides = self.get(position).into_iter().flat_map(move |room| {
            Direction::iter().filter_map(move |other_side| {
                let crossing = RoomCrossing::new(room, side, other_side);
                let &distance = inner_distances.get(&crossing)?;
                let doorway = Doorway {
                    position,
                    side: other_side,
                };
                Some((doorway, distance))
            })
        });
        let adjacent_room = side
            .adjacent_position(position)
            .filter(|&next_pos| self.get(next_pos).is_some())
            .map(|next_pos| {
                let doorway = Doorway {
                    position: next_pos,
                    side: side.opposite(),
                };
                (doorway, 1)
            });
        other_sides.chain(adjacent_room)
    }

    // Traversal in order of distance that visits every doorway reachable from `start`
    fn dijkstra(
        &self,
        start: Doorway,
        inner_distances: &CrossingDistances,
    ) -> impl Iterator<Item = DoorwayVisit> {
        let mut priority_queue = BinaryHeap::from([DoorwayVisit {
            distance: 0,
            doorway: start,
        }]);
        let mut visited = HashSet::new();

        iter::from_fn(move || {
            let visit = pop_nearest_unvisited(&mut priority_queue, &visited)?;
            visited.insert(visit.doorway);
            for (doorway, cost) in self.neighbors(visit.doorway, inner_distances) {
                if !visited.contains(&doorway) {
                    let distance = visit.distance + cost;
                    priority_queue.push(DoorwayVisit { distance, doorway });
                }
            }
            Some(visit)
        })
    }

    // The doorway in the middle of the grid's outer edge on one side.
    fn center_doorway(&self, side: Direction) -> Doorway {
        Doorway {
            position: self.side_center(side),
            side,
        }
    }

    // The sides whose middle is reachable from the middle of `start`, nearest first, each with its distance.
    fn distances_from_side(
        &self,
        start: Direction,
        inner_distances: &CrossingDistances,
    ) -> impl Iterator<Item = (Direction, usize)> {
        self.dijkstra(self.center_doorway(start), inner_distances)
            .filter(|visit| visit.doorway == self.center_doorway(visit.doorway.side))
            .map(|visit| (visit.doorway.side, visit.distance))
    }

    // The distances between the sides of a room called `room` with this layout.
    // `inner_distances` holds the distances of the rooms that fill the grid.
    fn distances(&self, room: char, inner_distances: &CrossingDistances) -> CrossingDistances {
        Direction::iter()
            .flat_map(|start| {
                self.distances_from_side(start, inner_distances)
                    .filter(move |&(end, _)| end != start)
                    .map(move |(end, distance)| (RoomCrossing::new(room, start, end), distance))
            })
            .collect()
    }
}

impl From<&str> for Grid {
    // Reads one row per line and one room name per character.
    fn from(s: &str) -> Self {
        Self {
            contents: s.lines().flat_map(str::chars).collect(),
            side_length: s.lines().count(),
        }
    }
}

// A type of room, with its layout in each deployment mode.
struct Room {
    name: char,
    recursive: Grid,
    mundane: Grid,
}

impl FromStr for Room {
    type Err = anyhow::Error;
    // Parses a header such as `Room "T":`, the recursive grid and the mundane grid, separated by blank lines.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let [name, recursive, mundane] =
            s.split("\n\n").collect_array().context("invalid input")?;
        let name = name.chars().nth(6).context("invalid input")?;
        Ok(Self {
            name,
            recursive: recursive.into(),
            mundane: mundane.into(),
        })
    }
}

// A direction of movement, or the side of a room or grid that faces that way.
#[derive(EnumIter, Clone, Copy, Hash, PartialOrd, Ord, PartialEq, Eq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    // The change in row and column from one step in this direction.
    fn offset(self) -> [isize; 2] {
        match self {
            Direction::Up => [-1, 0],
            Direction::Down => [1, 0],
            Direction::Left => [0, -1],
            Direction::Right => [0, 1],
        }
    }

    // The direction that points the other way.
    fn opposite(self) -> Self {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }

    // The position one step from `pos` in this direction.
    // None if the step would go above the top row or left of the first column.
    fn adjacent_position(&self, pos: Position) -> Option<Position> {
        let offset = self.offset();
        pos.into_iter()
            .zip(offset)
            .filter_map(|(index, offset)| index.checked_add_signed(offset))
            .collect_array()
    }
}

// Parses room descriptions separated by two blank lines.
fn parse_rooms(input: &str) -> Result<Vec<Room>> {
    input.split("\n\n\n").map(Room::from_str).collect()
}

// The distances across an empty cell, which takes no steps to cross.
fn empty_cell_distances() -> CrossingDistances {
    Direction::iter()
        .array_combinations()
        .map(|[first, second]| (RoomCrossing::new(EMPTY_CELL, first, second), 0))
        .collect()
}

// The distances across every room deployed in mundane mode.
fn mundane_distances(rooms: &[Room]) -> CrossingDistances {
    let cell_distances = empty_cell_distances();
    rooms
        .iter()
        .flat_map(|room| room.mundane.distances(room.name, &cell_distances))
        .collect()
}

// The distances across every room deployed in recursive mode.
// `inner_distances` holds the distances of the rooms that fill each grid.
fn recursive_distances(rooms: &[Room], inner_distances: &CrossingDistances) -> CrossingDistances {
    rooms
        .iter()
        .flat_map(|room| room.recursive.distances(room.name, inner_distances))
        .collect()
}

// The fewest steps from the left side to the right side of room T, which spans the entire workshop.
fn distance_across_workshop(distances: &CrossingDistances) -> Result<usize> {
    let left_to_right = RoomCrossing::new('T', Direction::Left, Direction::Right);
    distances
        .get(&left_to_right)
        .copied()
        .context("no path from left to right of room T")
}

impl Solution for Day12 {
    type Part1Output = usize;
    // The fewest steps across the workshop after eight recursive expansions.
    fn part1(&self, input: &str) -> Result<Self::Part1Output> {
        let rooms = parse_rooms(input)?;
        // The first pass gives the distances with no expansions.
        let expanded_distances = (0..=8).fold(mundane_distances(&rooms), |distances, _| {
            recursive_distances(&rooms, &distances)
        });
        distance_across_workshop(&expanded_distances)
    }

    type Part2Output = usize;
    fn part2(&self, _input: &str) -> Result<Self::Part2Output> {
        // there is no part 2
        Ok(0)
    }
}
