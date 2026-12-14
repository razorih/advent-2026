use std::{io, str::FromStr};

use advent_2026::read_input_from_env;

/// Condition expression
#[derive(Debug)]
enum Cond {
    LessThan(isize),
    GreaterThan(isize),
}

impl FromStr for Cond {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // parse "acc < 9999" like
        let num = s[6..].parse().map_err(|_| "invalid cond number")?;
        match s.chars().nth(4) {
            Some('<') => Ok(Self::LessThan(num)),
            Some('>') => Ok(Self::GreaterThan(num)),
            _ => return Err("invalid operand"),
        }
    }
}

/// Operation
#[derive(Debug)]
enum Op {
    /// acc + X
    Add(isize),
    /// X - acc
    Sub(isize),
}

impl FromStr for Op {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // s is "acc + X" or "X - acc"
        if let Some(i) = s.find("acc + ") {
            Ok(Self::Add(s[i + 6..].parse().unwrap()))
        } else if let Some(i) = s.find(" - acc") {
            Ok(Self::Sub(s[..i].parse().unwrap()))
        } else {
            Err("invalid op")
        }
    }
}

/// Instruction line
#[derive(Debug)]
struct Instr {
    op: Op,
    cond: Option<Cond>,
}

fn parse(input: &str) -> Vec<Instr> {
    let mut out = Vec::new();

    for line in input.lines() {
        let Some(instruction) = line.strip_prefix("acc = ") else {
            continue;
        };

        if let Some((instruction, condition)) = instruction.split_once(" if ") {
            let cond: Cond = condition.parse().expect("invalid condition");
            let op: Op = instruction.parse().expect("invalid instruction");

            out.push(Instr {
                op,
                cond: Some(cond),
            });
        } else {
            let op: Op = instruction.parse().expect("invalid instruction");

            out.push(Instr { op, cond: None });
        }
    }

    out
}

fn silver(instructions: &[Instr], init: isize) -> isize {
    let mut acc = init;

    for instr in instructions {
        let is_ok = match instr.cond {
            Some(Cond::GreaterThan(what)) => acc > what,
            Some(Cond::LessThan(what)) => acc < what,
            None => true,
        };

        if !is_ok {
            continue;
        }

        match instr.op {
            Op::Add(num) => acc = acc + num,
            Op::Sub(num) => acc = num - acc,
        }
    }

    acc
}

fn main() -> io::Result<()> {
    let input = read_input_from_env()?;
    let instructions = parse(&input);

    println!("silver: {}", silver(&instructions, 2026));

    Ok(())
}
