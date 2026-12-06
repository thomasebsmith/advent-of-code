use std::collections::{HashMap, HashSet, VecDeque, hash_map};
use std::io;
use std::io::BufRead;

use crate::errors::invalid_input;
use crate::part::Part;

pub fn run<R: io::Read>(
    part: Part,
    reader: io::BufReader<R>,
) -> io::Result<()> {
    let mut neighbors_by_vertex = HashMap::<usize, HashSet<usize>>::new();

    for line in reader.lines() {
        let line = line?;
        let &[from, to] = &line.split('-').collect::<Vec<_>>()[..] else {
            return Err(invalid_input("Expected from-to"));
        };
        let from_num = from.parse::<usize>().map_err(invalid_input)?;
        let to_nums = to
            .split(',')
            .map(|el| el.parse::<usize>().map_err(invalid_input))
            .collect::<io::Result<Vec<_>>>()?;
        for to_num in to_nums {
            neighbors_by_vertex
                .entry(from_num)
                .or_default()
                .insert(to_num);
            neighbors_by_vertex
                .entry(to_num)
                .or_default()
                .insert(from_num);
        }
    }

    let num_vertices = neighbors_by_vertex.len();
    let side_length = num_vertices.isqrt();
    if side_length * side_length != num_vertices {
        return Err(invalid_input("Grid must be square"));
    }
    let side_length: i64 = side_length.try_into().map_err(invalid_input)?;

    let corner_vertices = neighbors_by_vertex
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(&k, _)| k)
        .collect::<Vec<_>>();

    if corner_vertices.len() != 4 {
        return Err(invalid_input("There must be 4 corner lights"));
    }

    let distances_from = |vertex: usize| -> HashMap<usize, i64> {
        let mut distances = HashMap::<usize, i64>::new();
        let mut to_search = VecDeque::<(usize, i64)>::new();
        to_search.push_back((vertex, 0));
        while let Some((vertex, dist)) = to_search.pop_front() {
            let entry = distances.entry(vertex);
            if let hash_map::Entry::Occupied(ref occupied_entry) = entry {
                if *occupied_entry.get() <= dist {
                    continue;
                }
            }
            entry.insert_entry(dist);
            if let Some(neighbors) = neighbors_by_vertex.get(&vertex) {
                for &neighbor in neighbors {
                    to_search.push_back((neighbor, dist + 1));
                }
            }
        }
        distances
    };

    const INTERESTING_VERTEX: usize = 2026;
    const LIGHT_ONE_COORDS: (i64, i64) = (47, 30);

    if !neighbors_by_vertex.contains_key(&1)
        || !neighbors_by_vertex.contains_key(&2)
        || !neighbors_by_vertex.contains_key(&INTERESTING_VERTEX)
    {
        return Err(invalid_input(format!(
            "Lights 1, 2, and {INTERESTING_VERTEX} must exist"
        )));
    }

    let distances_from_corners = corner_vertices
        .iter()
        .map(|&cv| distances_from(cv))
        .collect::<Vec<_>>();

    // Light #1 should be 18 rows below and 29 rows left of light #2.
    // Therefore, light #1 should be:
    //  - 11 units closer to the top left than light #2
    //  - 47 units farther from the top right than light #2
    //  - 47 units closer to the bottom left than light #2
    //  - 11 units farther from the bottom right than light #2
    let diffs = distances_from_corners
        .iter()
        .map(|dists| dists.get(&1).unwrap() - dists.get(&2).unwrap())
        .collect::<Vec<_>>();
    let top_left_index = diffs
        .iter()
        .enumerate()
        .filter(|&(_, &dist)| dist == -11)
        .map(|(i, _)| i)
        .next()
        .ok_or_else(|| invalid_input("Expected -11 distance"))?;
    let top_right_index = diffs
        .iter()
        .enumerate()
        .filter(|&(_, &dist)| dist == 47)
        .map(|(i, _)| i)
        .next()
        .ok_or_else(|| invalid_input("Expected 47 distance"))?;
    let bottom_left_index = diffs
        .iter()
        .enumerate()
        .filter(|&(_, &dist)| dist == -47)
        .map(|(i, _)| i)
        .next()
        .ok_or_else(|| invalid_input("Expected -47 distance"))?;

    let mut middle_vertex = Option::<usize>::None;
    for &vertex in neighbors_by_vertex.keys() {
        let expected_dist = distances_from_corners[0].get(&vertex).unwrap();
        if distances_from_corners
            .iter()
            .all(|dists| dists.get(&vertex).unwrap() == expected_dist)
        {
            middle_vertex = Some(vertex);
            break;
        }
    }

    let Some(middle_vertex) = middle_vertex else {
        return Err(invalid_input("No middle light"));
    };

    let relative_coords = |vertex: usize| -> (i64, i64) {
        let tl_dist =
            distances_from_corners[top_left_index].get(&vertex).unwrap();
        let tr_dist = distances_from_corners[top_right_index]
            .get(&vertex)
            .unwrap();
        let bl_dist = distances_from_corners[bottom_left_index]
            .get(&vertex)
            .unwrap();

        let relative_row = (tl_dist + tr_dist + 1 - side_length) / 2;
        let relative_column = (tl_dist + bl_dist + 1 - side_length) / 2;

        (relative_row, relative_column)
    };

    let light_one_rel_coords = relative_coords(1);
    let row_offset = LIGHT_ONE_COORDS.0 - light_one_rel_coords.0;
    let col_offset = LIGHT_ONE_COORDS.1 - light_one_rel_coords.1;

    let interesting_rel_coords = relative_coords(INTERESTING_VERTEX);
    let interesting_abs_row = interesting_rel_coords.0 + row_offset;
    let interesting_abs_col = interesting_rel_coords.1 + col_offset;

    let result = match part {
        Part::Part1 => middle_vertex.to_string(),
        Part::Part2 => format!("{interesting_abs_row},{interesting_abs_col}"),
    };
    println!("{result}");

    Ok(())
}
