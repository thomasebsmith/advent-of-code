use std::io;

use crate::errors::invalid_input;
use crate::parse::lines;
use crate::part::Part;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
enum Color {
    R,
    O,
    Y,
    G,
    B,
    V,
    Unknown,
}

impl Color {
    fn from_char(value: char) -> io::Result<Self> {
        match value {
            'r' => Ok(Self::R),
            'o' => Ok(Self::O),
            'y' => Ok(Self::Y),
            'g' => Ok(Self::G),
            'b' => Ok(Self::B),
            'v' => Ok(Self::V),
            '?' => Ok(Self::Unknown),
            _ => Err(invalid_input(format!("Invalid color char {value}"))),
        }
    }
}

type Barcode = Vec<Color>;

fn matches(barcode: &Barcode, candidate_len: usize) -> bool {
    for i in 0..candidate_len {
        let mut expected = barcode[i];
        let mut j = candidate_len + i;
        while j < barcode.len() {
            let to_compare = barcode[j];

            if expected == Color::Unknown {
                expected = to_compare;
            } else if to_compare != expected && to_compare != Color::Unknown {
                return false;
            }

            j += candidate_len;
        }
    }

    true
}

fn min_instructions_to_print(barcode: &Barcode) -> usize {
    for candidate_len in 1..barcode.len() {
        if matches(barcode, candidate_len) {
            return candidate_len;
        }
    }

    barcode.len()
}

pub fn run<R: io::Read>(
    part: Part,
    reader: io::BufReader<R>,
) -> io::Result<()> {
    let barcodes = match part {
        Part::Part1 => lines(reader)?
            .map(|line| {
                line.chars()
                    .map(Color::from_char)
                    .collect::<io::Result<Vec<_>>>()
            })
            .collect::<io::Result<Vec<_>>>()?,
        Part::Part2 => {
            vec![
                lines(reader)?
                    .flat_map(|line| {
                        line.chars().collect::<Vec<_>>().into_iter()
                    })
                    .map(Color::from_char)
                    .collect::<io::Result<Vec<_>>>()?,
            ]
        }
    };

    let result = barcodes
        .iter()
        .map(min_instructions_to_print)
        .sum::<usize>();

    println!("{result}");

    Ok(())
}
