use std::{collections::HashMap, io};

use advent_2026::read_input_from_env;

fn parse(input: &str) -> Vec<usize> {
    input.lines().filter_map(|line| line.parse().ok()).collect()
}

fn solve<const GOLD: bool>(nums: &[usize]) -> usize {
    // track freqs in a map
    let mut counter: HashMap<usize, usize> = HashMap::new();
    for &num in nums {
        counter.entry(num).and_modify(|cnt| *cnt += 1).or_insert(1);
    }

    // sort and take product of first three
    let mut sorted: Vec<_> = counter.into_iter().collect();
    sorted.sort_unstable_by_key(|(_, freq)| *freq);

    if GOLD {
        // smallest 3
        sorted.into_iter().map(|(id, _)| id).take(3).product()
    } else {
        // largest 3
        sorted.into_iter().map(|(id, _)| id).rev().take(3).product()
    }
}

fn main() -> io::Result<()> {
    let input = read_input_from_env()?;
    let nums = parse(&input);

    println!("silver: {}", solve::<false>(&nums));
    println!("gold: {}", solve::<true>(&nums));

    Ok(())
}
