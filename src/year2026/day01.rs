use std::cmp::{Reverse, max};
use std::collections::{BinaryHeap, HashMap};
use std::io;
use std::iter::Map;

use crate::parse::{lines, parse_all};
use crate::part::Part;

#[derive(Debug)]
struct TopN<T, const N: usize> {
    values: BinaryHeap<Reverse<T>>,
}

impl<T: Copy, const N: usize> TopN<T, N> {
    fn new() -> Self {
        Self {
            values: BinaryHeap::with_capacity(N),
        }
    }
}

impl<T: Ord + Copy, const N: usize> TopN<T, N> {
    fn try_insert(&mut self, value: T) {
        if self.values.len() < N {
            self.values.push(Reverse(value));
            return;
        }

        if let Some(Reverse(current_min)) = self.values.pop() {
            self.values.push(Reverse(max(current_min, value)));
        }
    }
}

impl<T, const N: usize> IntoIterator for TopN<T, N> {
    type Item = T;
    type IntoIter = Map<
        <BinaryHeap<Reverse<T>> as IntoIterator>::IntoIter,
        fn(Reverse<T>) -> T,
    >;

    fn into_iter(self) -> Self::IntoIter {
        self.values.into_iter().map(|Reverse(value)| value)
    }
}

#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Debug)]
struct IDAndFrequency {
    frequency: u64,
    id: i64,
}

impl IDAndFrequency {
    fn new(entry: (i64, u64)) -> Self {
        Self {
            frequency: entry.1,
            id: entry.0,
        }
    }
}

fn part1(frequencies: HashMap<i64, u64>) -> i64 {
    get_top_3_product(
        frequencies.into_iter().map(IDAndFrequency::new),
        |id_and_freq: IDAndFrequency| id_and_freq.id,
    )
}

fn part2(frequencies: HashMap<i64, u64>) -> i64 {
    get_top_3_product(
        frequencies
            .into_iter()
            .map(IDAndFrequency::new)
            .map(Reverse),
        |rev_id_and_freq: Reverse<IDAndFrequency>| rev_id_and_freq.0.id,
    )
}

fn get_top_3_product<T: Ord + Copy>(
    candidates: impl Iterator<Item = T>,
    mapper: fn(T) -> i64,
) -> i64 {
    let mut top3 = TopN::<T, 3>::new();
    for candidate in candidates {
        top3.try_insert(candidate);
    }
    top3.into_iter().map(mapper).product()
}

pub fn run<R: io::Read>(
    part: Part,
    reader: io::BufReader<R>,
) -> io::Result<()> {
    let ids = parse_all::<_, i64>(lines(reader)?)?;

    let mut frequencies = HashMap::<i64, u64>::new();
    for id in ids {
        *frequencies.entry(id).or_insert(0) += 1;
    }

    let result = match part {
        Part::Part1 => part1(frequencies),
        Part::Part2 => part2(frequencies),
    };
    println!("{result}");

    Ok(())
}
