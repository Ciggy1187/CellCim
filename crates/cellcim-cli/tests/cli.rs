//! Runs the real `cellcim` binary and checks its output and exit codes.

use std::ffi::OsStr;
use std::process::{Command, Output};

fn run<S: AsRef<OsStr>>(args: &[S]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cellcim"))
        .args(args)
        .output()
        .expect("the cellcim binary should start")
}

fn assert_success(output: &Output) -> String {
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty());
    String::from_utf8(output.stdout.clone()).expect("stdout should be UTF-8")
}

fn assert_usage_error(output: &Output, argument: &str) {
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr.clone()).expect("stderr should be UTF-8");
    assert!(
        stderr.contains(&format!("unexpected argument '{argument}'")),
        "stderr was: {stderr}"
    );
}

fn assert_rejects_unusable_files(command: &str) {
    // This crate's manifest is valid TOML but not an input file.
    for file in ["no-such-file.toml", "Cargo.toml"] {
        let output = run(&[command, file]);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        assert!(output.stderr.starts_with(b"error: "));
    }
}

#[test]
fn version_flags_print_version() {
    for flag in ["--version", "-V"] {
        let stdout = assert_success(&run(&[flag]));
        assert_eq!(stdout, format!("cellcim {}\n", env!("CARGO_PKG_VERSION")));
    }
}

#[test]
fn help_flags_and_no_arguments_print_help() {
    for args in [&["--help"][..], &["-h"], &[]] {
        let stdout = assert_success(&run(args));
        assert!(stdout.contains("Usage: cellcim"));
        assert!(stdout.contains("Simulation is not implemented yet"));
    }
}

#[test]
fn unknown_argument_is_a_usage_error() {
    assert_usage_error(&run(&["--bogus"]), "--bogus");
}

#[test]
fn extra_argument_is_a_usage_error() {
    assert_usage_error(&run(&["--version", "extra"]), "extra");
}

#[test]
fn check_describes_the_example_settings() {
    let example = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/example-settings.toml"
    );
    let stdout = assert_success(&run(&["check", example]));
    assert!(stdout.contains("Settings are valid."));
    assert!(stdout.contains("3600 seconds in 60 ticks of 60 seconds"));
}

#[test]
fn check_reports_unusable_settings() {
    assert_rejects_unusable_files("check");
}

#[test]
fn constants_reports_an_empty_catalog() {
    let stdout = assert_success(&run(&["constants", "tests/empty-constants.toml"]));
    assert!(stdout.starts_with("Constants: 0\n"));
}

#[test]
fn constants_reports_unusable_files() {
    assert_rejects_unusable_files("constants");
}

#[test]
fn commands_without_a_file_are_usage_errors() {
    for command in ["check", "constants"] {
        let output = run(&[command]);
        assert_eq!(output.status.code(), Some(2));
        let expected = format!("error: '{command}' needs a file");
        assert!(output.stderr.starts_with(expected.as_bytes()));
    }
}

#[cfg(unix)]
#[test]
fn non_utf8_argument_is_a_usage_error() {
    use std::os::unix::ffi::OsStrExt;

    assert_usage_error(&run(&[OsStr::from_bytes(b"bad\xff")]), "bad\u{fffd}");
}

#[cfg(windows)]
#[test]
fn non_unicode_argument_is_a_usage_error() {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;

    // 0xD800 is an unpaired surrogate, which is not valid Unicode.
    let output = run(&[OsString::from_wide(&[0xD800])]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
}
