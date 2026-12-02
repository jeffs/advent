use std::io::{self, Read};

use advent2026::day2;

fn main() {
    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .expect("reading input");
    let input = input.trim_end();
    println!("{}", day2::solve_part1(input).expect("solving part 1"));
}
