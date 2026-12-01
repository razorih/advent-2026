use std::{collections::HashMap, io};

use advent_2026::read_input_from_env;

fn parse(input: &str) -> Vec<usize> {
    input.lines().filter_map(|line| line.parse().ok()).collect()
}

fn solve(nums: &[usize]) -> (usize, usize) {
    // track freqs in a map
    let mut counter: HashMap<usize, usize> = HashMap::new();
    for &num in nums {
        *counter.entry(num).or_insert(1) += 1;
    }

    // sort and take product of first three
    let mut sorted: Vec<_> = counter.into_iter().collect();
    sorted.sort_unstable_by_key(|(_, freq)| *freq);

    let most_common = sorted.iter().map(|(id, _)| id).rev().take(3).product();
    let least_common = sorted.iter().map(|(id, _)| id).take(3).product();

    (most_common, least_common)
}

fn main() -> io::Result<()> {
    let input = read_input_from_env()?;
    let nums = parse(&input);

    let (silver, gold) = solve(&nums);
    println!("silver: {}", silver);
    println!("gold: {}", gold);

    Ok(())
}
