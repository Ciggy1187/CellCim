//! Command-line interface for CellCim.

use std::ffi::OsString;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use cellcim_engine::constants::Constants;
use cellcim_engine::settings::{RunSettings, SettingsError};

const HELP: &str = "\
CellCim: cell simulations based on simulated versions of real DNA sequences

Simulation is not implemented yet. This program can only check input files.

Usage: cellcim [OPTION]
       cellcim check <FILE>
       cellcim constants <FILE>

Commands:
  check <FILE>      Check a run settings file and print what it describes
  constants <FILE>  Check a constants file and list values that are missing or unchecked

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
    Check(PathBuf),
    Constants(PathBuf),
}

/// Why the arguments were not accepted.
#[derive(Debug, PartialEq, Eq)]
enum UsageError {
    Unexpected(OsString),
    MissingFile(&'static str),
}

impl std::fmt::Display for UsageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unexpected(arg) => write!(f, "unexpected argument '{}'", arg.to_string_lossy()),
            Self::MissingFile(command) => write!(f, "'{command}' needs a file"),
        }
    }
}

/// Parses the arguments after the program name. At most one option or command is allowed.
fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Command, UsageError> {
    let mut args = args.into_iter();
    let Some(first) = args.next() else {
        return Ok(Command::Help);
    };
    let command = match first.to_str() {
        Some("-h" | "--help") => Command::Help,
        Some("-V" | "--version") => Command::Version,
        Some("check") => {
            Command::Check(args.next().ok_or(UsageError::MissingFile("check"))?.into())
        }
        Some("constants") => Command::Constants(
            args.next()
                .ok_or(UsageError::MissingFile("constants"))?
                .into(),
        ),
        _ => return Err(UsageError::Unexpected(first)),
    };
    match args.next() {
        Some(extra) => Err(UsageError::Unexpected(extra)),
        None => Ok(command),
    }
}

fn check(path: &Path) -> Result<String, SettingsError> {
    let settings = RunSettings::load(path)?;
    Ok(format!(
        "Settings are valid.\n\
         Seed: {}\n\
         Duration: {} seconds in {} ticks of {} seconds\n\
         Checkpoint: every {} ticks\n",
        settings.seed(),
        settings.duration_seconds(),
        settings.total_ticks(),
        settings.tick_seconds(),
        settings.checkpoint_every_ticks(),
    ))
}

fn failure(error: &dyn std::error::Error) -> ExitCode {
    // Nothing useful can be done if stderr is closed; the exit code still reports it.
    let _ = writeln!(io::stderr(), "error: {error}");
    ExitCode::FAILURE
}

fn main() -> ExitCode {
    // `args_os` rather than `args`, which panics on arguments that are not valid Unicode.
    let output = match parse(std::env::args_os().skip(1)) {
        Ok(Command::Help) => HELP.to_owned(),
        Ok(Command::Version) => format!("cellcim {}\n", cellcim_engine::VERSION),
        Ok(Command::Check(path)) => match check(&path) {
            Ok(summary) => summary,
            Err(error) => return failure(&error),
        },
        Ok(Command::Constants(path)) => match Constants::load(&path) {
            Ok(constants) => constants.report().to_string(),
            Err(error) => return failure(&error),
        },
        Err(error) => {
            let _ = writeln!(
                io::stderr(),
                "error: {error}\nRun 'cellcim --help' for usage."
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
