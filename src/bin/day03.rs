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
fn count_squares(grid: &Grid<Tile>, start: (usize, usize)) -> usize {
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

/// Given top-left and top-right corner of a square
/// find other corners and verify if they have trees
fn verify_rotated_square(
    grid: &Grid<Tile>,
    topleft: (usize, usize),
    topright: (usize, usize),
) -> bool {
    let (tl_col, tl_row) = topleft;
    let (tr_col, tr_row) = topright;

    assert_eq!(grid.at(tl_col, tl_row), Some(Tile::Tree));
    assert_eq!(grid.at(tr_col, tr_row), Some(Tile::Tree));

    // diffs between top-left and top-right corners
    let d_col = tr_col - tl_col;
    let d_row = tr_row - tl_row;

    // calculate coords for remaining corners
    // scuffed bounds checks lol

    // bottom-left, go "down" from top-left
    let Some(bl_col) = tl_col.checked_sub(d_row) else {
        return false;
    };
    let bl_row = tl_row + d_col;

    // bottom-right, go "down" from top-right
    let Some(br_col) = tr_col.checked_sub(d_row) else {
        return false;
    };
    let br_row = tr_row + d_col;

    if grid.at(bl_col, bl_row) == Some(Tile::Tree) && grid.at(br_col, br_row) == Some(Tile::Tree) {
        true
    } else {
        false
    }
}

fn count_rotated_squares(grid: &Grid<Tile>, point: (usize, usize)) -> usize {
    let (col, row) = point;
    if grid.at(col, row) != Some(Tile::Tree) {
        return 0;
    }

    let mut count = 0;

    // find all potential top-right corners below and right of this tile.
    // the corner has to be right of top-left corner, but not necessarily below
    // i.e. catch non-rotated squares, but not ones rotated 90 degs
    for right in 1..grid.width() - col {
        for below in 0..grid.height() - row {
            match grid.at(col + right, row + below) {
                Some(Tile::Tree) => {
                    if verify_rotated_square(grid, (col, row), (col + right, row + below)) {
                        count += 1;
                    }
                }
                _ => continue,
            }
        }
    }

    count
}

fn silver(grid: &Grid<Tile>) -> usize {
    let mut total = 0;
    for (point, _) in grid.iter_indexed() {
        total += count_squares(grid, point)
    }
    total
}

fn gold(grid: &Grid<Tile>) -> usize {
    let mut total = 0;
    for (point, _) in grid.iter_indexed() {
        total += count_rotated_squares(grid, point)
    }
    total
}

fn main() -> io::Result<()> {
    let input = read_input_from_env()?;
    let grid = Grid::new(
        &input,
        |chr, _| {
            if chr == '#' { Tile::Tree } else { Tile::Empty }
        },
    );

    println!("silver: {}", silver(&grid));
    println!("gold: {}", gold(&grid));

    Ok(())
}
