use std::error::Error;
use std::path::Path;
use std::time::Duration;

use ed25519_dalek::VerifyingKey;
use gate::PageReader;
use host::{Folder, Remote};

const LIMIT: Duration = Duration::from_secs(60);

fn remote(root: &str, key: &str) -> Result<Remote, Box<dyn Error>> {
    let bytes = trial::from_hex(key).ok_or("the key is not 64 hex digits")?;
    Ok(Remote::new(
        Folder::new(root),
        VerifyingKey::from_bytes(&bytes)?,
        LIMIT,
    ))
}

fn show(reader: Box<dyn PageReader>, page: &str) -> Result<(), Box<dyn Error>> {
    print!("{}", app::report(reader.as_ref(), Path::new(page))?);
    Ok(())
}

fn install(root: &str, key: &str, source: &str) -> Result<(), Box<dyn Error>> {
    let bytes = trial::from_hex(key).ok_or("the key is not 64 hex digits")?;
    let key = VerifyingKey::from_bytes(&bytes)?;
    let manifest = host::install(&Folder::new(root), &key, Path::new(source))?;
    println!("installed {}", manifest.version);
    Ok(())
}

fn hold(root: &str, key: &str, page: &str) -> Result<(), Box<dyn Error>> {
    let reader = remote(root, key)?;
    app::report(&reader, Path::new(page))?;
    println!("ready {}", reader.process_id().ok_or("no program runs")?);
    std::thread::sleep(LIMIT);
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    match words[..] {
        ["linked", page] => show(Box::new(reader::FixedReader), page),
        ["remote", root, key, page] => show(Box::new(remote(root, key)?), page),
        ["hold", root, key, page] => hold(root, key, page),
        ["install", root, key, source] => install(root, key, source),
        ["remove", root] => Ok(host::remove(&Folder::new(root))?),
        _ => Err("use linked, remote, hold, install or remove".into()),
    }
}
