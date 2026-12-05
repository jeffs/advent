use std::io::{self, Read};

use advent2026::day3;

fn main() {
    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .expect("reading input");
    let forest = input.parse().unwrap();
    println!("{}", day3::solve_part1(&forest).len());
    println!("{}", day3::solve_part2(&forest).len());
    // 1557 is too high
    // 159 is too low
}
