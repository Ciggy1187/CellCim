//! Command-line interface for CellCim.

use std::ffi::OsString;
use std::io::{self, Write};
use std::process::ExitCode;

const HELP: &str = "\
CellCim: cell simulations based on simulated versions of real DNA sequences

Simulation is not implemented yet. This program can only print its help and version.

Usage: cellcim [OPTION]

Options:
  -h, --help     Print this help
  -V, --version  Print the version
";

/// Exit code for incorrect command-line usage.
const USAGE_ERROR: u8 = 2;

#[derive(Debug, PartialEq, Eq)]
enum Command {
    Help,
    Version,
}

/// Parses the arguments after the program name.
///
/// Returns the first argument that is not accepted as the error. At most one option is allowed.
fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Command, OsString> {
    let mut args = args.into_iter();
    let Some(first) = args.next() else {
        return Ok(Command::Help);
    };
    let command = match first.to_str() {
        Some("-h" | "--help") => Command::Help,
        Some("-V" | "--version") => Command::Version,
        _ => return Err(first),
    };
    match args.next() {
        Some(extra) => Err(extra),
        None => Ok(command),
    }
}

fn main() -> ExitCode {
    // `args_os` rather than `args`, which panics on arguments that are not valid Unicode.
    let output = match parse(std::env::args_os().skip(1)) {
        Ok(Command::Help) => HELP.to_owned(),
        Ok(Command::Version) => format!("cellcim {}\n", cellcim_engine::VERSION),
        Err(arg) => {
            // Nothing useful can be done if stderr is closed; the exit code still reports it.
            let _ = writeln!(
                io::stderr(),
                "error: unexpected argument '{}'\nRun 'cellcim --help' for usage.",
                arg.to_string_lossy()
            );
            return ExitCode::from(USAGE_ERROR);
        }
    };
    // Written explicitly because `print!` panics if stdout is closed.
    match io::stdout().write_all(output.as_bytes()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}
