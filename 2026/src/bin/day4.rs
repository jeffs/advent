use std::io::{self, Read};

use advent2026::day4::{self, summarize};

fn main() {
    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .expect("reading input");
    let barcodes = day4::parse_input1(&input);
    let instructions = day4::solve_part1(&barcodes);
    let answer = summarize(&instructions);
    println!("{answer}");
    // 3948 is too low. { I printed len, rather than sum of lengths. }

    let barcode = day4::parse_input2(&input);
    let instructions = day4::solve_part2(&barcode);
    let answer = instructions.len();
    println!("{answer}");
}
