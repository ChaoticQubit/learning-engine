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
    match command.spawn() {
        Ok(child) => wait_aside(child),
        Err(why) => tell(&why.to_string()),
    }
}

fn wait_aside(mut child: Child) {
    thread::spawn(move || match child.wait() {
        Ok(status) if status.success() => (),
        Ok(status) => tell(&status.to_string()),
        Err(why) => tell(&why.to_string()),
    });
}

fn tell(why: &str) {
    _ = writeln!(io::stderr(), "cannot open the browser: {why}");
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
