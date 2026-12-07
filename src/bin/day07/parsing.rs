#[derive(Debug)]
pub struct Abs {
    pub node: String,
    pub x: isize,
    pub y: isize,
}

#[derive(Debug)]
pub struct Rel {
    pub node: String,
    pub of: String,
    pub dx: isize,
    pub dy: isize,
}

#[derive(Debug)]
pub struct Mid {
    pub node: String,
    pub first: String,
    pub second: String,
}

/// Raw parsed instructions
#[derive(Debug)]
pub enum Instr {
    /// Absolute location
    Abs(Abs),
    /// Location relative to someplace
    Rel(Rel),
    /// Midpoint between two nodes
    Mid(Mid),
}

impl Instr {
    pub fn name(&self) -> &str {
        match self {
            Instr::Abs(abs) => &abs.node,
            Instr::Rel(rel) => &rel.node,
            Instr::Mid(mid) => &mid.node,
        }
    }
}

pub fn parse_abs<'a>(mut iter: impl Iterator<Item = &'a str>) -> (isize, isize) {
    let rem = iter.next().expect("no abs coord");
    let (x, y) = rem.split_once(',').unwrap();

    (x.parse().unwrap(), y.parse().unwrap())
}

pub fn parse_between<'a>(mut iter: impl Iterator<Item = &'a str>) -> (String, String) {
    let first = iter.next().unwrap().to_string();
    iter.next(); // Eat "and"
    let second = iter.next().unwrap().to_string();

    (first, second)
}

pub fn parse_rel<'a>(
    coord: &'a str,
    mut iter: impl Iterator<Item = &'a str>,
) -> (String, isize, isize) {
    let (dx, dy) = coord.split_once(',').unwrap();
    let dx = dx.parse().unwrap();
    let dy = dy.parse().unwrap();

    iter.next(); // eat "from"
    let of = iter.next().unwrap().to_string();

    (of, dx, dy)
}

pub fn parse(input: &str) -> Vec<Instr> {
    let mut out = Vec::new();

    for line in input.lines() {
        // welcome to advent of parsing

        let mut splitter = line.split(' ');

        let node = splitter.next().expect("no location name").to_string();
        splitter.next(); // eat "is"

        let instr = match splitter.next() {
            Some("at") => {
                let (x, y) = parse_abs(splitter);
                Instr::Abs(Abs { node, x, y })
            }
            Some("between") => {
                let (first, second) = parse_between(splitter);

                Instr::Mid(Mid {
                    node,
                    first,
                    second,
                })
            }

            Some(coord) => {
                let (of, dx, dy) = parse_rel(coord, splitter);

                Instr::Rel(Rel { node, of, dx, dy })
            }
            None => panic!("line ended :("),
        };

        out.push(instr);
    }

    out
}
