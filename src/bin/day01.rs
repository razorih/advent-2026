use std::{collections::HashMap, io};

use advent_2026::read_input_from_env;

fn parse(input: &str) -> Vec<usize> {
    input.lines().filter_map(|line| line.parse().ok()).collect()
}

fn silver(nums: &[usize]) -> usize {
    // track freqs in a map
    let mut counter: HashMap<usize, usize> = HashMap::new();
    for &num in nums {
        counter.entry(num).and_modify(|cnt| *cnt += 1).or_insert(1);
    }

    // sort and take product of first three
    let mut sorted: Vec<_> = counter.into_iter().collect();
    sorted.sort_unstable_by_key(|(_, freq)| *freq);

    sorted.into_iter().map(|(id, _)| id).rev().take(3).product()
}

fn main() -> io::Result<()> {
    let input = read_input_from_env()?;
    let nums = parse(&input);

    println!("silver: {}", silver(&nums));

    Ok(())
}
