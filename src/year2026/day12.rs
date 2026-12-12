use std::cmp::{max, min};
use std::collections::HashMap;
use std::io;

use crate::cellmap::{Cell, CellMap, Direction, Position};
use crate::errors::invalid_input;
use crate::iter::only_element;
use crate::parse::{lines, paragraphs};
use crate::part::Part;

// This solution relies on the precarious assumption that the minimum path
// through a room always starts and ends at a midpoint of one of the sides.

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
struct RecursiveCell(char);

impl Cell for RecursiveCell {
    fn to_char(self) -> char {
        self.0
    }

    fn from_char(ch: char) -> Option<Self> {
        Some(Self(ch))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
enum MundaneCell {
    Wall,
    Empty,
}

impl Cell for MundaneCell {
    fn to_char(self) -> char {
        match self {
            Self::Wall => '#',
            Self::Empty => '.',
        }
    }

    fn from_char(ch: char) -> Option<Self> {
        match ch {
            '#' => Some(Self::Wall),
            '.' => Some(Self::Empty),
            _ => None,
        }
    }
}

struct EdgeToEdgeCosts {
    costs: [Option<i64>; Direction::ALL.len() * (Direction::ALL.len() - 1)],
}

impl EdgeToEdgeCosts {
    fn new() -> Self {
        Self {
            costs: Default::default(),
        }
    }

    fn internal_index(from: Direction, to: Direction) -> usize {
        assert!(from != to);
        (min(from, to) as isize * Direction::ALL.len() as isize
            + max(from, to) as isize) as usize
    }

    fn set(&mut self, from: Direction, to: Direction, cost: Option<i64>) {
        let slot = &mut self.costs[Self::internal_index(from, to)];
        *slot = cost;
    }

    fn get(&self, from: Direction, to: Direction) -> Option<i64> {
        self.costs[Self::internal_index(from, to)]
    }
}

struct RecursiveMapWithCosts<'a> {
    cells: &'a CellMap<RecursiveCell>,
    costs: &'a HashMap<char, EdgeToEdgeCosts>,
}

#[derive(Debug)]
struct TraversalCosts {
    costs: Vec<i64>,
    width: isize,
    height: isize,
}

impl TraversalCosts {
    const INTERNAL_SENTINEL: i64 = i64::MAX;

    fn empty(width: isize, height: isize) -> Self {
        Self {
            costs: vec![
                Self::INTERNAL_SENTINEL;
                (width * height * width * height) as usize
            ],
            width,
            height,
        }
    }

    fn connect(&mut self, from: Position, to: Position, cost: i64) {
        let index = self.internal_index(from, to);
        self.costs[index] = cost;
    }

    fn cost(&self, from: Position, to: Position) -> Option<i64> {
        let raw_cost = self.costs[self.internal_index(from, to)];
        if raw_cost == Self::INTERNAL_SENTINEL {
            None
        } else {
            Some(raw_cost)
        }
    }

    fn internal_index(&self, from: Position, to: Position) -> usize {
        let from_scalar = from.row * self.width + from.col;
        let to_scalar = to.row * self.width + to.col;
        (min(from_scalar, to_scalar) * self.width * self.height
            + max(from_scalar, to_scalar)) as usize
    }

    fn calculate_edge_to_edge(&self) -> EdgeToEdgeCosts {
        let positions_by_edge: [Vec<Position>; Direction::ALL.len()] = [
            // Top edge
            (1..self.width)
                .step_by(2)
                .map(|col| Position { row: 0, col })
                .collect(),
            // Bottom edge
            (1..self.width)
                .step_by(2)
                .map(|col| Position {
                    row: self.height - 1,
                    col,
                })
                .collect(),
            // Left edge
            (0..self.height - 1)
                .map(|row| Position { row, col: 0 })
                .collect(),
            // Right edge
            (0..self.height - 1)
                .map(|row| Position {
                    row,
                    col: self.width - 1,
                })
                .collect(),
        ];

        let mut costs = EdgeToEdgeCosts::new();
        for i in 0..Direction::ALL.len() {
            for j in i + 1..Direction::ALL.len() {
                let dir_1 = Direction::ALL[i];
                let dir_2 = Direction::ALL[j];
                let positions_1 = &positions_by_edge[i];
                let positions_2 = &positions_by_edge[j];
                let min_cost = positions_1
                    .into_iter()
                    .flat_map(|&pos_1| {
                        positions_2
                            .into_iter()
                            .filter_map(move |&pos_2| self.cost(pos_1, pos_2))
                    })
                    .min();
                costs.set(dir_1, dir_2, min_cost);
            }
        }

        costs
    }
}

trait EdgeCosts {
    fn width(&self) -> isize;
    fn height(&self) -> isize;

    fn cost(
        &self,
        position: Position,
        from_edge: Direction,
        to_edge: Direction,
    ) -> Option<i64>;
}

impl EdgeCosts for CellMap<MundaneCell> {
    fn width(&self) -> isize {
        self.width()
    }

