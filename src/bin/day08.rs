use std::io;

use advent_2026::read_input_from_env;

fn parse(input: &str) -> Option<(&str, usize, usize)> {
    let mut lines = input.lines();

    let (_, seed) = lines.next().and_then(|line| line.split_once(": "))?;
    let (_, start) = lines.next().and_then(|line| line.split_once(": "))?;
    let (_, length) = lines.next().and_then(|line| line.split_once(": "))?;

    let start = start.parse().ok()?;
    let length = length.parse().ok()?;

    Some((seed, start, length))
}

fn silver(seed: &str, start: usize, length: usize) -> String {
    // I love naive solutions

    let mut password = String::with_capacity(start + length);
    password.push_str(seed);

    let mut skips = 0;
    let mut count = 1;

    while password.len() <= start + length {
        let ext = password[skips..skips + count]
            .chars()
            .rev()
            .collect::<String>();

        password.push_str(&ext);

        skips += 1;
        count += 1;
    }

    // dbg!(password.capacity());

    password[start - 1..start + length - 1].to_string()
}

fn main() -> io::Result<()> {
    let input = read_input_from_env()?;

    let Some((seed, start, length)) = parse(&input) else {
        panic!("invalid input")
    };

    let silver = silver(seed, start, length);
    println!("silver: {}", silver);

    Ok(())
}
