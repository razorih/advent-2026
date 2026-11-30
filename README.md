# Advent of Code 2026

## Structure
Puzzles can be found inside `/src/bin/`.

`/src/lib.rs` contains shared functionalities like input reading, etc.

## Running
Each puzzle is a separate binary with name `dayXX` where `XX` is a day of the month. There are three options regarding reading puzzle inputs:

```sh
# implied from executable name:
# looks for inputs/day01.txt relative to current directory
cargo run --bin day01

# normal file path
cargo run --bin day04 /my/input/somewhere.txt

# read from standard input
cargo run --bin day05 -
```

Same applies for built executables.
