use std::collections::HashMap;
use std::io;

use crate::errors::invalid_input;
use crate::parse::lines_vec;
use crate::part::Part;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Waypoint {
    R,
    O,
    Y,
    G,
    B,
    V,
}

impl Waypoint {
    fn value(self) -> i64 {
        match self {
            Self::R => 0,
            Self::O => 1,
            Self::Y => 2,
            Self::G => 3,
            Self::B => 4,
            Self::V => 5,
        }
    }

    fn from_value(value: i64) -> Option<Self> {
        match value {
            0 => Some(Self::R),
            1 => Some(Self::O),
            2 => Some(Self::Y),
            3 => Some(Self::G),
            4 => Some(Self::B),
            5 => Some(Self::V),
            _ => None,
        }
    }

    fn from_char(value: char) -> io::Result<Self> {
        match value {
            'r' => Ok(Self::R),
            'o' => Ok(Self::O),
            'y' => Ok(Self::Y),
            'g' => Ok(Self::G),
            'b' => Ok(Self::B),
            'v' => Ok(Self::V),
            _ => Err(invalid_input(format!("Invalid waypoint char {value}"))),
        }
    }

    fn distance_to(self, other: Waypoint) -> i64 {
        let short_dist = (6 + other.value() - self.value()) % 6;
        if short_dist == 0 { 6 } else { short_dist }
    }
}

struct State {
    waypoint: Waypoint,
    distance_traveled: i64,
}

impl State {
    fn new() -> Self {
        Self {
            waypoint: Waypoint::R,
            distance_traveled: 0,
        }
    }

    fn travel_to(&mut self, next_waypoint: Waypoint) {
        self.distance_traveled += self.waypoint.distance_to(next_waypoint);
        self.waypoint = next_waypoint;
    }
}

fn rearrange_for_max_distance(program: &Vec<Waypoint>) -> Vec<Waypoint> {
    let mut available = HashMap::<Waypoint, usize>::new();
    for waypoint in program {
        *available.entry(*waypoint).or_insert(0) += 1;
    }

    let mut last_waypoint = Waypoint::R;
    let mut new_program = Vec::<Waypoint>::with_capacity(program.len());

    'outer: loop {
        for distance in (1..7).rev() {
            let target_waypoint =
                Waypoint::from_value((last_waypoint.value() + distance) % 6)
                    .unwrap();
            let remaining = available.entry(target_waypoint).or_insert(0);
            if *remaining > 0 {
                *remaining -= 1;
                new_program.push(target_waypoint);
                last_waypoint = target_waypoint;
                continue 'outer;
            }
        }

        break;
    }

    assert!(new_program.len() == program.len());

    new_program
}

pub fn run<R: io::Read>(
    part: Part,
    reader: io::BufReader<R>,
) -> io::Result<()> {
    let [line] = &lines_vec(reader)?[..] else {
        return Err(invalid_input("Expected only one line"));
    };

    let mut program = line
        .chars()
        .map(Waypoint::from_char)
        .collect::<io::Result<Vec<_>>>()?;

    if part == Part::Part2 {
        program = rearrange_for_max_distance(&program);
    }

    let mut state = State::new();

    for waypoint in program {
        state.travel_to(waypoint);
    }

    let result = state.distance_traveled;
    println!("{result}");

    Ok(())
}
