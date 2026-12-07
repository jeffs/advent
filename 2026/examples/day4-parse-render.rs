use std::io::{self, Read};

use advent2026::day4;

fn main() {
    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .expect("reading input");
    let barcodes = day4::parse_input1(&input);
    for b in &barcodes {
        println!("{b}");
    }
}
