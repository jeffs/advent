use std::io::{Read, stdin};

use advent2026::{color::Display, day2, prelude::*};

fn main() {
    let mut input = String::new();
    stdin().read_to_string(&mut input).expect("reading input");

    let input = input.parse_colors().expect("parsing input");
    println!("{}", day2::solve_part1(&input));

    let day2::Part2Output { colors, distance } = day2::solve_part2(&input);
    println!("{distance} = {}", colors.display());
}
