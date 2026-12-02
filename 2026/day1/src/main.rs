use std::collections::HashMap;

use advent_rust_lib::read::input;

#[derive(Debug, Clone, Copy)]
pub struct IdFrequency {
    pub id: u64,
    pub occurrences: u64,
}

fn main() {
    let ids = input()
        .map(|line| str::parse(&line).unwrap())
        .collect::<Vec<u64>>()
        .into_boxed_slice();

    let mut frequencies: Box<[IdFrequency]> = {
        let mut frequencies = HashMap::new();

        for id in ids {
            *frequencies.entry(id).or_insert(0) += 1;
        }

        frequencies
            .into_iter()
            .map(|(id, occurrences)| IdFrequency { id, occurrences })
            .collect()
    };

    frequencies.sort_unstable_by_key(|IdFrequency { occurrences, .. }| *occurrences);

    println!(
        "Part 1: {}",
        frequencies[frequencies.len() - 3..]
            .iter()
            .map(|IdFrequency { id, .. }| id)
            .product::<u64>()
    );

    println!(
        "Part 2: {}",
        frequencies[..3]
            .iter()
            .map(|IdFrequency { id, .. }| id)
            .product::<u64>()
    );
}
