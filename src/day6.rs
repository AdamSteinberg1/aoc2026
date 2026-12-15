#[derive(Default)]
pub struct Day6;

use crate::solution::Solution;
use anyhow::{Context, Result, ensure};
use num_complex::Complex;
use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet, VecDeque};
use std::str::FromStr;

type Id = usize;
// A position in the puzzle's coordinates (x,y)
type WorldCoords = Complex<i64>;

// A node's step counts (a, b) to corner A and corner B
type DistanceCoords = Complex<i64>;

const ANCHORS: [(Id, WorldCoords); 3] = [
    (1, WorldCoords::new(47, 30)),
    (2, WorldCoords::new(29, 59)),
    (3, WorldCoords::new(56, 35)),
];
const TARGET_ID: Id = 2026;

struct Graph {
    nodes: HashMap<Id, Vec<Id>>,
}

impl FromStr for Graph {
    type Err = anyhow::Error;

    fn from_str(input: &str) -> Result<Self> {
        let mut neighbors: HashMap<Id, Vec<Id>> = HashMap::new();
        for line in input.lines() {
            let (id, line_neighbors) = line.split_once("-").context("missing delimiter '-'")?;
            let id = id.parse::<Id>()?;
            for neighbor in line_neighbors.split(',') {
                let neighbor = neighbor.parse::<Id>()?;
                neighbors.entry(id).or_default().push(neighbor);
                neighbors.entry(neighbor).or_default().push(id);
            }
        }
        Ok(Self { nodes: neighbors })
    }
}

impl Graph {
    fn neighbors(&self, id: Id) -> &[Id] {
        &self.nodes[&id]
    }

    fn corners(&self) -> impl Iterator<Item = Id> {
        self.nodes
            .iter()
            .filter(|(_, neighbors)| neighbors.len() == 2) //only a corner only has two neighbors
            .map(|(&id, _)| id)
    }

    // The breadth-first-search distance from `start` to every node it reaches.
    fn distances_from(&self, start: Id) -> HashMap<Id, i64> {
        let mut distances = HashMap::from([(start, 0)]);
        let mut queue = VecDeque::from([start]);
        while let Some(id) = queue.pop_front() {
            let next_distance = distances[&id] + 1;
            for &neighbor in self.neighbors(id) {
                if let Entry::Vacant(entry) = distances.entry(neighbor) {
                    entry.insert(next_distance);
                    queue.push_back(neighbor);
                }
            }
        }
        distances
    }

    // Each node's distance coordinates `a + b·i`: its distance `a` to corner A
    // and its distance `b` to corner B.
    fn corner_distance_coordinates(&self) -> Result<HashMap<Id, DistanceCoords>> {
        // corner A is chosen arbitrarily
        let corner_a = self.corners().min().context("graph has no corners")?;
        let distances_from_a = self.distances_from(corner_a);
        // Corner B is adjacent to A, (the smallest distance away)
        let corner_b = self
            .corners()
            .filter(|&corner| corner != corner_a)
            .min_by_key(|corner| distances_from_a[corner])
            .context("graph has only one corner")?;
        let distances_from_b = self.distances_from(corner_b);
        Ok(self
            .nodes
            .keys()
            .map(|&id| {
                (
                    id,
                    DistanceCoords::new(distances_from_a[&id], distances_from_b[&id]),
                )
            })
            .collect())
    }

    fn find_center(&self) -> Id {
        // do a breadth first search starting from the four corners
        // the node we visit last will be the center
        let mut queue = self.corners().collect::<VecDeque<_>>();
        let mut visited = queue.iter().copied().collect::<HashSet<_>>();
        let mut latest = 0;
        while let Some(id) = queue.pop_front() {
            latest = id;
            for &neighbor in self.neighbors(id) {
                if visited.insert(neighbor) {
                    queue.push_back(neighbor);
                }
            }
        }
        latest
    }

    fn locate(&self, anchors: &[(Id, WorldCoords); 3], target: Id) -> Result<WorldCoords> {
        let distance_coordinates = self.corner_distance_coordinates()?;
        let distance_coordinates_of = |id: Id| {
            distance_coordinates
                .get(&id)
                .copied()
                .with_context(|| format!("{id} is not in the graph"))
        };
        let [first, second, third] = anchors.map(|(id, world)| {
            distance_coordinates_of(id).map(|distance_coordinates| AnchorPositions {
                distance_coordinates,
                world,
            })
        });
        world_position_from_anchors([first?, second?, third?], distance_coordinates_of(target)?)
    }
}

fn cross(u: Complex<i64>, v: Complex<i64>) -> i64 {
    u.re * v.im - u.im * v.re
}

// One anchor's position in both coordinate systems.
#[derive(Clone, Copy)]
struct AnchorPositions {
    distance_coordinates: DistanceCoords,
    world: WorldCoords,
}

// Weights on three reference points. The point is the weighted average of the reference points.
struct BarycentricCoords([i64; 3]);

// The weights whose weighted average of the reference points is `point`.
fn to_barycentric(
    reference_points: [Complex<i64>; 3],
    point: Complex<i64>,
) -> Result<BarycentricCoords> {
    let [first, second, third] = reference_points;
    let area = cross(second - first, third - first);
    ensure!(area != 0, "the reference points lie on one line");
    let second_weight = cross(point - first, third - first);
    let third_weight = cross(second - first, point - first);
    Ok(BarycentricCoords([
        area - second_weight - third_weight,
        second_weight,
        third_weight,
    ]))
}

// The weighted average of the reference points.
fn from_barycentric(
    reference_points: [Complex<i64>; 3],
    BarycentricCoords(weights): &BarycentricCoords,
) -> Result<Complex<i64>> {
    let total_weight = weights.iter().sum::<i64>();
    let weighted_sum = reference_points
        .iter()
        .zip(weights)
        .map(|(reference_point, weight)| reference_point * weight)
        .sum::<Complex<i64>>();
    ensure!(
        weighted_sum % total_weight == Complex::ZERO,
        "{weighted_sum} is not a multiple of {total_weight}, so the point has no whole-number coordinates"
    );
    Ok(weighted_sum / total_weight)
}

// Maps the target's distance coordinates to its world position
// Uses the anchors' positions in two coordinate systems
fn world_position_from_anchors(
    anchor_positions: [AnchorPositions; 3],
    target_distance_coordinates: DistanceCoords,
) -> Result<WorldCoords> {
    let target_coords = to_barycentric(
        anchor_positions.map(|anchor| anchor.distance_coordinates),
        target_distance_coordinates,
    )?;
    from_barycentric(anchor_positions.map(|anchor| anchor.world), &target_coords)
}

impl Solution for Day6 {
    type Part1Output = Id;
    fn part1(&self, input: &str) -> Result<Self::Part1Output> {
        let graph = input.parse::<Graph>()?;
        let center = graph.find_center();
        Ok(center)
    }

    type Part2Output = String;
    fn part2(&self, input: &str) -> Result<Self::Part2Output> {
        let graph = input.parse::<Graph>()?;
        let position = graph.locate(&ANCHORS, TARGET_ID)?;
        Ok(format!("({}, {})", position.re, position.im))
    }
}
