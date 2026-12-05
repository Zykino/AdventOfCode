#![feature(binary_heap_into_iter_sorted)]

use std::{fs, path::PathBuf};

mod day_1;
mod day_2;

fn main() {
    let repo_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")); // TODO: Get from cli args, and default to this.

    let mut day_1_input_path = repo_path.clone();
    day_1_input_path.push("src/day_1_input.txt");
    let day_1_input = fs::read_to_string(day_1_input_path).expect("Day 1 input file is readable");
    d1(day_1_input);

    let mut day_2_input_path = repo_path.clone();
    day_2_input_path.push("src/day_2/day_2_input.txt");
    let day_2_input = fs::read_to_string(day_2_input_path).expect("Day 2 input file is readable");
    d2(day_2_input);
}

fn d1(input: String) {
    use crate::day_1::*;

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

fn d2(input: String) {
    use crate::day_2::*;

    let part_1 = follow_program(&input);
    println!("Day 2 Part 1: {}", part_1);
    let part_2 = follow_program(&reorder_program_max_distance(&input));
    println!("Day 2 Part 2: {}", part_2);
}
