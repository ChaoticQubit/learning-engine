mod data;
mod learner;
mod options;
mod stop;

use std::net::Ipv4Addr;
use std::process::ExitCode;
use std::time::Duration;

use engine::Engine;
use tokio::net::TcpListener;
use tokio::runtime::Runtime;

use crate::data::DataFolder;
use crate::learner::Learner;
use crate::options::Options;

fn main() -> ExitCode {
    match start() {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

/// Work on a file may still run at the end, and stopping does not wait for it.
fn start() -> Result<(), String> {
    let options = Options::read(std::env::args_os().skip(1))?;
    let folder = DataFolder::claim(&options.data)?;
    let runtime = Runtime::new().map_err(|why| format!("cannot start: {why}"))?;
    let done = runtime.block_on(run(&folder, options));
    runtime.shutdown_timeout(Duration::ZERO);
    done
}

async fn run(folder: &DataFolder, options: Options) -> Result<(), String> {
    let database = folder.database();
    let engine = Engine::open(&database).map_err(|why| format!("cannot open the data: {why}"))?;
    let port = options.port;
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).await;
    let listener = listener.map_err(|why| format!("cannot listen on port {port}: {why}"))?;
    let address = listener.local_addr();
    let address = address.map_err(|why| format!("cannot listen: {why}"))?;
    let stop = stop::on_ctrl_c().map_err(|why| format!("cannot wait for Ctrl+C: {why}"))?;
    println!("ready on http://{address}");
    let served = api::serve(listener, engine, Learner, options.screens, stop).await;
    served.map_err(|why| format!("stopped serving: {why}"))
}
