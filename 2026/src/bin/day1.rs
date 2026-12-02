use std::io::{self, Read};

use advent2026::day1;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;
    let input = day1::parse(&input)?;
    let answer = day1::solve(&input)?;
    let answer = day1::render(answer);
    println!("{answer}");
    Ok(())
}