    fn height(&self) -> isize {
        self.height()
    }

    fn cost(
        &self,
        position: Position,
        _from_edge: Direction,
        _to_edge: Direction,
    ) -> Option<i64> {
        if self.at(position) == Some(MundaneCell::Empty) {
            Some(1)
        } else {
            None
        }
    }
}

impl<'a> EdgeCosts for RecursiveMapWithCosts<'a> {
    fn width(&self) -> isize {
        self.cells.width()
    }

    fn height(&self) -> isize {
        self.cells.height()
    }

    fn cost(
        &self,
        position: Position,
        from_edge: Direction,
        to_edge: Direction,
    ) -> Option<i64> {
        let RecursiveCell(label) = self.cells.at(position)?;
        let e2e_costs = self.costs.get(&label)?;
        e2e_costs.get(from_edge, to_edge)
    }
}

trait TraversableMap {
    fn width(&self) -> isize;
    fn height(&self) -> isize;

    fn all_positions(&self) -> impl Iterator<Item = Position> + 'static {
        let width = self.width();
        let height = self.height();

        (0..height).flat_map(move |row| {
            (0..width).map(move |col| Position { row, col })
        })
    }

    // Can assume position_1 and position_2 are adjacent
    fn cost(&self, position_1: Position, position_2: Position) -> Option<i64>;
}

impl<T: EdgeCosts> TraversableMap for T {
    // Each position in the TraversableMap represents the edge to the left (if
    // even) or top (if odd) of the cell at (row, floor(col / 2))
    fn width(&self) -> isize {
        self.width() * 2 + 1
    }

    fn height(&self) -> isize {
        self.height() + 1
    }

    fn cost(&self, position_1: Position, position_2: Position) -> Option<i64> {
        let right_or_below_pos_1 = Position {
            row: position_1.row,
            col: position_1.col / 2,
        };
        let pos_1_is_top_edge = position_1.col % 2 == 1;
        let right_or_below_pos_2 = Position {
            row: position_2.row,
            col: position_2.col / 2,
        };
        let pos_2_is_top_edge = position_2.col % 2 == 1;

        let row_diff = position_1.row - position_2.row;
        let col_diff = position_1.col - position_2.col;

        match (pos_1_is_top_edge, pos_2_is_top_edge) {
            (true, true) => {
                // Top-to-bottom or bottom-to-top traversal
                if row_diff.abs() != 1 || col_diff != 0 {
                    None
                } else {
                    let is_top_to_bottom = row_diff < 0;
                    let original_position = if is_top_to_bottom {
                        right_or_below_pos_1
                    } else {
                        right_or_below_pos_2
                    };
                    self.cost(
                        original_position,
                        if is_top_to_bottom {
                            Direction::Up
                        } else {
                            Direction::Down
                        },
                        if is_top_to_bottom {
                            Direction::Down
                        } else {
                            Direction::Up
                        },
                    )
                }
            }
            (true, false) => {
                // (Top/bottom)-to-(left/right) traversal
                if row_diff == 0 && col_diff == 1 {
                    // Top-to-left
                    self.cost(
                        right_or_below_pos_1,
                        Direction::Up,
                        Direction::Left,
                    )
                } else if row_diff == 0 && col_diff == -1 {
                    // Top-to-right
                    self.cost(
                        right_or_below_pos_1,
                        Direction::Up,
                        Direction::Right,
                    )
                } else if row_diff == 1 && col_diff == 1 {
                    // Bottom-to-left
                    self.cost(
                        right_or_below_pos_2,
                        Direction::Down,
                        Direction::Left,
                    )
                } else if row_diff == 1 && col_diff == -1 {
                    // Bottom-to-right
                    let original_position = Position {
                        row: position_2.row,
                        col: position_1.col / 2,
                    };
                    self.cost(
                        original_position,
                        Direction::Down,
                        Direction::Right,
                    )
                } else {
                    None
                }
            }
            (false, true) => {
                // (Left/right)-to-(top/bottom) traversal
                if row_diff == 0 && col_diff == -1 {
                    // Left-to-top
                    self.cost(
                        right_or_below_pos_2,
                        Direction::Left,
                        Direction::Up,
                    )
                } else if row_diff == 0 && col_diff == 1 {
                    // Right-to-top
                    self.cost(
                        right_or_below_pos_2,
                        Direction::Right,
                        Direction::Up,
                    )
                } else if row_diff == -1 && col_diff == -1 {
                    // Left-to-bottom
                    self.cost(
                        right_or_below_pos_1,
                        Direction::Left,
                        Direction::Down,
                    )
                } else if row_diff == -1 && col_diff == 1 {
                    // Right-to-bottom
                    let original_position = Position {
                        row: position_1.row,
                        col: position_2.col / 2,
                    };
                    self.cost(
                        original_position,
                        Direction::Right,
                        Direction::Down,
                    )
                } else {
                    None
                }
            }
            (false, false) => {
                // Left-to-right or right-to-left traversal
                if col_diff.abs() != 2 || row_diff != 0 {
                    None
                } else {
                    let is_left_to_right = col_diff < 0;
                    let original_position = if is_left_to_right {
                        right_or_below_pos_1
                    } else {
                        right_or_below_pos_2
                    };
                    self.cost(
                        original_position,
                        if is_left_to_right {
                            Direction::Left
                        } else {
                            Direction::Right
                        },
                        if is_left_to_right {
                            Direction::Right
                        } else {
                            Direction::Left
                        },
                    )
                }
            }
        }
    }
}

