use std::{
    collections::{HashSet, VecDeque},
    fmt::{Display, Write},
    io,
};

use advent_2026::{Grid, read_input_from_env};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let chr = match self {
            Tile::Path => '·',
            Tile::Crystal => '█',
            Tile::Robot => 'R',
            Tile::Shelter => 'S',
        };

        f.write_char(chr)
    }
}

fn parse(input: &str) -> Vec<Grid<Tile>> {
    input
        .replace("\r\n", "\n") // thanks windows
        .split("\n\n")
        .map(|grid| {
            Grid::new(grid, |chr, _| match chr {
                '.' => Tile::Path,
                '#' => Tile::Crystal,
                '@' => Tile::Robot,
                'S' => Tile::Shelter,
                _ => panic!("invalid grid char"),
            })
        })
        .collect()
}

fn find_full_vertical_walls(grid: &Grid<Tile>) -> impl Iterator<Item = usize> {
    (0..grid.width())
        .into_iter()
        .filter(|&col| grid.iter_col(col).all(|tile| tile == Tile::Crystal))
}

fn solve_single_dijkstra(grid: &Grid<Tile>) -> Option<usize> {
    const DIRS: [(isize, isize); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

    let start = grid
        .find_one_pos_by(|tile| tile == Tile::Robot)
        .expect("grid doesn't contain a robot");
    let end = grid
        .find_one_pos_by(|tile| tile == Tile::Shelter)
        .expect("grid doesn't contain a shelter");

    // Basic uniform-cost search
    // Bidirectional Dijkstra would be more efficient since we know both start & end, but whatever

    // frontier of discovered coords and cost to reach them from start
    let mut frontier: VecDeque<((usize, usize), usize)> = VecDeque::new();
    let mut visited: HashSet<(usize, usize)> = HashSet::new();

    frontier.push_back((start, 0));

    while let Some((current, cost)) = frontier.pop_front() {
        if current == end {
            return Some(cost);
        }

        visited.insert(current);

        for (dc, dr) in DIRS {
            let Some(discovered) = Option::zip(
                current.0.checked_add_signed(dc),
                current.1.checked_add_signed(dr),
            ) else {
                continue;
            };

            if grid.at(discovered.0, discovered.1) != Some(Tile::Crystal)
                && !visited.contains(&discovered)
            {
                frontier.push_back((discovered, cost + 1));
            }
        }
    }

    // graph exhausted, no path
    None
}

fn solve_grid(grid: &Grid<Tile>) -> usize {
    let mut total = 0;

    // single grid seems to contain multiple subgrids,
    // find those and solve separately
    let wall_indices = find_full_vertical_walls(grid).collect::<Vec<_>>();
    for [wall_start, wall_end] in wall_indices.array_windows() {
        let subgrid = grid.clone_subgrid(wall_start..=wall_end, ..);

        let Some(cost) = solve_single_dijkstra(&subgrid) else {
            panic!("grid has no solveable paths");
        };
        total += cost;
    }

    total
}

fn main() -> io::Result<()> {
    let input = read_input_from_env()?;
    let grids = parse(&input);

    let silver: usize = grids.iter().map(solve_grid).product();
    println!("silver: {}", silver);

    Ok(())
}
