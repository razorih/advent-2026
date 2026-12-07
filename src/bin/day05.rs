use std::{collections::HashSet, io};

use advent_2026::read_input_from_env;
use itertools::Itertools;

#[derive(Debug, Clone, Copy)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    ToOct,
    Backspace,
}

#[derive(Debug)]
struct Screen(usize);

impl Screen {
    fn new() -> Self {
        Self(0)
    }

    fn value(&self) -> usize {
        self.0
    }

    fn press(&mut self, button: Button) {
        let screen = &mut self.0;
        match button {
            Button::Append(num) => {
                if *screen == 0 {
                    *screen = num
                } else {
                    *screen *= 10;
                    *screen += num
                }
            }
            Button::Multiply(num) => *screen *= num,
            Button::Divide(num) => *screen /= num,
            // string based stuff
            Button::Replace(what, to) => {
                let what = char::from_digit(what as u32, 10).unwrap();
                let to = char::from_digit(to as u32, 10).unwrap();
                let stri = &*screen.to_string().replace(what, &to.to_string());
                *screen = stri.parse().unwrap();
            }
            Button::ToOct => {
                let oct = format!("{:o}", *screen);
                *screen = oct.parse().unwrap();
            }
            Button::Backspace => {
                let stri = &*screen.to_string();
                if stri.len() == 1 {
                    // would become empty
                    *screen = 0;
                } else {
                    *screen = stri[0..stri.len() - 1].parse().unwrap();
                }
            }
        }
    }
}

fn parse(input: &str) -> Vec<Button> {
    let mut out = Vec::new();

    let mut outer = input;
    loop {
        let Some((_, input)) = outer.split_once('[') else {
            return out; // no more opening brackets
        };

        let Some((btn, rest)) = input.split_once(']') else {
            panic!("missing closing bracket");
        };

        // update slice for next iter
        outer = rest;

        // button text parsing
        let parsed = match btn {
            "oct" => Button::ToOct,
            "bksp" => Button::Backspace,
            mul if mul.starts_with('*') => Button::Multiply(mul[1..].parse().unwrap()),
            div if div.starts_with('/') => Button::Divide(div[1..].parse().unwrap()),
            change if let Some((from, to)) = change.split_once("->") => {
                let from = from.parse().unwrap();
                let to = to.parse().unwrap();

                Button::Replace(from, to)
            }
            raw if let Ok(num) = raw.parse::<usize>() => Button::Append(num),
            _ => panic!("invalid button"),
        };

        out.push(parsed);
    }
}

fn count(buttons: &[Button], n: usize, reached: &mut HashSet<usize>) {
    // permutations with replacement
    let perms_with_replacement =
        itertools::repeat_n(buttons.into_iter(), n).multi_cartesian_product();

    for combo in perms_with_replacement {
        let mut screen = Screen::new();

        for &btn in combo {
            screen.press(btn);
        }

        reached.insert(screen.value());
    }
}

fn silver(buttons: &[Button]) -> usize {
    let mut reached: HashSet<usize> = HashSet::new();

    // dunno if button count < 3 actually matters?
    for n in 1..=3 {
        count(buttons, n, &mut reached);
    }

    // dbg!(reached.iter().sorted());
    reached.into_iter().sum()
}

fn main() -> io::Result<()> {
    let input = read_input_from_env()?;
    let buttons = parse(&input);

    println!("silver: {}", silver(&buttons));

    Ok(())
}
