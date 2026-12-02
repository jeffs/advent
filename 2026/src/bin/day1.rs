use std::io::{self, Read};

use advent2026::day1;

fn render(day1::Output { ids, product }: &day1::Output) -> String {
    format!(
        "{product} = {}",
        ids.iter()
            .map(i32::to_string)
            .collect::<Vec<_>>()
            .join(" * ")
    )
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;
    let input = day1::parse(&input)?;
    println!("{}", render(&day1::solve_part1(&input)?));
    println!("{}", render(&day1::solve_part2(&input)?));
    Ok(())
}
