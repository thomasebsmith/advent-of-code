use std::cmp::min;
use std::collections::{HashMap, hash_map};
use std::io;

use crate::cellmap::{Cell, CellMap, Direction, Position};
use crate::errors::invalid_input;
use crate::parse::{lines, paragraphs};
use crate::part::Part;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
enum GridCell {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl GridCell {
    fn traversable(self) -> bool {
        match self {
            Self::Path | Self::Shelter => true,
            _ => false,
        }
    }
}

impl Cell for GridCell {
    fn to_char(self) -> char {
        match self {
            Self::Path => '.',
            Self::Crystal => '#',
            Self::Robot => '@',
            Self::Shelter => 'S',
        }
    }

    fn from_char(ch: char) -> Option<Self> {
        match ch {
            '.' => Some(Self::Path),
            '#' => Some(Self::Crystal),
            '@' => Some(Self::Robot),
            'S' => Some(Self::Shelter),
            _ => None,
        }
    }
}

struct Map {
    cells: CellMap<GridCell>,
    robots: Vec<Position>,
}

impl Map {
    fn new(lines: Vec<String>) -> io::Result<Self> {
        let mut cells = CellMap::<GridCell>::from_iter(lines.into_iter())?;

        let mut robots = Vec::<Position>::new();

        for position in cells.all_positions() {
            if cells.at(position) == Some(GridCell::Robot) {
                robots.push(position);
                *cells.at_mut(position).unwrap() = GridCell::Path;
            }
        }
        Ok(Self { cells, robots })
    }

    fn num_steps_to_shelter_robot(
        &self,
        start: Position,
        shelter: Position,
    ) -> Option<usize> {
        struct State {
            position: Position,
            steps: usize,
        }

        let mut fewest_so_far = usize::MAX;

        let mut to_check = Vec::<State>::new();
        to_check.push(State {
            position: start,
            steps: 0,
        });

        let mut best_with_position = HashMap::<Position, usize>::new();
        let mut check_best_position =
            |position: Position, steps: usize| -> bool {
                match best_with_position.entry(position) {
                    hash_map::Entry::Vacant(vacant) => {
                        vacant.insert(steps);
                        true
                    }
                    hash_map::Entry::Occupied(mut occupied) => {
                        if *occupied.get() <= steps {
                            false
                        } else {
                            occupied.insert(steps);
                            true
                        }
                    }
                }
            };

        while let Some(State { position, steps }) = to_check.pop() {
            if steps >= fewest_so_far {
                continue;
            }

            if !check_best_position(position, steps) {
                continue;
            }

            if position == shelter {
                fewest_so_far = min(fewest_so_far, steps);
                break;
            }

            let can_move_to =
                position.four_neighbors().into_iter().filter(|pos| {
                    self.cells
                        .at(*pos)
                        .map(GridCell::traversable)
                        .unwrap_or(false)
                });
            for candidate in can_move_to {
                to_check.push(State {
                    position: candidate,
                    steps: steps + 1,
                });
            }
        }

        if fewest_so_far == usize::MAX {
            None
        } else {
            Some(fewest_so_far)
        }
    }

