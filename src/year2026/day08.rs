use std::io;

use crate::errors::invalid_input;
use crate::parse::lines_vec;
use crate::part::Part;

fn generated_char_index_helper(
    mut offset: usize,
    mut steps: usize,
    mut length: usize,
) -> usize {
    loop {
        assert!(length > offset);

        if steps == 0 {
            return offset;
        }

        let prev_length = length - steps;
        if prev_length <= offset {
            // Offset is in this section
            let offset_in_this_addition = offset - prev_length;
            let reversed_offset_in_this_addition =
                steps - offset_in_this_addition - 1;
            let prev_offset = (steps - 1) + reversed_offset_in_this_addition;

            // become generated_char_index_helper(prev_offset, steps - 1,
            // prev_length)
            offset = prev_offset;
            steps -= 1;
            length = prev_length;
        } else {
            // become generated_char_index_helper(offset, steps - 1,
            // prev_length)
            steps -= 1;
            length = prev_length;
        }
    }
}

fn generated_char_index(seed_length: usize, offset: usize) -> usize {
    if offset < seed_length {
        return offset;
    }

    let offset_after_seed = offset - seed_length;

    // added_length = steps * (steps + 1) / 2
    // 2 * added_length = steps^2 + steps
    // steps^2 + steps - 2 * added_length = 0
    // steps = (-1 +- sqrt(1 + 8 * added_length)) / 2
    let num_required_steps = ((1 + 8 * offset_after_seed).isqrt() - 1) / 2 + 1;

    let length_after_steps =
        num_required_steps * (num_required_steps + 1) / 2 + seed_length;
    generated_char_index_helper(offset, num_required_steps, length_after_steps)
}

pub fn run<R: io::Read>(
    part: Part,
    reader: io::BufReader<R>,
) -> io::Result<()> {
    let [seed_line, start_line, length_line] = &lines_vec(reader)?[..] else {
        return Err(invalid_input("Expected 3 lines"));
    };

    let Some(seed) = seed_line.strip_prefix("Seed: ") else {
        return Err(invalid_input("First line must contain seed"));
    };
    let Some(start) = start_line
        .strip_prefix("Password start: ")
        .and_then(|text| text.parse::<usize>().ok())
    else {
        return Err(invalid_input("Second line must contain password start"));
    };
    let Some(length) = length_line
        .strip_prefix("Password length: ")
        .and_then(|text| text.parse::<usize>().ok())
    else {
        return Err(invalid_input("Third line must contain password length"));
    };

    let start = match part {
        Part::Part1 => start,
        Part::Part2 => 100_000_000_000_000 + start,
    };

    let mut result = String::new();
    let seed_length = seed.len();
    for i in start - 1..start - 1 + length {
        result.push(
            seed.chars()
                .nth(generated_char_index(seed_length, i))
                .unwrap(),
        );
    }

    println!("{result}");

    Ok(())
}
