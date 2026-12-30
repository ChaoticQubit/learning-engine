use std::env;
use std::path::PathBuf;
use std::time::Duration;

use engine::{Engine, MarkWriter, VideoTools, Videos};

use crate::background::Chore;
use crate::data::DataFolder;

/// How long to wait when no video waits.
const IDLE: Duration = Duration::from_secs(1);
/// How long to wait when no book waits for questions or the model is not there.
const NO_QUESTIONS: Duration = Duration::from_secs(3);
/// Where programs are put that a program started by a click does not find.
const MORE_PLACES: [&str; 2] = ["/opt/homebrew/bin", "/usr/local/bin"];

/// The engine with videos switched on. The folder is held by this program
/// alone, so what a program before it had taken is free again, before the
/// first video is read.
pub(crate) async fn switch_on(engine: Engine, folder: &DataFolder) -> Result<Engine, String> {
    let tools = VideoTools::of_this_machine(folder.videos(), programs());
    let engine = engine.with_videos(tools);
    let videos = engine.videos().map_err(|why| why.message)?;
    let taken = videos.take_over().await;
    taken.map_err(|why| format!("cannot take over the videos: {}", why.message))?;
    write_in_the_background(engine.mark_writer().map_err(|why| why.message)?);
    match videos.missing() {
        Some(why) => eprintln!("no video can be read: {why}"),
        None => read_in_the_background(videos),
    }
    Ok(engine)
}

/// One video at a time for the whole program.
fn read_in_the_background(videos: Videos) {
    let warming = videos.clone();
    tokio::task::spawn_blocking(move || warming.warm_up());
    let chore = Chore {
        idle: IDLE,
        failed: "a video could not be read",
        broken: "cannot read videos now",
    };
    tokio::spawn(chore.keep_on(move || {
        let videos = videos.clone();
        async move { videos.read_next().await }
    }));
}

/// The questions of kept marks, one book at a time for the whole program.
fn write_in_the_background(writer: MarkWriter) {
    let chore = Chore {
        idle: NO_QUESTIONS,
        failed: "questions could not be written",
        broken: "cannot write questions now",
    };
    tokio::spawn(chore.keep_on(move || {
        let writer = writer.clone();
        async move { writer.write_next().await }
    }));
}

/// `ffmpeg` and `ffprobe` of this machine.
fn programs() -> Option<(PathBuf, PathBuf)> {
    let path = env::var_os("PATH").unwrap_or_default();
    let places: Vec<PathBuf> = env::split_paths(&path)
        .chain(MORE_PLACES.map(PathBuf::from))
        .filter(|place| place.is_absolute())
        .collect();
    let found = |name: &str| {
        let name = format!("{name}{}", env::consts::EXE_SUFFIX);
        let mut all = places.iter().map(|place| place.join(&name));
        all.find(|program| program.is_file())
    };
    Some((found("ffmpeg")?, found("ffprobe")?))
}
