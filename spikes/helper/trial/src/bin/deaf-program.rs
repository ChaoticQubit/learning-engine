use std::io::{self, BufRead};
use std::time::Duration;

use wire::{PROTOCOL, Reply, Request, Response};

/// Answers one request and then never looks at its input again.
fn main() -> io::Result<()> {
    let _alive = trial::hold_life_lock()?;
    let mut line = String::new();
    io::stdin().lock().read_line(&mut line)?;
    let request: Request = serde_json::from_str(&line)?;
    let response = Response {
        version: PROTOCOL,
        id: request.id,
        reply: Reply::Words(Vec::new()),
    };
    println!("{}", serde_json::to_string(&response)?);
    loop {
        std::thread::sleep(Duration::from_secs(60));
    }
}
