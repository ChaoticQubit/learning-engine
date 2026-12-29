use std::io::{self, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::thread;

/// Opens `page` the way the system opens a file. Only the path is passed on,
/// so nothing in the page shows in the list of processes. That it does not
/// work is told, and the program goes on.
pub(crate) fn open(page: &Path) {
    let mut command = opener();
    command.arg(page).stdin(Stdio::null());
    command.stdout(Stdio::null()).stderr(Stdio::null());
    if let Err(why) = command.spawn().map(wait_aside) {
        _ = writeln!(io::stderr(), "cannot open the browser: {why}");
    }
}

fn wait_aside(mut child: Child) {
    thread::spawn(move || child.wait());
}

fn opener() -> Command {
    if cfg!(target_os = "macos") {
        Command::new("open")
    } else if cfg!(windows) {
        let mut command = Command::new("rundll32");
        command.arg("url.dll,FileProtocolHandler");
        command
    } else {
        Command::new("xdg-open")
    }
}
