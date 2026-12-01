use std::{fs, path::PathBuf};

use crate::day_1::*;

mod day_1;

fn main() {
    let repo_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

    let mut day_1_input_path = repo_path.clone();
    day_1_input_path.push("src/day_1_input.txt");

    let day_1_input = fs::read_to_string(day_1_input_path).expect("Day 1 input file is readable");

    let mut day_1_list = vec![];
    day_1_list = day_1_input
        .lines()
        .map(|l| l.parse().expect("A usize per line"))
        .collect();

    let day_1_part_1 = get_most_commons(&day_1_list, 3);
    println!("Day 1 Part 1: {}", day_1_part_1);
    let day_1_part_2 = get_least_commons(&day_1_list, 3);
    println!("Day 1 Part 2: {}", day_1_part_2);
}
