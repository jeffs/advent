use std::io::{self, Read};

use advent2026::day1;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;
    let input = day1::parse(&input)?;
    println!("{}", day1::render(day1::solve_part1(&input)?));
    println!("{}", day1::render(day1::solve_part2(&input)?));
    Ok(())
}
