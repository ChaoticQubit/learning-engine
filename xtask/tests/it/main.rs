use std::process::{Command as Process, Output};

use xtask::{Command, CommandError};

fn xtask(args: &[&str]) -> Output {
    Process::new(env!("CARGO_BIN_EXE_xtask"))
        .args(args)
        .output()
        .expect("the xtask binary starts")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn parses_help() {
    assert_eq!(Command::parse(Some("help")), Err(CommandError::Missing));
}

#[test]
fn parse_keeps_the_unknown_name() {
    let error = CommandError::Unknown("shpae".to_owned());
    assert_eq!(Command::parse(Some("shpae")), Err(error));
}

#[test]
fn parse_needs_a_command() {
    assert_eq!(Command::parse(None), Err(CommandError::Missing));
}

#[test]
fn help_lists_the_commands_and_succeeds() {
    let output = xtask(&["help"]);
    assert_eq!(output.status.code(), Some(0));
    assert!(text(&output.stdout).contains("help"));
    assert!(output.stderr.is_empty());
}

#[test]
fn unknown_command_exits_2_and_names_it() {
    let output = xtask(&["shpae"]);
    let error = text(&output.stderr);
    assert_eq!(output.status.code(), Some(2));
    assert!(error.contains("unknown command `shpae`"), "{error}");
    assert!(error.contains("known commands: help"), "{error}");
}

#[test]
fn no_argument_exits_2_and_lists_the_commands() {
    let output = xtask(&[]);
    let error = text(&output.stderr);
    assert_eq!(output.status.code(), Some(2));
    assert!(error.contains("no command given"), "{error}");
    assert!(error.contains("known commands: help"), "{error}");
}