fn calculate_costs(map: &impl TraversableMap) -> TraversalCosts {
    let width = map.width();
    let height = map.height();

    // Floyd-Warshall algorithm
    let mut shortest_distances = TraversalCosts::empty(width, height);
    let all_positions = map.all_positions().collect::<Vec<_>>();
    for i in 0..all_positions.len() {
        for j in i + 1..all_positions.len() {
            if let Some(cost) = map.cost(all_positions[i], all_positions[j]) {
                shortest_distances.connect(
                    all_positions[i],
                    all_positions[j],
                    cost,
                );
            }
        }
    }

    for k in 0..all_positions.len() {
        for i in 0..all_positions.len() {
            for j in i + 1..all_positions.len() {
                let Some(ik_cost) =
                    shortest_distances.cost(all_positions[i], all_positions[k])
                else {
                    continue;
                };
                let Some(kj_cost) =
                    shortest_distances.cost(all_positions[k], all_positions[j])
                else {
                    continue;
                };
                if let Some(ij_cost) =
                    shortest_distances.cost(all_positions[i], all_positions[j])
                {
                    if ij_cost <= ik_cost + kj_cost {
                        continue;
                    }
                }
                shortest_distances.connect(
                    all_positions[i],
                    all_positions[j],
                    ik_cost + kj_cost,
                );
            }
        }
    }

    shortest_distances
}

struct Room {
    recursive_map: CellMap<RecursiveCell>,
    mundane_map: CellMap<MundaneCell>,
}

pub fn run<R: io::Read>(
    part: Part,
    reader: io::BufReader<R>,
) -> io::Result<()> {
    if part == Part::Part2 {
        println!("Merry Christmas 2026!");
        return Ok(());
    }

    let mut room_paragraph_groups = paragraphs(lines(reader)?)
        .filter(|paragraph| !paragraph.is_empty())
        .array_chunks::<3>();

    let mut rooms = HashMap::<char, Room>::new();
    while let Some(room_paragraphs) = room_paragraph_groups.next() {
        let label_lines = &room_paragraphs[0];
        if label_lines.len() != 1 {
            return Err(invalid_input("Unexpected multi-line room label"));
        }
        let Some(label) = label_lines[0]
            .strip_prefix("Room \"")
            .and_then(|line| line.strip_suffix("\":"))
        else {
            return Err(invalid_input("Invalid label format"));
        };
        let recursive_map =
            CellMap::<RecursiveCell>::from_iter(room_paragraphs[1].iter())?;
        let mundane_map =
            CellMap::<MundaneCell>::from_iter(room_paragraphs[2].iter())?;
        let room = Room {
            recursive_map,
            mundane_map,
        };

        let Some(label) = only_element(label.chars()) else {
            return Err(invalid_input("Label must be one character"));
        };

        if !rooms.insert(label.to_owned(), room).is_none() {
            return Err(invalid_input(format!("Duplicate label \"{label}\"")));
        }
    }

    if !room_paragraph_groups.into_remainder().as_slice().is_empty() {
        return Err(invalid_input("Unexpected trailing lines"));
    }

    const INITIAL_MAP: char = 'T';
    if !rooms.contains_key(&INITIAL_MAP) {
        return Err(invalid_input("Room \"T\" is required"));
    }

    let mut costs_by_room = rooms
        .iter()
        .map(|(&label, room)| {
            let costs = calculate_costs(&room.mundane_map);
            let e2e_costs = costs.calculate_edge_to_edge();
            (label, e2e_costs)
        })
        .collect::<HashMap<_, _>>();

    const NUM_RECURSIVE_LOOPS: usize = 9;
    for _ in 0..NUM_RECURSIVE_LOOPS {
        let new_costs = rooms
            .iter()
            .map(|(&label, room)| {
                let res = (
                    label,
                    calculate_costs(&RecursiveMapWithCosts {
                        cells: &room.recursive_map,
                        costs: &costs_by_room,
                    })
                    .calculate_edge_to_edge(),
                );
                res
            })
            .collect::<HashMap<_, _>>();
        costs_by_room = new_costs;
    }

    let result = costs_by_room
        .get(&INITIAL_MAP)
        .unwrap()
        .get(Direction::Left, Direction::Right)
        .ok_or_else(|| invalid_input("No path found from left to right"))?
        - 1;

    println!("{result}");

    Ok(())
}
