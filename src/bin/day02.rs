use std::io;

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

fn main() -> io::Result<()> {
    let input = read_input_from_env()?;

    // only one line in real case, but loop for easy testings
    for puzzle in input.lines() {
        let silver = silver(puzzle.trim());
        println!("silver: {}", silver);
    }

    Ok(())
}
