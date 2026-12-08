use std::io::{self, Read};

use advent2026::day5::{self, summarize};

fn main() {
    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .expect("reading input");
    let buttons = day5::parse(&input).unwrap();
    let numbers = day5::solve_part1(&buttons);
    let answer = summarize(numbers);
    println!("{answer}");
    // 2871 is too low. { I misunderstood the problem. }
    //
    // 33134734631714349 is too high. { Was accidentally taking the union of
    // alternative button presses.}
}
