use std::collections::{HashSet, VecDeque};
use std::io;
use std::str::FromStr;

use crate::errors::invalid_input;
use crate::parse::{lines_vec, parse_words};
use crate::part::Part;

#[derive(Debug)]
enum Button {
    Append { digit: i64 },
    Multiply { multiplicand: i64 },
    Divide { divisor: i64 },
    Replace { from: i64, to: i64 },
    Octal,
    Backspace,
}

impl Button {
    fn unsafe_apply(&self, display: i64) -> i64 {
        // Not worrying about overflow right now
        match self {
            Self::Append { digit } => {
                if display == 0 {
                    *digit
                } else {
                    display * 10 + *digit
                }
            }
            Self::Multiply { multiplicand } => display * *multiplicand,
            Self::Divide { divisor } => display / *divisor,
            Self::Replace { from, to } => {
                if display == 0 {
                    if *from == 0 { *to } else { display }
                } else {
                    // We assume no negatives
                    assert!(display > 0);
                    let mut result = 0;
                    let mut remaining = display;
                    let mut multiplier = 1;
                    while remaining > 0 {
                        let digit = remaining % 10;
                        remaining /= 10;
                        let transformed_digit =
                            if digit == *from { *to } else { digit };
                        result += multiplier * transformed_digit;
                        multiplier *= 10;
                    }
                    result
                }
            }
            Self::Octal => {
                if display == 0 {
                    0
                } else {
                    // We assume no negatives
                    assert!(display > 0);
                    let mut result = 0;
                    let mut remaining = display;
                    let mut multiplier = 1;
                    while remaining > 0 {
                        let digit = remaining % 8;
                        remaining /= 8;
                        result += multiplier * digit;
                        multiplier *= 10;
                    }
                    result
                }
            }
            Self::Backspace => display / 10,
        }
    }

    fn safe_apply(&self, display: i64) -> i64 {
        let applied = self.unsafe_apply(display);
        if applied == 0 || applied.ilog10() < 4 {
            applied
        } else {
            display
        }
    }
}

impl FromStr for Button {
    type Err = io::Error;

    fn from_str(string: &str) -> io::Result<Self> {
        if string.is_empty()
            || !string.starts_with('[')
            || !string.ends_with(']')
        {
            return Err(invalid_input("Expected [...]"));
        }

        let inner_content = &string[1..string.len() - 1];
        if inner_content.is_empty() {
            return Err(invalid_input("Expected content inside button"));
        }

        if inner_content == "bksp" {
            return Ok(Self::Backspace);
        }
        if inner_content == "oct" {
            return Ok(Self::Octal);
        }
        if inner_content.len() == 4 && &inner_content[1..3] == "->" {
            let Some(from) = inner_content.chars().nth(0).unwrap().to_digit(10)
            else {
                return Err(invalid_input("Expected from digit"));
            };
            let Some(to) = inner_content.chars().nth(3).unwrap().to_digit(10)
            else {
                return Err(invalid_input("Expected to digit"));
            };
            return Ok(Self::Replace {
                from: from.into(),
                to: to.into(),
            });
        }

        match inner_content.chars().nth(0).unwrap() {
            '*' => Ok(Self::Multiply {
                multiplicand: (&inner_content[1..])
                    .parse()
                    .map_err(invalid_input)?,
            }),
            '/' => Ok(Self::Divide {
                divisor: (&inner_content[1..])
                    .parse()
                    .map_err(invalid_input)?,
            }),
            _ => {
                if inner_content.len() != 1 {
                    return Err(invalid_input(
                        "Expected only one digit for append",
                    ));
                }
                Ok(Self::Append {
                    digit: inner_content.parse().map_err(invalid_input)?,
                })
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Try {
    display: i64,
    presses: usize,
}

fn num_outputs_after_n_or_fewer_presses(
    buttons: &Vec<Button>,
    n: Option<usize>,
) -> i64 {
    let mut possibilities = HashSet::<i64>::new();
    let mut to_try = VecDeque::<Try>::new();
    to_try.push_back(Try {
        display: 0,
        presses: 0,
    });

    while let Some(next) = to_try.pop_front() {
        // Prune possibilities that we've already seen. We need a queue (BFS)
        // for this to ensure that we don't prune shorter ways to get to a
        // possibility.
        if !possibilities.insert(next.display) {
            continue;
        }

        if let Some(limit) = n {
            if next.presses >= limit {
                continue;
            }
        }

        for button in buttons {
            to_try.push_back(Try {
                display: button.safe_apply(next.display),
                presses: next.presses + 1,
            });
        }
    }

    possibilities.into_iter().sum()
}

pub fn run<R: io::Read>(
    part: Part,
    reader: io::BufReader<R>,
) -> io::Result<()> {
    let [line] = &lines_vec(reader)?[..] else {
        return Err(invalid_input("Expected only one line"));
    };

    let buttons = parse_words::<Button>(line)?;

    let limit = match part {
        Part::Part1 => Some(3),
        Part::Part2 => None,
    };
    let result = num_outputs_after_n_or_fewer_presses(&buttons, limit);
    println!("{result}");

    Ok(())
}
