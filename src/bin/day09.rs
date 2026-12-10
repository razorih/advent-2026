use std::{
    fmt::{Display, Write},
    io,
};

use advent_2026::{Grid, read_input_from_env};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Trace {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    DownRight,
    DownLeft,
    UpRight,
    UpLeft,
}

impl Trace {
    /// How much would it cost to print this trace at specified location
    fn cost_at(&self, col: usize, row: usize) -> usize {
        // hmmmm, prime numbers
        let base = match self {
            Trace::Vertical => 2,
            Trace::Horizontal => 3,
            Trace::DownRight => 5,
            Trace::DownLeft => 7,
            Trace::UpRight => 11,
            Trace::UpLeft => 13,
            _ => return 0, // unprintable?
        };
        let position_factor = 1 + row + 1000 * col;

        base * position_factor
    }
}

impl TryFrom<char> for Trace {
    type Error = &'static str;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Trace::Obstruction),
            '.' => Ok(Trace::Damaged),
            '|' => Ok(Trace::Vertical),
            '-' => Ok(Trace::Horizontal),
            'F' => Ok(Trace::DownRight),
            '7' => Ok(Trace::DownLeft),
            'L' => Ok(Trace::UpRight),
            'J' => Ok(Trace::UpLeft),
            _ => Err("invalid char"),
        }
    }
}

impl Display for Trace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let chr = match self {
            Trace::Obstruction => '░',
            Trace::Damaged => '·',
            Trace::Vertical => '│',
            Trace::Horizontal => '-',
            Trace::DownRight => '╭',
            Trace::DownLeft => '╮',
            Trace::UpRight => '╰',
            Trace::UpLeft => '╯',
        };

        f.write_char(chr)
    }
}

fn board_cost(board: &Grid<Trace>) -> usize {
    board
        .iter_indexed()
        .map(|((col, row), trace)| trace.cost_at(col, row))
        .sum()
}

fn check_open(
    grid: &Grid<Trace>,
    col: usize,
    row: usize,
    also_damaged: bool,
) -> (bool, bool, bool, bool) {
    // holy jank
    if also_damaged {
        let up_open = row != 0
            && matches!(
                grid.at(col, row - 1),
                Some(Trace::DownLeft)
                    | Some(Trace::DownRight)
                    | Some(Trace::Vertical)
                    | Some(Trace::Damaged)
            );

        let down_open = matches!(
            grid.at(col, row + 1),
            Some(Trace::UpLeft)
                | Some(Trace::UpRight)
                | Some(Trace::Vertical)
                | Some(Trace::Damaged)
        );

        let left_open = col != 0
            && matches!(
                grid.at(col - 1, row),
                Some(Trace::UpRight)
                    | Some(Trace::DownRight)
                    | Some(Trace::Horizontal)
                    | Some(Trace::Damaged)
            );

        let right_open = matches!(
            grid.at(col + 1, row),
            Some(Trace::UpLeft)
                | Some(Trace::DownLeft)
                | Some(Trace::Horizontal)
                | Some(Trace::Damaged)
        );

        (up_open, down_open, left_open, right_open)
    } else {
        let up_open = row != 0
            && matches!(
                grid.at(col, row - 1),
                Some(Trace::DownLeft) | Some(Trace::DownRight) | Some(Trace::Vertical)
            );

        let down_open = matches!(
            grid.at(col, row + 1),
            Some(Trace::UpLeft) | Some(Trace::UpRight) | Some(Trace::Vertical)
        );

        let left_open = col != 0
            && matches!(
                grid.at(col - 1, row),
                Some(Trace::UpRight) | Some(Trace::DownRight) | Some(Trace::Horizontal)
            );

        let right_open = matches!(
            grid.at(col + 1, row),
            Some(Trace::UpLeft) | Some(Trace::DownLeft) | Some(Trace::Horizontal)
        );

        (up_open, down_open, left_open, right_open)
    }
}

/// Runs one repair iteration on given grids.
///
/// Returns number of changes made.
/// Assumes that left and right have exactly the same content.
fn try_repair(left: &mut Grid<Trace>, right: &mut Grid<Trace>) -> usize {
    let mut mods = 0;

    for ((col, row), trace) in right.iter_indexed_mut() {
        if *trace != Trace::Damaged {
            continue;
        }

        // try to find right trace two times:
        //   1. eagerly connect two open traces
        //   2. also take damaged traces into account

        for with_damaged in [false, true] {
            let (up_open, down_open, left_open, right_open) =
                check_open(left, col, row, with_damaged);
            let repair: Option<Trace> = match (up_open, down_open, left_open, right_open) {
                (true, true, false, false) => Some(Trace::Vertical),
                (true, false, true, false) => Some(Trace::UpLeft),
                (true, false, false, true) => Some(Trace::UpRight),
                (false, true, true, false) => Some(Trace::DownLeft),
                (false, true, false, true) => Some(Trace::DownRight),
                (false, false, true, true) => Some(Trace::Horizontal),
                _ => None,
            };

            if let Some(repair) = repair {
                mods += 1;
                *trace = repair;
                continue;
            }
        }
    }

    mods
}

fn silver(original: &Grid<Trace>) -> Grid<Trace> {
    let mut left = original.clone();
    let mut right = original.clone();

    // iteratively repair the grid until there's no clear choices
    while try_repair(&mut left, &mut right) != 0 {
        left = right.clone();
    }

    right
}

fn main() -> io::Result<()> {
    let input = read_input_from_env()?;

    let grid = Grid::new(&input, |chr, _| Trace::try_from(chr).unwrap());

    let repaired = silver(&grid);
    // println!("{}", repaired);
    println!("silver: {}", board_cost(&repaired));

    Ok(())
}
