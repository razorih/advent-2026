use std::{cmp::Ordering, io};

use advent_2026::read_input_from_env;

/// Waypoints and robot state
struct Waypoints {
    tape: &'static [char],
    cursor: usize,
}

impl Waypoints {
    fn new() -> Self {
        let tape = &['r', 'o', 'y', 'g', 'b', 'v'];
        Self { tape, cursor: 0 }
    }

    fn walk_until(&mut self, dest: char) -> usize {
        let mut steps = 0;
        loop {
            let curr = self.tape[self.cursor];

            if curr == dest {
                if steps == 0 {
                    return 6; // full cycle
                } else {
                    return steps;
                }
            }

            steps += 1;
            self.cursor = (self.cursor + 1) % self.tape.len();
        }
    }
}

fn silver(input: &str) -> usize {
    let mut total_walked = 0;
    let mut waypoints = Waypoints::new();

    for char in input.chars() {
        total_walked += waypoints.walk_until(char);
    }

    total_walked
}

/// Calculate "distance" between two characters on the tape
fn dist(a: char, b: char) -> usize {
    let tape = &['r', 'o', 'y', 'g', 'b', 'v'];
    let start_i = tape
        .iter()
        .position(|&c| c == a)
        .expect("no such char on tape");

    let end_i = tape
        .iter()
        .position(|&c| c == b)
        .expect("no such char on tape");

    match end_i.cmp(&start_i) {
        Ordering::Less => 6 - start_i + end_i, // wrap around
        Ordering::Equal => 6,                  // full cycle
        Ordering::Greater => end_i - start_i,  // normal
    }
}

fn best_replacement_index(curr: char, slice: &[char]) -> usize {
    let mut best_score = 0;
    let mut best_i = 0;

    for (i, &chr) in slice.into_iter().enumerate() {
        let score = dist(curr, chr);
        if score == 6 {
            return i; // can't be better
        }

        if score > best_score {
            best_score = score;
            best_i = i
        }
    }

    best_i
}

fn gold(input: &str) -> usize {
    let mut input: Vec<char> = input.chars().collect();

    // apparently 'r' should be hardcoded here first?
    let first_r_i = input
        .iter()
        .position(|&c| c == 'r')
        .expect("no 'r' in the input");
    input.swap(0, first_r_i);

    // the rest
    for curr_i in 0..input.len() - 1 {
        let curr = input[curr_i];
        // account for the fact that we sliced the array so indexing is kinda whack
        let best_i = best_replacement_index(curr, &input[curr_i + 1..]) + (curr_i + 1);

        // we consider what the _next_ best instruction should be based on current one, thus +1 here
        input.swap(curr_i + 1, best_i);
    }

    // println!("final order: {:?}", input);

    // fall back to silver solver
    let back = String::from_iter(input.into_iter());
    silver(&back)
}

fn main() -> io::Result<()> {
    let input = read_input_from_env()?;

    // only one line in real case, but loop for easy testings
    for puzzle in input.lines() {
        let puzzle = puzzle.trim();

        let silver = silver(puzzle);
        let gold = gold(puzzle);

        println!("silver: {}", silver);
        println!("gold: {}", gold);
    }

    Ok(())
}
