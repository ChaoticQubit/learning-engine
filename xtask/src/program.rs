use std::env;
use std::ffi::OsString;
use std::path::Path;
use std::process::Command as Process;

use crate::workspace::Unable;

/// The cargo that started this program, or the one on the path, run in `dir`.
pub(crate) fn cargo(dir: &Path) -> Process {
    let cargo = env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo"));
    let mut command = Process::new(cargo);
    command.current_dir(dir);
    command
}

/// The `git` on the path, run in `dir`.
pub(crate) fn git(dir: &Path) -> Process {
    let mut command = Process::new("git");
    command.current_dir(dir);
    command
}

/// What a program printed, when it succeeded.
pub(crate) fn output(command: &mut Process, what: &str) -> Result<Vec<u8>, Unable> {
    let output = command.output().map_err(|error| failed(what, &error))?;
    if output.status.success() {
        return Ok(output.stdout);
    }
    let error = String::from_utf8_lossy(&output.stderr);
    Err(failed(what, &error.trim()))
}

/// Runs a program that prints for itself and says whether it succeeded.
pub(crate) fn passes(command: &mut Process, what: &str) -> Result<bool, Unable> {
    let status = command.status().map_err(|error| failed(what, &error))?;
    Ok(status.success())
}

fn failed(what: &str, error: &dyn std::fmt::Display) -> Unable {
    Unable::new(format!("{what}: {error}"))
}
