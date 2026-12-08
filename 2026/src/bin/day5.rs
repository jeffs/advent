use std::io::{self, Read};

use advent2026::day5::{self, summarize};

fn main() {
    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .expect("reading input");
    let buttons = day5::parse(&input).unwrap();
    println!("{}", summarize(day5::solve_part1(&buttons)));
    // 2871 is too low. { I misunderstood the problem. }
    //
    // 33134734631714349 is too high. { Was accidentally taking the union of
    // alternative button presses.}

    println!("{}", summarize(day5::solve_part2(&buttons)));
    // 38501760 is "not the right answer." { It was the right answer. I had
    // pasted it into the input box, and apparently got a stray newline that's
    // not visible in the browser, but that confused AoC. }
}
