use std::ffi::OsString;
use std::fmt;
use std::path::Path;
use std::process::ExitCode;

use crate::check::{check, layers, shape};
use crate::workspace::Unable;

/// A task that `cargo xtask` can run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Help,
    Shape,
    Layers,
    Check,
}

/// Why the arguments did not select a task.
#[derive(Debug, PartialEq, Eq)]
pub enum CommandError {
    Missing,
    Unknown(String),
}

/// Why a task could not be run.
#[derive(Debug)]
pub enum RunError {
    Command(CommandError),
    Unable(Command, Unable),
}

impl Command {
    const ALL: [Self; 4] = [Self::Help, Self::Shape, Self::Layers, Self::Check];

    const fn name(self) -> &'static str {
        match self {
            Self::Help => "help",
            Self::Shape => "shape",
            Self::Layers => "layers",
            Self::Check => "check",
        }
    }

    /// Reads the first argument as a task name.
    pub fn parse(first: Option<&str>) -> Result<Self, CommandError> {
        let name = first.ok_or(CommandError::Missing)?;
        Self::ALL
            .into_iter()
            .find(|command| command.name() == name)
            .ok_or_else(|| CommandError::Unknown(name.to_owned()))
    }
}

impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing => f.write_str("no command given")?,
            Self::Unknown(name) => write!(f, "unknown command `{name}`")?,
        }
        write!(f, "\nknown commands: {}", known())
    }
}

impl fmt::Display for RunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Command(error) => error.fmt(f),
            Self::Unable(command, error) => write!(f, "{}: {error}", command.name()),
        }
    }
}

fn known() -> String {
    Command::ALL.map(Command::name).join(", ")
}

/// Runs the task named by the first of `args`, which exclude the program name.
pub fn run(mut args: impl Iterator<Item = OsString>) -> Result<ExitCode, RunError> {
    let first = args.next().map(|arg| arg.to_string_lossy().into_owned());
    let command = Command::parse(first.as_deref()).map_err(RunError::Command)?;
    let here = Path::new(".");
    let done = match command {
        Command::Help => help(),
        Command::Shape => shape(here),
        Command::Layers => layers(here),
        Command::Check => check(here),
    };
    done.map(exit_code)
        .map_err(|error| RunError::Unable(command, error))
}

fn exit_code(passed: bool) -> ExitCode {
    if passed {
        return ExitCode::SUCCESS;
    }
    ExitCode::from(1)
}

fn help() -> Result<bool, Unable> {
    println!("known commands: {}", known());
    Ok(true)
}
