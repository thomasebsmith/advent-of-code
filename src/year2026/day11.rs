use std::cmp::{max, min};
use std::collections::HashMap;
use std::io;
use std::io::BufRead;

use crate::errors::invalid_input;
use crate::part::Part;

type Num = i64;

// Both start and end are inclusive.
// Annoyingly, this can't be empty, but it can represent all ints of a certain
// size. It could be empty if we didn't allow backwards ranges.
// In hindsight after solving the problem, I don't think backwards ranges are
// necessary, but they're implemented, so I'm leaving them.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct InclusiveRange {
    start: Num,
    end: Num,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Operation {
    Add(Num),
    SubtractFrom(Num),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Condition {
    LessThan(Num),
    GreaterThan(Num),
    True,
}

struct RangedEvaluation {
    true_range: Option<InclusiveRange>,
    false_range: Option<InclusiveRange>,
}

struct Instruction {
    operation: Operation,
    condition: Condition,
}

struct Program {
    instructions: Vec<Instruction>,
}

impl InclusiveRange {
    const EVERYTHING: Self = Self {
        start: Num::MIN,
        end: Num::MAX,
    };

    fn contains(self, number: Num) -> bool {
        if self.start <= self.end {
            number >= self.start && number <= self.end
        } else {
            number >= self.end && number <= self.start
        }
    }
}

impl Operation {
    fn new(string: &str) -> io::Result<Self> {
        if let Some(number_str) = string.strip_prefix("acc + ") {
            let number = number_str.parse::<Num>().map_err(invalid_input)?;
            Ok(Self::Add(number))
        } else if let Some(number_str) = string.strip_suffix(" - acc") {
            let number = number_str.parse::<Num>().map_err(invalid_input)?;
            Ok(Self::SubtractFrom(number))
        } else {
            Err(invalid_input(format!("Unknown operation \"{string}\"")))
        }
    }

    fn apply(self, value: Num) -> Num {
        match self {
            Self::Add(to_add) => value + to_add,
            Self::SubtractFrom(to_subtract_from) => to_subtract_from - value,
        }
    }

    fn apply_range(self, range: InclusiveRange) -> Option<InclusiveRange> {
        match self {
            Self::Add(to_add) => {
                if range.start.checked_add(to_add).is_none()
                    && range.end.checked_add(to_add).is_none()
                {
                    None
                } else {
                    Some(InclusiveRange {
                        start: range.start.saturating_add(to_add),
                        end: range.end.saturating_add(to_add),
                    })
                }
            }
            Self::SubtractFrom(to_subtract_from) => {
                if to_subtract_from.checked_sub(range.start).is_none()
                    && to_subtract_from.checked_sub(range.end).is_none()
                {
                    None
                } else {
                    Some(InclusiveRange {
                        start: to_subtract_from.saturating_sub(range.start),
                        end: to_subtract_from.saturating_sub(range.end),
                    })
                }
            }
        }
    }
}

impl Condition {
    fn new(string: &str) -> io::Result<Self> {
        let Some(string) = string.strip_prefix("acc ") else {
            return Err(invalid_input("Condition must start with \"acc \""));
        };

        let Some((operation_str, number_str)) = string.split_once(' ') else {
            return Err(invalid_input("Expected acc <operation> <num>"));
        };

        let number = number_str.parse::<Num>().map_err(invalid_input)?;

        match operation_str {
            "<" => Ok(Self::LessThan(number)),
            ">" => Ok(Self::GreaterThan(number)),
            _ => Err(invalid_input(format!(
                "Unknown operation \"{operation_str}\""
            ))),
        }
    }

    fn evaluate(self, value: Num) -> bool {
        match self {
            Self::LessThan(to_compare) => value < to_compare,
            Self::GreaterThan(to_compare) => value > to_compare,
            Self::True => true,
        }
    }

    fn evaluate_range(self, range: InclusiveRange) -> RangedEvaluation {
        match self {
            Self::LessThan(to_compare) => {
                let range_min = min(range.start, range.end);
                let range_max = max(range.start, range.end);
                if range_min >= to_compare {
                    RangedEvaluation {
                        true_range: None,
                        false_range: Some(range),
                    }
                } else if range_max < to_compare {
                    RangedEvaluation {
                        true_range: Some(range),
                        false_range: None,
                    }
                } else if range.start <= range.end {
                    // Forwards (normal) range
                    RangedEvaluation {
                        true_range: Some(InclusiveRange {
                            start: range.start,
                            end: to_compare - 1,
                        }),
                        false_range: Some(InclusiveRange {
                            start: to_compare,
                            end: range.end,
                        }),
                    }
                } else {
                    // Backwards range
                    RangedEvaluation {
                        true_range: Some(InclusiveRange {
                            start: to_compare - 1,
                            end: range.end,
                        }),
                        false_range: Some(InclusiveRange {
                            start: range.start,
                            end: to_compare,
                        }),
                    }
                }
            }
            Self::GreaterThan(to_compare) => {
                let range_min = min(range.start, range.end);
                let range_max = max(range.start, range.end);
                if range_max <= to_compare {
                    RangedEvaluation {
                        true_range: None,
                        false_range: Some(range),
                    }
                } else if range_min > to_compare {
                    RangedEvaluation {
                        true_range: Some(range),
                        false_range: None,
                    }
                } else if range.start <= range.end {
                    // Forwards (normal) range
                    RangedEvaluation {
                        true_range: Some(InclusiveRange {
                            start: to_compare + 1,
                            end: range.end,
                        }),
                        false_range: Some(InclusiveRange {
                            start: range.start,
                            end: to_compare,
                        }),
                    }
                } else {
                    // Backwards range
                    RangedEvaluation {
                        true_range: Some(InclusiveRange {
                            start: range.start,
                            end: to_compare + 1,
                        }),
                        false_range: Some(InclusiveRange {
                            start: to_compare,
                            end: range.end,
                        }),
                    }
                }
            }
            Self::True => RangedEvaluation {
                true_range: Some(range),
                false_range: None,
            },
        }
    }
}

impl Instruction {
    fn new<S: AsRef<str>>(line: S) -> io::Result<Self> {
        let line = line.as_ref();
        let suffix = line.strip_prefix("acc = ").ok_or_else(|| {
            invalid_input("Instructions must start with \"acc = \"")
        })?;
        let (operation_str, condition) = match suffix.split_once(" if ") {
            Some((operation_str, condition_str)) => {
                (operation_str, Condition::new(condition_str)?)
            }
            None => (suffix, Condition::True),
        };
        let operation = Operation::new(operation_str)?;

        Ok(Self {
            operation,
            condition,
        })
    }

    fn execute(&self, value: Num) -> Num {
        if self.condition.evaluate(value) {
            self.operation.apply(value)
        } else {
            value
        }
    }

    fn execute_range(
        &self,
        range: InclusiveRange,
    ) -> impl IntoIterator<Item = InclusiveRange> {
        let mut results = Vec::<InclusiveRange>::new();

        let RangedEvaluation {
            true_range,
            false_range,
        } = self.condition.evaluate_range(range);

        if let Some(true_range) = true_range {
            if let Some(result) = self.operation.apply_range(true_range) {
                results.push(result);
            }
        }
        if let Some(false_range) = false_range {
            results.push(false_range);
        }

        results
    }
}

impl Program {
    fn new<R: io::Read>(reader: io::BufReader<R>) -> io::Result<Self> {
        Ok(Self {
            instructions: reader
                .lines()
                .map(|line| line.and_then(Instruction::new))
                .collect::<io::Result<Vec<_>>>()?,
        })
    }

    fn run(&self, initial_acc: Num) -> Num {
        let mut acc = initial_acc;
        for instruction in self.instructions.iter() {
            acc = instruction.execute(acc);
        }
        acc
    }

    fn num_ways_to_get(&self, ending_acc: Num) -> usize {
        let mut ranges = HashMap::<InclusiveRange, usize>::new();
        ranges.insert(InclusiveRange::EVERYTHING, 1);

        for instruction in self.instructions.iter() {
            let mut new_ranges =
                HashMap::<InclusiveRange, usize>::with_capacity(ranges.len());
            for (output_range, count) in ranges {
                for new_output_range in instruction.execute_range(output_range)
                {
                    *new_ranges.entry(new_output_range).or_insert(0) += count;
                }
            }
            ranges = new_ranges;
        }

        ranges
            .into_iter()
            .filter(|(range, _)| range.contains(ending_acc))
            .map(|(_, count)| count)
            .sum()
    }
}

pub fn run<R: io::Read>(
    part: Part,
    reader: io::BufReader<R>,
) -> io::Result<()> {
    let program = Program::new(reader)?;
    let result = match part {
        Part::Part1 => program.run(2026),
        Part::Part2 => program.num_ways_to_get(2026) as Num,
    };
    println!("{result}");

    Ok(())
}
