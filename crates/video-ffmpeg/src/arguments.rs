//! What both programs are asked. The file is from a stranger: each argument
//! here narrows what it can make them do.

use std::ffi::OsString;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use crate::container::Container;
use crate::limits::{MOST_BLOCK_OF_FFMPEG, MOST_BLOCK_OF_FFPROBE};

macro_rules! video_codecs {
    () => {
        "hevc,h264,vp9,av1,libdav1d"
    };
}

const PICTURE_ONLY: &str = video_codecs!();

/// `ffprobe` gives up on a whole file when it may not open one of its sound
/// tracks, so the sound that phones write is named too.
const WITH_SOUND: &str = concat!(
    video_codecs!(),
    ",aac,opus,libopus,vorbis,mp3,pcm_s16le,pcm_s16be"
);

/// Each thread of a decoder holds frames of its own.
const THREADS: &str = "4";

/// Of processor time, which ends an `ffmpeg` that spins after its owner is
/// gone. Far more than the longest video takes. Windows has no such limit.
const MOST_SECONDS_OF_WORK: &str = "36000";

/// Added to each side for the blocks a decoder rounds a frame up to.
const PADDING: u64 = 64;

pub(crate) struct Source<'a> {
    pub(crate) file: &'a Path,
    pub(crate) container: Container,
    pub(crate) side: u32,
}

impl Source<'_> {
    /// The options of the input, which have to stand before the file.
    fn guard(&self, command: &mut Command, codecs: &str) {
        let side = u64::from(self.side) + PADDING;
        command.args(["-f", self.container.demuxer()]);
        command.args(["-protocol_whitelist", "file,pipe"]);
        command.args(["-format_whitelist", "mov,matroska"]);
        command.args(["-codec_whitelist", codecs]);
        command.args(["-max_pixels", &(side * side).to_string()]);
        if self.container == Container::Mov {
            command.args(["-enable_drefs", "0", "-use_absolute_path", "0"]);
        }
    }

    /// The path behind `file:`, so that a name that starts with `-` or holds
    /// `:` is a file and nothing else.
    fn name(&self) -> OsString {
        let mut name = OsString::from("file:");
        name.push(self.file);
        name
    }
}

fn quiet(program: &Path, most_block: u32) -> Command {
    let mut command = Command::new(program);
    command.args(["-v", "quiet", "-max_alloc", &most_block.to_string()]);
    command
}

pub(crate) fn probe(program: &Path, source: &Source<'_>) -> Command {
    let mut command = quiet(program, MOST_BLOCK_OF_FFPROBE);
    source.guard(&mut command, WITH_SOUND);
    command.args(["-select_streams", "v:0", "-of", "default=nw=1"]);
    command.args([
        "-show_entries",
        "stream=codec_name,width,height,nb_frames:stream_side_data=rotation:\
         format=duration,nb_streams",
    ]);
    command.arg(source.name());
    command
}

/// Where in the file `ffmpeg` reads.
pub(crate) enum Part {
    /// From the start, and no further than this.
    Start(Duration),
    /// From the key frame before `from`, and about `most` of it.
    Near { from: Duration, most: Duration },
}

pub(crate) struct Output {
    pub(crate) filters: String,
    pub(crate) pixels: &'static str,
}

pub(crate) fn decode(program: &Path, source: &Source<'_>, part: Part, output: &Output) -> Command {
    let mut command = quiet(program, MOST_BLOCK_OF_FFMPEG);
    command.args(["-nostdin", "-xerror", "-filter_threads", "1"]);
    command.args(["-timelimit", MOST_SECONDS_OF_WORK]);
    command.args(["-reinit_filter", "0", "-threads", THREADS]);
    source.guard(&mut command, PICTURE_ONLY);
    let seconds = |time: Duration| time.as_secs().to_string();
    match part {
        Part::Start(most) => command.args(["-t", &seconds(most)]),
        Part::Near { from, most } => command
            .args(["-noaccurate_seek", "-ss", &seconds(from)])
            .args(["-t", &seconds(most)]),
    };
    command.arg("-i").arg(source.name());
    command.args(["-map", "0:v:0", "-an", "-sn", "-dn"]);
    command.args(["-vf", &output.filters, "-pix_fmt", output.pixels]);
    command.args(["-fps_mode", "passthrough", "-f", "rawvideo"]);
    command
}
