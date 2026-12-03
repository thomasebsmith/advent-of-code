use std::collections::HashSet;
use std::io;

use crate::cellmap::{Cell, CellMap, Position};
use crate::part::Part;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
enum GridCell {
    Tree,
    Empty,
}

impl Cell for GridCell {
    fn to_char(self) -> char {
        match self {
            Self::Tree => '#',
            Self::Empty => '.',
        }
    }

    fn from_char(ch: char) -> Option<Self> {
        match ch {
            '#' => Some(Self::Tree),
            '.' => Some(Self::Empty),
            _ => None,
        }
    }
}

impl CellMap<GridCell> {
    fn num_squares<const ALLOW_ROTATED: bool>(&self) -> usize {
        let mut tree_positions = Vec::<Position>::new();
        for row in 0..self.height() {
            for col in 0..self.width() {
                let position = Position { row, col };
                if self.at(position) == Some(GridCell::Tree) {
                    tree_positions.push(position);
                }
            }
        }

        let mut used_diagonals = HashSet::<(Position, Position)>::new();

        let mut result = 0usize;

        for i in 0..tree_positions.len() {
            let top_left = tree_positions[i];
            for j in 0..tree_positions.len() {
                if i == j {
                    continue;
                }
                let top_right = tree_positions[j];

                if top_left.col >= top_right.col {
                    continue;
                }

                let downwardness = top_right.row - top_left.row;

                if !ALLOW_ROTATED && downwardness != 0 {
                    continue;
                }

                let rightwardness = top_right.col - top_left.col;

                let bottom_left = Position {
                    row: top_left.row + rightwardness,
                    col: top_left.col - downwardness,
                };
                if self.at(bottom_left) != Some(GridCell::Tree) {
                    continue;
                }

                let bottom_right = Position {
                    row: top_right.row + rightwardness,
                    col: top_right.col - downwardness,
                };

                if self.at(bottom_right) != Some(GridCell::Tree) {
                    continue;
                }

                let diagonal = if downwardness < 0 {
                    (top_right, bottom_left)
                } else {
                    (top_left, bottom_right)
                };
                if !used_diagonals.insert(diagonal) {
                    continue;
                }

                result += 1;
            }
        }

        result
    }
}

pub fn run<R: io::Read>(
    part: Part,
    reader: io::BufReader<R>,
) -> io::Result<()> {
    let map = CellMap::<GridCell>::new(reader)?;

    let result = match part {
        Part::Part1 => map.num_squares::<false>(),
        Part::Part2 => map.num_squares::<true>(),
    };

    println!("{result}");

    Ok(())
}
