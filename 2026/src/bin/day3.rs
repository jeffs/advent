use std::io::{Read, stdin};

use advent2026::day3;

fn main() {
    let mut input = String::new();
    stdin().read_to_string(&mut input).expect("reading input");
    println!("{}", day3::solve_part1(input.trim_end()));
}
