use std::{collections::HashMap, env, error::Error, fs};

fn main() -> Result<(), Box<dyn Error>> {
    let input_path = env::args().nth(1).ok_or("missing input path arg")?;
    let input = fs::read_to_string(&input_path)?;
    let mut counters = HashMap::new();

    for s in input.split_whitespace() {
        let id = s.parse::<u32>()?;
        counters
            .entry(id)
            .and_modify(|counter| *counter += 1)
            .or_insert(1);
    }

    let mut sorted = counters.iter().collect::<Vec<_>>();
    sorted.sort_by_key(|(_, counter)| *counter);

    let result: u32 = sorted.iter().rev().take(3).map(|(id, _)| **id).product();

    println!("Part 1: {}", result);

    let result2: u32 = sorted.iter().take(3).map(|(id, _)| **id).product();

    println!("Part 2: {}", result2);

    Ok(())
}
