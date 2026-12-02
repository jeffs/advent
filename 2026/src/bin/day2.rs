use std::io::{Read, stdin};

use advent2026::day2;

fn main() {
    let mut input = String::new();
    stdin().read_to_string(&mut input).expect("reading input");
    let input = input.trim_end();
    let input = day2::parse(input).expect("parsing input");
    println!("{}", day2::solve_part1(&input));

    let day2::Part2Output { colors, distance } = day2::solve_part2(&input);
    println!("{distance} = {}", day2::render(&colors));
}
