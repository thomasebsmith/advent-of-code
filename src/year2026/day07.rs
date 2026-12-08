use std::collections::HashMap;
use std::io;
use std::io::BufRead;

use num_rational::Rational64;

use crate::equations::LinearEquations;
use crate::errors::invalid_input;
use crate::part::Part;

type Num = Rational64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Position {
    row: Num,
    col: Num,
}

#[derive(Clone, Debug)]
enum Instruction {
    ExactCoords(Position),
    Offset(String, Position),
    Between(String, String),
}

fn position_from_string(string: &str) -> io::Result<Position> {
    let &[row_str, col_str] = &string.split(',').collect::<Vec<_>>()[..] else {
        return Err(invalid_input("Expected row,col"));
    };
    Ok(Position {
        row: row_str.parse().map_err(invalid_input)?,
        col: col_str.parse().map_err(invalid_input)?,
    })
}

struct Locations {
    instructions: Vec<(String, Instruction)>,
    known: HashMap<String, Position>,
}

impl Locations {
    fn new<R: io::Read>(reader: io::BufReader<R>) -> io::Result<Self> {
        let mut instructions = Vec::<(String, Instruction)>::new();
        for line in reader.lines() {
            let line = line?;
            let words = line.split(' ').collect::<Vec<_>>();

            let instruction = match words.len() {
                4 => {
                    if words[1] != "is" || words[2] != "at" {
                        return Err(invalid_input(
                            "Expected <X> is at <coords>",
                        ));
                    }
                    Instruction::ExactCoords(position_from_string(words[3])?)
                }
                5 => {
                    if words[1] != "is" || words[3] != "from" {
                        return Err(invalid_input(
                            "Expected <X> is <offset> from <Y>",
                        ));
                    }
                    Instruction::Offset(
                        words[4].to_owned(),
                        position_from_string(words[2])?,
                    )
                }
                6 => {
                    if words[1] != "is"
                        || words[2] != "between"
                        || words[4] != "and"
                    {
                        return Err(invalid_input(
                            "Expected <X> is between <Y> and <Z>",
                        ));
                    }
                    Instruction::Between(
                        words[3].to_owned(),
                        words[5].to_owned(),
                    )
                }
                _ => {
                    return Err(invalid_input(format!(
                        "Unknown instruction {line}"
                    )));
                }
            };

            let described_location = words[0];
            instructions.push((described_location.to_owned(), instruction));
        }

        let mut result = Self {
            instructions,
            known: HashMap::new(),
        };
        result.build_known();
        Ok(result)
    }

    fn build_known(&mut self) {
        let mut row_system = LinearEquations::new();
        let mut col_system = LinearEquations::new();

        for (described, inst) in &self.instructions {
            let (row_eq, row_const, col_eq, col_const) = match inst {
                Instruction::ExactCoords(position) => (
                    vec![(described.clone(), Num::ONE)],
                    -position.row,
                    vec![(described.clone(), Num::ONE)],
                    -position.col,
                ),
                Instruction::Offset(from, position) => (
                    vec![
                        (described.clone(), Num::ONE),
                        (from.clone(), -Num::ONE),
                    ],
                    -position.row,
                    vec![
                        (described.clone(), Num::ONE),
                        (from.clone(), -Num::ONE),
                    ],
                    -position.col,
                ),
                Instruction::Between(a, b) => (
                    vec![
                        (described.clone(), Num::ONE),
                        (a.clone(), Num::new(-1, 2)),
                        (b.clone(), Num::new(-1, 2)),
                    ],
                    Num::ZERO,
                    vec![
                        (described.clone(), Num::ONE),
                        (a.clone(), Num::new(-1, 2)),
                        (b.clone(), Num::new(-1, 2)),
                    ],
                    Num::ZERO,
                ),
            };
            row_system.add_equation(row_eq, row_const);
            col_system.add_equation(col_eq, col_const);
        }

        let row_solution = row_system.solve();
        let col_solution = col_system.solve();

        for (variable, row) in row_solution {
            if let Some(&col) = col_solution.get(&variable) {
                self.known.insert(variable, Position { row, col });
            }
        }
    }

    fn locate(&self, location: &str) -> Option<Position> {
        self.known.get(location).map(|x| *x)
    }
}

pub fn run<R: io::Read>(
    part: Part,
    reader: io::BufReader<R>,
) -> io::Result<()> {
    let locations = Locations::new(reader)?;
    let to_locate = match part {
        Part::Part1 => "SHOVEL",
        Part::Part2 => "X",
    };
    let location = locations.locate(to_locate).ok_or_else(|| {
        invalid_input(format!("Could not locate {to_locate}"))
    })?;
    let result = format!("{},{}", location.row, location.col);
    println!("{result}");

    Ok(())
}