    fn num_steps_to_shelter_robots_individual_movement(&self) -> Option<usize> {
        let all_shelters = self
            .cells
            .all_positions()
            .filter(|&pos| self.cells.at(pos) == Some(GridCell::Shelter))
            .collect::<Vec<_>>();

        let min_dist_by_robot_then_shelter = self
            .robots
            .iter()
            .map(|&robot| {
                all_shelters
                    .iter()
                    .map(|&shelter| {
                        self.num_steps_to_shelter_robot(robot, shelter)
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();

        let mut min_total = usize::MAX;

        struct Try {
            total: usize,
            occupied: Vec<bool>,
            sheltered: Vec<bool>,
        }

        let mut to_try = Vec::<Try>::new();
        to_try.push(Try {
            total: 0,
            occupied: vec![false; all_shelters.len()],
            sheltered: vec![false; self.robots.len()],
        });

        let mut fewest_to_state =
            HashMap::<(Vec<bool>, Vec<bool>), usize>::new();
        let mut check_fts =
            |occupied: Vec<bool>, sheltered: Vec<bool>, steps: usize| -> bool {
                match fewest_to_state.entry((occupied, sheltered)) {
                    hash_map::Entry::Vacant(vacant) => {
                        vacant.insert(steps);
                        true
                    }
                    hash_map::Entry::Occupied(mut occupied) => {
                        if *occupied.get() <= steps {
                            false
                        } else {
                            occupied.insert(steps);
                            true
                        }
                    }
                }
            };

        while let Some(Try {
            total,
            occupied,
            sheltered,
        }) = to_try.pop()
        {
            if total >= min_total {
                continue;
            }

            if !check_fts(occupied.clone(), sheltered.clone(), total) {
                continue;
            }

            let mut all_sheltered = true;
            for (robot_index, &is_sheltered) in sheltered.iter().enumerate() {
                if is_sheltered {
                    continue;
                }

                all_sheltered = false;

                for (shelter_index, &is_occupied) in occupied.iter().enumerate()
                {
                    if is_occupied {
                        continue;
                    }

                    let Some(dist) = min_dist_by_robot_then_shelter
                        [robot_index][shelter_index]
                    else {
                        continue;
                    };

                    let mut new_occupied = occupied.clone();
                    new_occupied[shelter_index] = true;
                    let mut new_sheltered = sheltered.clone();
                    new_sheltered[robot_index] = true;
                    to_try.push(Try {
                        total: total + dist,
                        occupied: new_occupied,
                        sheltered: new_sheltered,
                    });
                }
            }

            if all_sheltered {
                min_total = total;
            }
        }

        if min_total == usize::MAX {
            None
        } else {
            Some(min_total)
        }
    }

    fn num_steps_to_shelter_robots_broadcast(&self) -> Option<usize> {
        if self.robots.is_empty() {
            return Some(0);
        }

        struct State {
            robots: Vec<Position>,
            steps: usize,
        }

        let all_shelters = self
            .cells
            .all_positions()
            .filter(|&pos| self.cells.at(pos) == Some(GridCell::Shelter))
            .collect::<Vec<_>>();

        if all_shelters.len() < self.robots.len() {
            return None;
        }

        let mut best_with_positions = HashMap::<Vec<Position>, usize>::new();
        let mut check_best_position =
            |mut robots: Vec<Position>, steps: usize| -> bool {
                robots.sort();
                match best_with_positions.entry(robots) {
                    hash_map::Entry::Vacant(vacant) => {
                        vacant.insert(steps);
                        true
                    }
                    hash_map::Entry::Occupied(mut occupied) => {
                        if *occupied.get() <= steps {
                            false
                        } else {
                            occupied.insert(steps);
                            true
                        }
                    }
                }
            };

        let all_traversable = self
            .cells
            .all_positions()
            .filter(|&pos| {
                self.cells
                    .at(pos)
                    .map(GridCell::traversable)
                    .unwrap_or(false)
            })
            .collect::<Vec<_>>();

        let min_dist_by_location_all_shelters = all_traversable
            .into_iter()
            .map(|pos| {
                (
                    pos,
                    all_shelters
                        .iter()
                        .map(|&shelter| {
                            self.num_steps_to_shelter_robot(pos, shelter)
                        })
                        .collect(),
                )
            })
            .collect::<HashMap<Position, Vec<Option<usize>>>>();
        let min_dist_by_location_any_shelter =
            min_dist_by_location_all_shelters
                .iter()
                .map(|(&pos, shelters)| {
                    (
                        pos,
                        shelters
                            .into_iter()
                            .filter_map(|shelter| *shelter)
                            .min(),
                    )
                })
                .collect::<HashMap<Position, Option<usize>>>();

        let mut fewest_so_far = usize::MAX;

        let mut to_check = Vec::<State>::new();
        to_check.push(State {
            robots: self.robots.clone(),
            steps: 0,
        });

        while let Some(State { robots, steps }) = to_check.pop() {
            let Some(min_dist_to_shelters): Option<usize> = robots
                .iter()
                .map(|robot| {
                    min_dist_by_location_any_shelter
                        .get(robot)
                        .map(|ptr| *ptr)
                        .flatten()
                })
                .max()
                .unwrap()
            else {
                continue;
            };

            if steps + min_dist_to_shelters >= fewest_so_far {
                continue;
            }

            if !check_best_position(robots.clone(), steps) {
                continue;
            }

            let all_sheltered = robots
                .iter()
                .all(|pos| self.cells.at(*pos) == Some(GridCell::Shelter));
            if all_sheltered {
                fewest_so_far = min(fewest_so_far, steps);
            }

            for direction in Direction::ALL {
                let mut new_robots = robots.clone();
                let mut any_shorter = false;
                for (i, robot_pos) in robots.iter().enumerate() {
                    let candidate = robot_pos.move_one(direction);

                    if !self
                        .cells
                        .at(candidate)
                        .map(GridCell::traversable)
                        .unwrap_or(false)
                    {
                        continue;
                    }

                    // We assume there aren't robots next to each other moving
                    // simultaneously
                    if robots.iter().any(|other_pos| candidate == *other_pos) {
                        continue;
                    }

                    if !any_shorter {
                        let old_shelter_dists =
                            min_dist_by_location_all_shelters
                                .get(robot_pos)
                                .unwrap();
                        let new_shelter_dists =
                            min_dist_by_location_all_shelters
                                .get(&candidate)
                                .unwrap();
                        for (old_dist, new_dist) in old_shelter_dists
                            .into_iter()
                            .zip(new_shelter_dists.into_iter())
                        {
                            if new_dist < old_dist {
                                any_shorter = true;
                                break;
                            }
                        }
                    }

                    new_robots[i] = candidate;
                }

                if any_shorter {
                    to_check.push(State {
                        robots: new_robots,
                        steps: steps + 1,
                    });
                }
            }
        }

        if fewest_so_far == usize::MAX {
            None
        } else {
            Some(fewest_so_far)
        }
    }

    fn num_steps_to_shelter_robots(&self, part: Part) -> Option<usize> {
        match part {
            Part::Part1 => {
                self.num_steps_to_shelter_robots_individual_movement()
            }
            Part::Part2 => self.num_steps_to_shelter_robots_broadcast(),
        }
    }
}

pub fn run<R: io::Read>(
    part: Part,
    reader: io::BufReader<R>,
) -> io::Result<()> {
    let maps = paragraphs(lines(reader)?)
        .map(Map::new)
        .collect::<io::Result<Vec<_>>>()?;

    let mut result = 1usize;
    for map in maps {
        let Some(this_result) = map.num_steps_to_shelter_robots(part) else {
            return Err(invalid_input("Could not put all robots in shelters"));
        };
        result *= this_result;
    }

    println!("{result}");

    Ok(())
}
