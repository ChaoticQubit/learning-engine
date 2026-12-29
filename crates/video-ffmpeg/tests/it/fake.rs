//! A shell script stands for both programs. What it does is read from a file
//! next to the video, and what it was asked is written there.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use gateway_video::{Video, VideoError, VideoReader};
use tempfile::TempDir;
use video_ffmpeg::{FfmpegVideos, Limits};

use crate::{MP4, file};

const WEBM: &[u8] = b"\x1a\x45\xdf\xa3 webm";

pub(crate) const PLAIN: &str =
    "codec_name=h264\nwidth=64\nheight=48\nduration=2.000000\nnb_streams=1\n";

pub(crate) struct Clip {
    _folder: TempDir,
    pub(crate) path: PathBuf,
}

impl Clip {
    pub(crate) fn new(content: &[u8], facts: &str, frames: &str) -> Self {
        let (folder, path) = file("a:b.mp4", content);
        let clip = Self {
            _folder: folder,
            path,
        };
        clip.write("probe", &format!("cat <<'END'\n{facts}END\n"));
        clip.write("frames", frames);
        clip
    }

    pub(crate) fn write(&self, what: &str, text: &str) {
        fs::write(self.beside(what), text).expect("a file");
    }

    pub(crate) fn beside(&self, what: &str) -> PathBuf {
        let mut name = self.path.clone().into_os_string();
        name.push(".");
        name.push(what);
        name.into()
    }

    pub(crate) fn read(&self, what: &str) -> String {
        fs::read_to_string(self.beside(what)).expect("a file the script wrote")
    }

    pub(crate) fn open(&self) -> Result<Box<dyn Video>, VideoError> {
        self.open_within(Limits::default())
    }

    pub(crate) fn open_within(&self, limits: Limits) -> Result<Box<dyn Video>, VideoError> {
        let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/it/fake.sh");
        FfmpegVideos::new(script.clone(), script, limits).open(&self.path)
    }
}

fn refusal(facts: &str) -> Option<VideoError> {
    Clip::new(MP4, facts, "").open().err()
}

#[test]
fn a_video_has_the_length_that_was_found() {
    let video = Clip::new(MP4, PLAIN, "").open().expect("a video");

    assert_eq!(video.length(), Duration::from_secs(2));
}

#[test]
fn what_was_found_decides_why_a_video_is_refused() {
    let without = |line: &str| PLAIN.replace(line, "");
    let cases = [
        ("duration=2.0\n".to_owned(), VideoError::NoPicture),
        (without("width=64\n"), VideoError::Damaged),
        (without("duration=2.000000\n"), VideoError::Damaged),
        (PLAIN.replace("=64", "=0"), VideoError::Damaged),
        (PLAIN.replace("=2.000000", "=N/A"), VideoError::Damaged),
        (PLAIN.replace("=2.000000", "=-1"), VideoError::Damaged),
        (PLAIN.replace("=64", "=4097"), VideoError::TooLarge),
        (PLAIN.replace("=48", "=4097"), VideoError::TooLarge),
        (without("nb_streams=1\n"), VideoError::Damaged),
        (PLAIN.replace("s=1", "s=33"), VideoError::TooLarge),
        (format!("{PLAIN}nb_frames=1048577\n"), VideoError::TooLarge),
        (PLAIN.replace("=2.000000", "=3601"), VideoError::TooLarge),
        (PLAIN.replace("=2.000000", "=1e300"), VideoError::TooLarge),
    ];
    for (facts, refused) in cases {
        assert_eq!(refusal(&facts), Some(refused), "{facts}");
    }
}

#[test]
fn a_video_at_the_most_tracks_and_frames_is_opened() {
    let most = PLAIN.replace("s=1", "s=32") + "nb_frames=1048576\n";
    let unsaid = format!("{PLAIN}nb_frames=N/A\n");

    for facts in [most, unsaid] {
        assert_eq!(refusal(&facts), None, "{facts}");
    }
}

#[test]
fn a_caller_can_make_the_limits_smaller_but_not_larger() {
    let limits = |side, seconds| Limits {
        side,
        length: Duration::from_secs(seconds),
        ..Limits::default()
    };
    let clip = Clip::new(MP4, PLAIN, "");

    for small in [limits(63, 60), limits(64, 1)] {
        assert_eq!(clip.open_within(small).err(), Some(VideoError::TooLarge));
    }
    for facts in [
        PLAIN.replace("=64", "=4097"),
        PLAIN.replace("=2.000000", "=3601"),
        PLAIN.replace("s=1", "s=33"),
        format!("{PLAIN}nb_frames=1048577\n"),
    ] {
        let clip = Clip::new(MP4, &facts, "");
        let wide = clip.open_within(Limits {
            tracks: u32::MAX,
            frames: u64::MAX,
            memory: u64::MAX,
            ..limits(u32::MAX, u64::MAX)
        });

        assert_eq!(wide.err(), Some(VideoError::TooLarge));
    }
}

#[test]
fn a_probe_that_fails_or_never_ends_gives_no_video() {
    let cases = [
        ("exit 1", VideoError::Damaged),
        ("exec /bin/sleep 30", VideoError::TooSlow),
        ("exec /bin/cat /dev/zero", VideoError::Damaged),
    ];
    for (script, refused) in cases {
        let clip = Clip::new(MP4, PLAIN, "");
        clip.write("probe", script);
        let limits = Limits {
            wait: Duration::from_millis(500),
            ..Limits::default()
        };

        assert_eq!(clip.open_within(limits).err(), Some(refused), "{script}");
    }
}

#[test]
fn a_program_is_asked_only_for_what_a_phone_makes() {
    let clip = Clip::new(MP4, PLAIN, "");
    clip.open().expect("a video");
    let asked = clip.read("probe-args");

    for part in [
        "-protocol_whitelist\nfile,pipe\n",
        "-format_whitelist\nmov,matroska\n",
        "-codec_whitelist\nhevc,h264,vp9,av1,libdav1d,",
        "-f\nmov\n",
        "-enable_drefs\n0\n",
        "-use_absolute_path\n0\n",
        "-max_pixels\n",
        "-max_alloc\n",
    ] {
        assert!(asked.contains(part), "{part:?} is not in {asked}");
    }
    let name = format!("file:{}\n", clip.path.display());
    assert!(asked.ends_with(&name), "{asked}");
}

#[test]
fn a_webm_file_gets_no_option_of_mp4() {
    let clip = Clip::new(WEBM, PLAIN, "");
    clip.open().expect("a video");
    let asked = clip.read("probe-args");

    assert!(asked.contains("-f\nmatroska\n"), "{asked}");
    assert!(!asked.contains("-enable_drefs"), "{asked}");
}

#[test]
fn a_program_gets_none_of_the_variables_of_the_app() {
    let clip = Clip::new(MP4, PLAIN, "");
    clip.write("probe", "/usr/bin/env >\"$file.env\"; exit 1");
    clip.open().err().expect("a refusal");
    let seen = clip.read("env");

    for name in ["HOME=", "USER=", "CARGO"] {
        let kept = seen.lines().any(|line| line.starts_with(name));

        assert!(!kept, "{name} in {seen}");
    }
}
