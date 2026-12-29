use std::path::Path;

use gate::PageReader;
use wire::{PROTOCOL, Reply, Request, Response};

/// Turns one request line into its response. A line that is no request gets id 0.
pub fn answer(reader: &dyn PageReader, line: &[u8]) -> Response {
    let (id, reply) = match serde_json::from_slice::<Request>(line) {
        Err(why) => (0, Reply::Failed(format!("not a request: {why}"))),
        Ok(request) if request.version != PROTOCOL => (
            request.id,
            Reply::Failed(format!("protocol {} is not spoken", request.version)),
        ),
        Ok(request) => (request.id, read(reader, &request.path)),
    };
    Response {
        version: PROTOCOL,
        id,
        reply,
    }
}

fn read(reader: &dyn PageReader, path: &str) -> Reply {
    match reader.read(Path::new(path)) {
        Ok(words) => Reply::Words(words),
        Err(gate::ReadError::Unreadable(why)) => Reply::Failed(why),
        Err(why) => Reply::Failed(why.to_string()),
    }
}
