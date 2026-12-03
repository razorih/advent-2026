use std::{
    fmt::{Display, Write},
    io,
};

use advent_2026::{Grid, read_input_from_env};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Tree,
    Empty,
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Tile::Tree => f.write_char('#'),
            Tile::Empty => f.write_char('.'),
        }
    }
}

/// Count how many squares can be found from given point
fn count_squares_from(grid: &Grid<Tile>, start: (usize, usize)) -> usize {
    let (col, row) = start;
    if grid.at(col, row) != Some(Tile::Tree) {
        return 0;
    }

    // we are at a tree now

    // expand search until we go out of bounds
    let mut found = 0;
    for expansion in 1.. {
        match grid.at(col + expansion, row + expansion) {
            Some(Tile::Tree) => {
                // check corners axial to starting point
                if grid.at(col, row + expansion) == Some(Tile::Tree)
                    && grid.at(col + expansion, row) == Some(Tile::Tree)
                {
                    // println!(
                    //     "square {:?} -> {:?}",
                    //     (col, row),
                    //     (col + expansion, row + expansion)
                    // );
                    found += 1;
                } else {
                    continue;
                }
            }
            Some(Tile::Empty) => continue,
            None => break, // out of bounds
        }
    }

    found
}

fn silver(grid: &Grid<Tile>) -> usize {
    let mut total = 0;
    for (point, _) in grid.iter_indexed() {
        total += count_squares_from(grid, point)
    }
    total
}

fn main() -> io::Result<()> {
    let input = read_input_from_env()?;
    let grid = Grid::new(&input.trim(), |chr, _| {
        if chr == '#' { Tile::Tree } else { Tile::Empty }
    });

    println!("silver: {}", silver(&grid));

    Ok(())
}
