use std::collections::{HashSet, VecDeque};
use std::io;

use crate::cellmap::{Cell, CellMap, Direction, Position};
use crate::errors::invalid_input;
use crate::part::Part;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
enum Trace {
    Vertical,
    Horizontal,
    TopLeftCorner,
    TopRightCorner,
    BottomLeftCorner,
    BottomRightCorner,
}

impl Trace {
    const ALL: [Self; 6] = [
        Self::Vertical,
        Self::Horizontal,
        Self::TopLeftCorner,
        Self::TopRightCorner,
        Self::BottomLeftCorner,
        Self::BottomRightCorner,
    ];

    fn connection_directions(self) -> [Direction; 2] {
        match self {
            Self::Vertical => [Direction::Up, Direction::Down],
            Self::Horizontal => [Direction::Left, Direction::Right],
            Self::TopLeftCorner => [Direction::Up, Direction::Left],
            Self::TopRightCorner => [Direction::Up, Direction::Right],
            Self::BottomLeftCorner => [Direction::Down, Direction::Left],
            Self::BottomRightCorner => [Direction::Down, Direction::Right],
        }
    }

    fn base_print_time(self) -> i64 {
        match self {
            Self::Vertical => 2,
            Self::Horizontal => 3,
            Self::TopLeftCorner => 13,
            Self::TopRightCorner => 11,
            Self::BottomLeftCorner => 7,
            Self::BottomRightCorner => 5,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
enum GridCell {
    Obstruction,
    DamagedTrace,
    KnownTrace(Trace),
}

impl Cell for GridCell {
    fn to_char(self) -> char {
        match self {
            Self::Obstruction => '#',
            Self::DamagedTrace => '.',
            Self::KnownTrace(Trace::Vertical) => '|',
            Self::KnownTrace(Trace::Horizontal) => '-',
            Self::KnownTrace(Trace::TopLeftCorner) => 'J',
            Self::KnownTrace(Trace::TopRightCorner) => 'L',
            Self::KnownTrace(Trace::BottomLeftCorner) => '7',
            Self::KnownTrace(Trace::BottomRightCorner) => 'F',
        }
    }

    fn from_char(ch: char) -> Option<Self> {
        match ch {
            '#' => Some(Self::Obstruction),
            '.' => Some(Self::DamagedTrace),
            '|' => Some(Self::KnownTrace(Trace::Vertical)),
            '-' => Some(Self::KnownTrace(Trace::Horizontal)),
            'J' => Some(Self::KnownTrace(Trace::TopLeftCorner)),
            'L' => Some(Self::KnownTrace(Trace::TopRightCorner)),
            '7' => Some(Self::KnownTrace(Trace::BottomLeftCorner)),
            'F' => Some(Self::KnownTrace(Trace::BottomRightCorner)),
            _ => None,
        }
    }
}

#[derive(Debug)]
struct Circuit {
    other_end_unset: Option<Position>,
    length: usize,
}

impl CellMap<GridCell> {
    fn circuit_from_open_end(&self, open_end: Position) -> Option<Circuit> {
        let Some(GridCell::KnownTrace(start_trace)) = self.at(open_end) else {
            return None;
        };
        let open_end_neighbors = start_trace
            .connection_directions()
            .into_iter()
            .map(|dir| open_end.move_one(dir))
            .map(|pos| (pos, self.at(pos)))
            .collect::<Vec<_>>();
        assert!(open_end_neighbors.len() == 2);
        let mut prev_checked = Option::<Position>::None;
        for (neighbor, contents) in open_end_neighbors {
            match contents {
                Some(GridCell::DamagedTrace) => {
                    if prev_checked != None {
                        return None;
                    }
                    prev_checked = Some(neighbor);
                }
                Some(GridCell::KnownTrace(_)) => {}
                _ => return None,
            }
        }

        let Some(mut prev_checked) = prev_checked else {
            return None;
        };

        let mut length = 0usize;
        let mut to_check = open_end;
        let other_end_unset = loop {
            let Some(GridCell::KnownTrace(trace)) = self.at(to_check) else {
                break Some(to_check);
            };

            let neighbor_connections = trace
                .connection_directions()
                .into_iter()
                .map(|dir| to_check.move_one(dir))
                .filter(|pos| *pos != prev_checked)
                .collect::<Vec<_>>();

            if neighbor_connections.len() != 1 {
                return None;
            }

            length += 1;
            prev_checked = to_check;
            to_check = neighbor_connections[0];

            if to_check == open_end {
                break None;
            }
        };

        Some(Circuit {
            other_end_unset,
            length,
        })
    }

    fn possible_traces(
        &self,
        position: Position,
        require_one_circuit_length: Option<usize>,
    ) -> Vec<Trace> {
        #[derive(Clone, Copy, PartialEq, Eq)]
        enum ConnectionStatus {
            Required,
            Prohibited,
            Allowed,
        }

        // In up, down, left, right order (same order as four_neighbors)
        let mut connections = [ConnectionStatus::Allowed; 4];

        let neighbors = position.four_neighbors();
        for (i, &neighbor) in neighbors.iter().enumerate() {
            let direction = Direction::ALL[i];

            if connections[i] != ConnectionStatus::Allowed {
                continue;
            }

            let status = match self.at(neighbor) {
                None | Some(GridCell::Obstruction) => {
                    ConnectionStatus::Prohibited
                }
                Some(GridCell::DamagedTrace) => ConnectionStatus::Allowed,
                Some(GridCell::KnownTrace(trace)) => {
                    let status = 'status: {
                        let dirs = trace.connection_directions();
                        for dir in dirs {
                            if dir.reverse() == direction {
                                break 'status ConnectionStatus::Required;
                            }
                        }
                        ConnectionStatus::Prohibited
                    };

                    if status == ConnectionStatus::Required
                        && let Some(exp_circuit_length) =
                            require_one_circuit_length
                    {
                        if let Some(circuit) =
                            self.circuit_from_open_end(neighbor)
                        {
                            if let Some(other_end) = circuit.other_end_unset {
                                if other_end == position
                                    && circuit.length + 1 != exp_circuit_length
                                {
                                    for connection in connections.iter_mut() {
                                        *connection =
                                            ConnectionStatus::Prohibited;
                                    }
                                } else if let Some(other_end_neighbor_index) =
                                    neighbors
                                        .iter()
                                        .position(|pos| *pos == other_end)
                                {
                                    if circuit.length + 2 != exp_circuit_length
                                    {
                                        connections[other_end_neighbor_index] =
                                            ConnectionStatus::Prohibited;
                                    }
                                }
                            }
                        }
                    }

                    status
                }
            };
            connections[i] = status;
        }

        Trace::ALL
            .iter()
            .filter(|trace| {
                let dirs = trace.connection_directions();
                if !dirs.into_iter().all(|dir| {
                    connections[dir as isize as usize]
                        != ConnectionStatus::Prohibited
                }) {
                    return false;
                }

                for (i, &status) in connections.iter().enumerate() {
                    let direction = Direction::ALL[i];
                    let ok = match status {
                        ConnectionStatus::Required => {
                            dirs.iter().any(|&dir| dir == direction)
                        }
                        ConnectionStatus::Prohibited => {
                            dirs.iter().all(|&dir| dir != direction)
                        }
                        ConnectionStatus::Allowed => true,
                    };
                    if !ok {
                        return false;
                    }
                }

                true
            })
            .map(|trace| *trace)
            .collect()
    }

    fn fill_known_damaged(
        &mut self,
        require_one_circuit_length: Option<usize>,
    ) {
        let mut to_check = VecDeque::from_iter(self.all_positions());
        while let Some(position) = to_check.pop_front() {
            if self.at(position) != Some(GridCell::DamagedTrace) {
                continue;
            }

            let possibilities =
                self.possible_traces(position, require_one_circuit_length);

            if possibilities.len() == 1 {
                *self.at_mut(position).unwrap() =
                    GridCell::KnownTrace(possibilities[0]);

                to_check.extend(position.four_neighbors());
            }
        }
    }

    fn fill_damaged_assuming_one_circuit(&mut self) -> bool {
        // Recommended (perf): Call fill_known_damaged() first
        let mut preknown_unused = HashSet::<Position>::from_iter(
            self.all_positions().filter(|&position| {
                matches!(self.at(position), Some(GridCell::KnownTrace(_)))
            }),
        );
        let mut damaged_undecided =
            HashSet::<Position>::from_iter(self.all_positions().filter(
                |&position| self.at(position) == Some(GridCell::DamagedTrace),
            ));

        let mut unrouted_neighbors = HashSet::<Position>::new();

        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        enum StackState {
            Preknown,
            Neighbor,
            RegularPath,
        }

        let mut current_stack =
            Vec::<(Position, Vec<Trace>, StackState)>::new();
        let starting_point = *preknown_unused.iter().next().unwrap();
        let mut next_to_check = starting_point;

        let required_circuit_length =
            preknown_unused.len() + damaged_undecided.len();

        loop {
            loop {
                let position = next_to_check;
                let current_stack_is_this_position =
                    current_stack.last().map(|vals| vals.0) == Some(position);
                if !current_stack_is_this_position
                    && self.at(position) != Some(GridCell::DamagedTrace)
                    && !preknown_unused.contains(&position)
                    && !unrouted_neighbors.contains(&position)
                {
                    break;
                }

                if !current_stack_is_this_position {
                    if let Some(GridCell::KnownTrace(trace)) = self.at(position)
                    {
                        let success = preknown_unused.remove(&position);
                        if !success {
                            let secondary_success =
                                unrouted_neighbors.remove(&position);
                            assert!(secondary_success);
                        }
                        current_stack.push((
                            position,
                            vec![trace],
                            if success {
                                StackState::Preknown
                            } else {
                                StackState::Neighbor
                            },
                        ));
                    } else {
                        current_stack.push((
                            position,
                            self.possible_traces(
                                position,
                                Some(required_circuit_length),
                            ),
                            StackState::RegularPath,
                        ));
                    }
                }
                let (_, possibilities, stack_state) =
                    current_stack.last_mut().unwrap();

                if let Some(possibility) = possibilities.pop() {
                    if *stack_state == StackState::RegularPath {
                        *self.at_mut(position).unwrap() =
                            GridCell::KnownTrace(possibility);
                        damaged_undecided.remove(&position);
                    }
                    let Some(next) = possibility
                        .connection_directions()
                        .into_iter()
                        .map(|dir| position.move_one(dir))
                        .filter(|pos| {
                            preknown_unused.contains(pos)
                                || damaged_undecided.contains(pos)
                                || unrouted_neighbors.contains(pos)
                        })
                        .next()
                    else {
                        break;
                    };
                    next_to_check = next;
                    let mut other_neighbors = position
                        .four_neighbors()
                        .into_iter()
                        .filter(|pos| {
                            damaged_undecided.contains(pos) && *pos != next
                        })
                        .collect::<Vec<_>>();
                    while let Some(neighbor) = other_neighbors.pop() {
                        let neighbor_possibilities = self.possible_traces(
                            neighbor,
                            Some(required_circuit_length),
                        );
                        match neighbor_possibilities.len() {
                            0 => {
                                next_to_check = current_stack.last().unwrap().0;
                                break;
                            }
                            1 => {
                                *self.at_mut(neighbor).unwrap() =
                                    GridCell::KnownTrace(
                                        neighbor_possibilities[0],
                                    );
                                damaged_undecided.remove(&neighbor);
                                unrouted_neighbors.insert(neighbor);
                                current_stack.push((
                                    neighbor,
                                    vec![],
                                    StackState::RegularPath,
                                ));
                                other_neighbors.extend(
                                    neighbor
                                        .four_neighbors()
                                        .into_iter()
                                        .filter(|pos| {
                                            damaged_undecided.contains(pos)
                                                && *pos != next
                                        }),
                                );
                            }
                            _ => {}
                        }
                    }
                } else {
                    // Rewind: Undo changes
                    match stack_state {
                        StackState::Preknown => {
                            preknown_unused.insert(position);
                        }
                        StackState::Neighbor => {
                            unrouted_neighbors.insert(position);
                        }
                        StackState::RegularPath => {
                            *self.at_mut(position).unwrap() =
                                GridCell::DamagedTrace;
                            damaged_undecided.insert(position);
                            unrouted_neighbors.remove(&position);
                        }
                    }
                    current_stack.pop();
                    if let Some((prev_position, _, _)) = current_stack.last() {
                        next_to_check = *prev_position;
                    } else {
                        break;
                    }
                }
            }

            if !damaged_undecided.is_empty()
                || !preknown_unused.is_empty()
                || !unrouted_neighbors.is_empty()
            {
                if current_stack.is_empty() {
                    return false;
                }
                next_to_check = current_stack.last().unwrap().0;
            } else {
                return true;
            }
        }
    }

    fn print_time_at(&self, position: Position) -> i64 {
        let Some(GridCell::KnownTrace(trace)) = self.at(position) else {
            return 0;
        };
        let multiplier = 1 + position.row as i64 + 1000 * position.col as i64;
        trace.base_print_time() * multiplier
    }

    fn total_print_time(&self) -> i64 {
        self.all_positions()
            .map(|position| self.print_time_at(position))
            .sum()
    }
}

pub fn run<R: io::Read>(
    part: Part,
    reader: io::BufReader<R>,
) -> io::Result<()> {
    let mut map = CellMap::<GridCell>::new(reader)?;
    map.fill_known_damaged(match part {
        Part::Part1 => None,
        Part::Part2 => Some(
            map.all_positions()
                .filter(|pos| map.at(*pos) != Some(GridCell::Obstruction))
                .count(),
        ),
    });

    if part == Part::Part2 {
        if !map.fill_damaged_assuming_one_circuit() {
            return Err(invalid_input("Could not find a single-loop circuit"));
        }
    }

    let result = map.total_print_time();

    println!("{result}");

    Ok(())
}
