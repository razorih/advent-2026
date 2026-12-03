use std::{io, path::Path};

mod grid;
pub use grid::Grid;

/// Reads puzzle input from environment.
pub fn read_input_from_env() -> io::Result<String> {
    let mut args = std::env::args();

    let executable_path = args.next();
    let input_path = args.next();

    let dayname = executable_path
        .as_ref()
        .and_then(|path| Path::new(path).file_prefix());

    let resolved = match (dayname, input_path) {
        // implied from executable name
        (Some(dayname), None) => Path::new("inputs/").join(dayname).with_extension("txt"),
        // special case: reading from standard input
        (_, Some(input)) if input == "-" => return io::read_to_string(io::stdin()),
        // normal file path
        (_, Some(input)) => input.into(),
        // otherwise surely not found
        _ => return Err(io::Error::from(io::ErrorKind::NotFound)),
    };

    std::fs::read_to_string(resolved)
}
