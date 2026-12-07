use std::io;

use advent_2026::read_input_from_env;

mod parsing;
use crate::parsing::{Instr, parse};

/// Recursively resolve instruction's coord
fn resolve(instr: &Instr, all: &[Instr]) -> (isize, isize) {
    match instr {
        Instr::Abs(abs) => (abs.x, abs.y),
        Instr::Rel(rel) => {
            let next = all
                .into_iter()
                .find(|node| node.name() == &rel.of)
                .expect("no instr with given node name");

            let (x, y) = resolve(next, all);

            (x + rel.dx, y + rel.dy)
        }
        Instr::Mid(mid) => {
            let a = all
                .into_iter()
                .find(|node| node.name() == &mid.first)
                .unwrap();
            let b = all
                .into_iter()
                .find(|node| node.name() == &mid.second)
                .unwrap();

            let (ax, ay) = resolve(a, all);
            let (bx, by) = resolve(b, all);

            (ax.midpoint(bx), ay.midpoint(by))
        }
    }
}

fn silver(instr: &[Instr]) -> (isize, isize) {
    let start = instr
        .into_iter()
        .find(|&node| node.name() == "SHOVEL")
        .unwrap();

    resolve(start, instr)
}

fn main() -> io::Result<()> {
    let input = read_input_from_env()?;
    let instr: Vec<Instr> = parse(&input);

    let silver = silver(&instr);
    println!("silver: {},{}", silver.0, silver.1);

    Ok(())
}
