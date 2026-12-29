use std::io::{self, Write};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::thread;

use gate::PageReader;
use wire::{Line, MAX_LINE, read_line};

use crate::answer;

/// Serves the reader over standard input and output.
/// The process ends as soon as the input closes, even in the middle of a read,
/// so it does not outlive an app that ended or was killed.
pub fn serve(reader: &dyn PageReader) -> io::Result<()> {
    let requests = watch_input();
    let mut output = io::stdout().lock();
    for line in requests {
        let mut response = serde_json::to_vec(&answer(reader, &line))?;
        response.push(b'\n');
        output.write_all(&response)?;
        output.flush()?;
    }
    Ok(())
}

fn watch_input() -> Receiver<Vec<u8>> {
    let (send, receive) = sync_channel(1);
    thread::spawn(move || {
        forward_lines(&send);
        std::process::exit(0);
    });
    receive
}

fn forward_lines(to: &SyncSender<Vec<u8>>) {
    let mut input = io::stdin().lock();
    while let Ok(Line::Full(line)) = read_line(&mut input, MAX_LINE) {
        if to.try_send(line).is_err() {
            return;
        }
    }
}
