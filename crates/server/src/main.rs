mod background;
mod browser;
mod data;
mod entry;
mod key;
mod learner;
mod options;
mod pdf_process;
mod stop;
mod videos;

use std::ffi::OsString;
use std::io::Write;
use std::net::Ipv4Addr;
use std::process::ExitCode;
use std::time::Duration;

use engine::{Books, Engine};
use tokio::net::TcpListener;
use tokio::runtime::Runtime;

use crate::data::DataFolder;
use crate::entry::Entry;
use crate::key::Key;
use crate::learner::Learner;
use crate::options::Options;

fn main() -> ExitCode {
    let mut words = std::env::args_os().skip(1).peekable();
    let done = if words.next_if(|word| word == pdf_process::WORD).is_some() {
        pdf_process::serve()
    } else {
        start(words)
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

/// Work on a file may still run at the end, and stopping does not wait for it.
fn start(words: impl Iterator<Item = OsString>) -> Result<(), String> {
    let options = Options::read(words)?;
    let folder = DataFolder::claim(&options.data)?;
    let runtime = Runtime::new().map_err(|why| format!("cannot start: {why}"))?;
    let done = runtime.block_on(run(&folder, options));
    runtime.shutdown_timeout(Duration::ZERO);
    done
}

async fn run(folder: &DataFolder, options: Options) -> Result<(), String> {
    let page = folder.page();
    entry::remove(&page).map_err(|why| format!("cannot remove the old page: {why}"))?;
    let database = folder.database();
    let engine = Engine::open_with(&database, pdf_process::reader()?);
    let engine = engine.map_err(|why| format!("cannot open the data: {why}"))?;
    let engine = with_models(engine, options.ollama, options.ollama_judge)?;
    fill_old_books(engine.books());
    let engine = match options.videos {
        true => videos::switch_on(engine, folder).await?,
        false => engine,
    };
    let port = options.port;
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).await;
    let listener = listener.map_err(|why| format!("cannot listen on port {port}: {why}"))?;
    let address = listener.local_addr();
    let address = address.map_err(|why| format!("cannot listen: {why}"))?;
    let stop = stop::on_ctrl_c().map_err(|why| format!("cannot wait for Ctrl+C: {why}"))?;
    let key = Key::new()?;
    let _entry = Entry::write(page.clone(), address, &key)?;
    _ = writeln!(std::io::stderr(), "to use the app, open {}", page.display());
    if options.open {
        browser::open(&page);
    }
    println!("ready on http://{address}");
    let served = api::serve(listener, engine, Learner(key), options.screens, stop).await;
    served.map_err(|why| format!("stopped serving: {why}"))
}

/// A model named for both does both, so that Ollama holds it once.
fn with_models(
    engine: Engine,
    writes: Option<String>,
    judges: Option<String>,
) -> Result<Engine, String> {
    let other = judges.filter(|judges| writes.as_ref() != Some(judges));
    let unusable = |why| format!("cannot use the model: {why}");
    let engine = match writes {
        Some(model) => engine.with_ollama(model).map_err(unusable)?,
        None => engine,
    };
    match other {
        Some(model) => engine.with_ollama_judge(model).map_err(unusable),
        None => Ok(engine),
    }
}

/// Books added before page numbers and sections were kept get them while the
/// app is in use. What cannot be done now is tried again at the next start.
fn fill_old_books(books: Books) {
    tokio::spawn(async move {
        match books.fill_old_books().await {
            Ok(failed) => failed.iter().for_each(|(book, why)| {
                eprintln!("book {} is not complete yet: {why}", book.uuid());
            }),
            Err(why) => eprintln!("cannot look at the old books: {why}"),
        }
    });
}
