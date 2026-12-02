#![feature(binary_heap_into_iter_sorted)]

use std::{fs, path::PathBuf};

use crate::day_1::*;

mod day_1;

fn main() {
    let repo_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")); // TODO: Get from cli args, and default to this.

    let mut day_1_input_path = repo_path.clone();
    day_1_input_path.push("src/day_1_input.txt");
    let day_1_input = fs::read_to_string(day_1_input_path).expect("Day 1 input file is readable");
    d1(day_1_input);
}

fn d1(input: String) {
    let mut list = vec![];
    list = input
        .lines()
        .map(|l| l.parse().expect("A usize per line"))
        .collect();

    let part_1 = get_most_commons(&list, 3);
    println!("Day 1 Part 1: {}", part_1);
    let part_2 = get_least_commons(&list, 3);
    println!("Day 1 Part 2: {}", part_2);
}
